//! M0: evaluates a fixture bundle (manifest + CSV) with an explicit, bounded rule. Never reads an
//! `expected.json`; that file is a test oracle. Anything missing, duplicated, malformed or
//! non-finite is an error, never a pass.
//!
//! Decisions made here, each rejecting a case the contract left open:
//! * A rule fixes its own comparison and unit. `exp-v1` is absolute and in percent, `budget-v1` is
//!   an upper bound in ms. A manifest that asks for another combination is rejected.
//! * The manifest's `views` select samples. If the CSV has a `grid` column it must agree: a row
//!   belongs to the view named by its token, and `both` means every view.
//! * A sample is addressed by `lab/project/dataset@revision#ID`, so equal local IDs never collide.
use crate::git::{Error, Result};
use crate::pins::sha256_hex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

const GRID_TOLERANCE: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    Exp,
    Budget,
}

impl Rule {
    fn parse(name: &str) -> Result<Rule> {
        match name {
            "exp-v1" => Ok(Rule::Exp),
            "budget-v1" => Ok(Rule::Budget),
            other => Err(Error(format!("unknown rule {other:?}"))),
        }
    }
    fn comparison(self) -> &'static str {
        match self {
            Rule::Exp => "absolute",
            Rule::Budget => "upper",
        }
    }
    fn unit(self) -> &'static str {
        match self {
            Rule::Exp => "percent",
            Rule::Budget => "ms",
        }
    }
    fn columns(self) -> &'static [&'static str] {
        match self {
            Rule::Exp => &["s", "observed"],
            Rule::Budget => &["latency_ms", "limit_ms"],
        }
    }
    /// 100 * (observed / exp(s) - 1), or latency_ms - limit_ms.
    fn value(self, row: &BTreeMap<String, f64>) -> f64 {
        match self {
            Rule::Exp => 100.0 * (row["observed"] / row["s"].exp() - 1.0),
            Rule::Budget => row["latency_ms"] - row["limit_ms"],
        }
    }
    fn exceeds(self, v: f64, threshold: f64) -> bool {
        match self {
            Rule::Exp => v.abs() > threshold,
            Rule::Budget => v > threshold,
        }
    }
}

struct Manifest {
    scope: (String, String),
    claim: (String, i64, String),
    dataset: (String, i64),
    file: String,
    key: String,
    sha256: String,
    required: Vec<String>,
    rule: Rule,
    threshold: f64,
    views: BTreeMap<String, Vec<String>>,
    grid: Option<(f64, f64, f64)>,
}

fn text(v: &Value, path: &[&str]) -> Result<String> {
    let mut cur = v;
    for p in path {
        cur = cur
            .get(*p)
            .ok_or_else(|| Error(format!("manifest has no {}", path.join("."))))?;
    }
    cur.as_str()
        .map(str::to_string)
        .ok_or_else(|| Error(format!("manifest {} is not text", path.join("."))))
}

fn number(v: &Value, path: &[&str]) -> Result<f64> {
    let mut cur = v;
    for p in path {
        cur = cur
            .get(*p)
            .ok_or_else(|| Error(format!("manifest has no {}", path.join("."))))?;
    }
    cur.as_f64().filter(|n| n.is_finite()).ok_or_else(|| {
        Error(format!(
            "manifest {} is not a finite number",
            path.join(".")
        ))
    })
}

fn revision(v: &Value, path: &[&str]) -> Result<i64> {
    let n = number(v, path)?;
    if n.fract() != 0.0 || n < 0.0 {
        return Err(Error(format!(
            "manifest {} must be a whole number",
            path.join(".")
        )));
    }
    Ok(n as i64)
}

fn id_list(v: &Value) -> Result<Vec<String>> {
    v.as_array()
        .ok_or_else(|| Error("expected a list of identifiers".into()))?
        .iter()
        .map(|x| {
            x.as_str()
                .map(str::to_string)
                .ok_or_else(|| Error("identifier is not text".into()))
        })
        .collect()
}

fn parse_manifest(v: &Value) -> Result<Manifest> {
    if v.get("contract").and_then(Value::as_i64) != Some(1) {
        return Err(Error("unsupported contract version".into()));
    }
    let rule = Rule::parse(&text(v, &["rule"])?)?;
    if text(v, &["comparison"])? != rule.comparison() {
        return Err(Error(format!(
            "rule needs comparison {:?}",
            rule.comparison()
        )));
    }
    if text(v, &["unit"])? != rule.unit() {
        return Err(Error(format!("rule needs unit {:?}", rule.unit())));
    }
    let views_value = v
        .get("views")
        .and_then(Value::as_object)
        .ok_or_else(|| Error("manifest has no views".into()))?;
    let mut views = BTreeMap::new();
    for (k, ids) in views_value {
        views.insert(k.clone(), id_list(ids)?);
    }
    let grid = match v.get("grid") {
        None => None,
        Some(_) if rule != Rule::Exp => {
            return Err(Error(
                "a grid is only defined for rules over s (exp-v1)".into(),
            ))
        }
        Some(_) => {
            let (start, step, end) = (
                number(v, &["grid", "start"])?,
                number(v, &["grid", "step"])?,
                number(v, &["grid", "end"])?,
            );
            let points = (end - start) / step;
            if step <= 0.0 || end < start || (points - points.round()).abs() > GRID_TOLERANCE {
                return Err(Error(
                    "grid needs a positive step and an end that lies on the grid".into(),
                ));
            }
            Some((start, step, end))
        }
    };
    Ok(Manifest {
        scope: (text(v, &["scope", "lab"])?, text(v, &["scope", "project"])?),
        claim: (
            text(v, &["claim", "alias"])?,
            revision(v, &["claim", "revision"])?,
            text(v, &["claim", "text"])?,
        ),
        dataset: (
            text(v, &["dataset", "alias"])?,
            revision(v, &["dataset", "revision"])?,
        ),
        file: text(v, &["dataset", "file"])?,
        key: text(v, &["dataset", "key"])?,
        sha256: text(v, &["dataset", "sha256"])?,
        required: id_list(
            v.pointer("/dataset/required_ids")
                .ok_or_else(|| Error("manifest has no dataset.required_ids".into()))?,
        )?,
        rule,
        threshold: number(v, &["threshold"])?,
        views,
        grid,
    })
}

/// A relative path that stays inside `root`.
fn confined(root: &Path, rel: &str) -> Result<std::path::PathBuf> {
    let p = Path::new(rel);
    if p.is_absolute() || p.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(Error(format!(
            "dataset file {rel:?} escapes the fixture directory"
        )));
    }
    Ok(root.join(p))
}

struct Table {
    /// Raw cells by key, then column.
    cells: BTreeMap<String, BTreeMap<String, String>>,
    has_grid: bool,
}

fn parse_csv(text: &str, key: &str) -> Result<Table> {
    if text.contains('"') {
        return Err(Error("quoted CSV fields are not supported".into()));
    }
    let mut lines = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.is_empty());
    let header: Vec<&str> = lines
        .next()
        .ok_or_else(|| Error("empty CSV".into()))?
        .split(',')
        .collect();
    if !header.contains(&key) {
        return Err(Error(format!("CSV has no key column {key:?}")));
    }
    let mut cells = BTreeMap::new();
    for (n, line) in lines.enumerate() {
        let f: Vec<&str> = line.split(',').collect();
        if f.len() != header.len() {
            return Err(Error(format!(
                "row {}: expected {} fields, found {}",
                n + 2,
                header.len(),
                f.len()
            )));
        }
        let row: BTreeMap<String, String> = header
            .iter()
            .zip(f)
            .map(|(h, c)| (h.to_string(), c.to_string()))
            .collect();
        let id = row[key].clone();
        if id.is_empty() || cells.insert(id.clone(), row).is_some() {
            return Err(Error(format!(
                "row {}: empty or duplicate identifier {id:?}",
                n + 2
            )));
        }
    }
    Ok(Table {
        cells,
        has_grid: header.contains(&"grid"),
    })
}

fn numeric(
    row: &BTreeMap<String, String>,
    id: &str,
    cols: &[&str],
) -> Result<BTreeMap<String, f64>> {
    let mut out = BTreeMap::new();
    for c in cols {
        let cell = row
            .get(*c)
            .ok_or_else(|| Error(format!("{id}: missing column {c}")))?;
        let n: f64 = cell
            .trim()
            .parse()
            .map_err(|_| Error(format!("{id}: {c} = {cell:?} is not a number")))?;
        if !n.is_finite() {
            return Err(Error(format!("{id}: {c} is not finite")));
        }
        out.insert(c.to_string(), n);
    }
    Ok(out)
}

fn load(dir: &Path, manifest_name: &str) -> Result<(Manifest, Table)> {
    let m: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(manifest_name))?)?;
    let m = parse_manifest(&m)?;
    let bytes = std::fs::read(confined(dir, &m.file)?)?;
    if sha256_hex(&bytes) != m.sha256 {
        return Err(Error(format!(
            "{} does not match its declared SHA-256",
            m.file
        )));
    }
    let table = parse_csv(
        &String::from_utf8(bytes).map_err(|_| Error("CSV is not UTF-8".into()))?,
        &m.key,
    )?;
    let have: BTreeSet<&String> = table.cells.keys().collect();
    let want: BTreeSet<&String> = m.required.iter().collect();
    if have != want {
        let missing: Vec<_> = want.difference(&have).collect();
        let extra: Vec<_> = have.difference(&want).collect();
        return Err(Error(format!(
            "identifiers differ from the manifest: missing {missing:?}, unexpected {extra:?}"
        )));
    }
    for (view, ids) in &m.views {
        let uniq: BTreeSet<&String> = ids.iter().collect();
        if uniq.len() != ids.len() || !uniq.is_subset(&want) {
            return Err(Error(format!(
                "view {view:?} repeats an identifier or names an unknown one"
            )));
        }
        if table.has_grid {
            let member: BTreeSet<&String> = table
                .cells
                .iter()
                .filter(|(_, r)| matches!(r["grid"].as_str(), "both") || r["grid"] == *view)
                .map(|(k, _)| k)
                .collect();
            if member != uniq {
                return Err(Error(format!(
                    "view {view:?} disagrees with the grid column of the CSV"
                )));
            }
        }
    }
    Ok((m, table))
}

/// Grid index of `s`, or an error when it is off the declared grid.
fn grid_index(g: (f64, f64, f64), s: f64) -> Result<usize> {
    let (start, step, end) = g;
    let k = ((s - start) / step).round();
    let n = ((end - start) / step).round();
    if k < 0.0 || k > n || (start + k * step - s).abs() > GRID_TOLERANCE {
        return Err(Error(format!("s = {s} is not on the declared grid")));
    }
    Ok(k as usize)
}

pub fn evaluate(dir: &Path, manifest_name: &str) -> Result<Value> {
    let (m, table) = load(dir, manifest_name)?;
    let mut values: BTreeMap<&String, f64> = BTreeMap::new();
    let mut index: BTreeMap<&String, usize> = BTreeMap::new();
    for (id, row) in &table.cells {
        let n = numeric(row, id, m.rule.columns())?;
        if m.rule == Rule::Exp && !(n["s"].exp().is_finite() && n["s"].exp() > 0.0) {
            return Err(Error(format!("{id}: exp(s) is out of range")));
        }
        let v = m.rule.value(&n);
        if !v.is_finite() {
            return Err(Error(format!("{id}: the result is not finite")));
        }
        values.insert(id, v);
        if let (Some(g), Rule::Exp) = (m.grid, m.rule) {
            index.insert(id, grid_index(g, n["s"])?);
        }
    }
    let declared = m.grid.map(|(a, s, b)| ((b - a) / s).round() as usize + 1);
    if let Some(d) = declared {
        let distinct: BTreeSet<&usize> = index.values().collect();
        if distinct.len() != index.len() || distinct.len() != d {
            return Err(Error(
                "the samples do not cover the declared grid exactly once".into(),
            ));
        }
    }
    let prefix = format!(
        "{}/{}/{}@{}",
        m.scope.0, m.scope.1, m.dataset.0, m.dataset.1
    );
    let mut views = serde_json::Map::new();
    for (name, ids) in &m.views {
        let evaluated: Vec<Value> = ids
            .iter()
            .map(|i| json!({"key": i, "sample": format!("{prefix}#{i}"), "value": values[i]}))
            .collect();
        let exceed: Vec<Value> = ids
            .iter()
            .filter(|i| m.rule.exceeds(values[*i], m.threshold))
            .map(|i| json!({"key": i, "sample": format!("{prefix}#{i}"), "value": values[i]}))
            .collect();
        let max_abs = ids.iter().map(|i| values[i].abs()).fold(0.0_f64, f64::max);
        let mut coverage = json!({"samples": ids.len()});
        if let Some(d) = declared {
            coverage["grid_points_declared"] = json!(d);
            coverage["grid_points_in_view"] =
                json!(ids.iter().map(|i| index[i]).collect::<BTreeSet<_>>().len());
        }
        views.insert(
            name.clone(),
            json!({"count": ids.len(), "coverage": coverage, "max_abs": max_abs, "exceedances": exceed, "values": evaluated}),
        );
    }
    Ok(json!({
        "scope": {"lab": m.scope.0, "project": m.scope.1},
        "claim": {"alias": m.claim.0, "revision": m.claim.1, "text": m.claim.2},
        "dataset": {"alias": m.dataset.0, "revision": m.dataset.1, "sha256": m.sha256},
        "rule": match m.rule { Rule::Exp => "exp-v1", Rule::Budget => "budget-v1" },
        "unit": m.rule.unit(),
        "comparison": m.rule.comparison(),
        "threshold": m.threshold,
        "sampled_result": views,
        "inference": "result of the listed samples only; it does not establish the claim beyond them",
    }))
}

/// Looks one sample up inside one view. A sample that is not in that view is reported as absent,
/// with the views that do contain it. Nothing else is substituted.
pub fn sample(dir: &Path, manifest_name: &str, view: &str, id: &str) -> Result<Value> {
    let result = evaluate(dir, manifest_name)?;
    let views = result["sampled_result"].as_object().unwrap();
    let Some(v) = views.get(view) else {
        return Err(Error(format!("unknown view {view:?}")));
    };
    if let Some(found) = v["values"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["key"] == id)
    {
        let exceeds = v["exceedances"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["key"] == id);
        return Ok(
            json!({"state": "present", "view": view, "sample": found["sample"], "value": found["value"], "exceeds": exceeds}),
        );
    }
    let elsewhere: Vec<&String> = views
        .iter()
        .filter(|(_, o)| {
            o["values"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x["key"] == id)
        })
        .map(|(k, _)| k)
        .collect();
    Ok(
        json!({"state": "absent_in_view", "view": view, "key": id, "present_in_views": elsewhere, "note": "not substituted; choose another view to see it"}),
    )
}
