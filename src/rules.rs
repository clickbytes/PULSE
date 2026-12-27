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
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

const GRID_TOLERANCE: f64 = 1e-9;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Method {
    ExpV1,
    BudgetV1,
}

impl Method {
    fn parse(name: &str) -> Result<Self> {
        match name {
            "exp-v1" => Ok(Self::ExpV1),
            "budget-v1" => Ok(Self::BudgetV1),
            other => Err(Error(format!("unknown rule {other:?}"))),
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::ExpV1 => "exp-v1",
            Self::BudgetV1 => "budget-v1",
        }
    }

    pub fn comparison(self) -> &'static str {
        match self {
            Self::ExpV1 => "absolute",
            Self::BudgetV1 => "upper",
        }
    }
    pub fn unit(self) -> &'static str {
        match self {
            Self::ExpV1 => "percent",
            Self::BudgetV1 => "ms",
        }
    }
    pub fn formula(self) -> &'static str {
        match self {
            Self::ExpV1 => "100 × (observed / exp(s) − 1)",
            Self::BudgetV1 => "latency_ms − limit_ms",
        }
    }

    fn columns(self) -> &'static [&'static str] {
        match self {
            Self::ExpV1 => &["s", "observed"],
            Self::BudgetV1 => &["latency_ms", "limit_ms"],
        }
    }
    fn input(self, row: &BTreeMap<String, f64>) -> SampleInput {
        match self {
            Self::ExpV1 => SampleInput::Exponential {
                s: row["s"],
                observed: row["observed"],
            },
            Self::BudgetV1 => SampleInput::Budget {
                latency_ms: row["latency_ms"],
                limit_ms: row["limit_ms"],
            },
        }
    }
    pub(crate) fn exceeds(self, v: f64, threshold: f64) -> bool {
        match self {
            Self::ExpV1 => v.abs() > threshold,
            Self::BudgetV1 => v > threshold,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Scope {
    pub lab: String,
    pub project: String,
}

#[derive(Debug, Serialize)]
pub struct Claim {
    pub alias: String,
    pub revision: i64,
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct Dataset {
    pub alias: String,
    pub revision: i64,
    pub sha256: String,
    /// The column of the CSV that names each row. It is no part of the pinned identity that is
    /// written out.
    #[serde(skip)]
    pub key: String,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SampleInput {
    Exponential { s: f64, observed: f64 },
    Budget { latency_ms: f64, limit_ms: f64 },
}

impl SampleInput {
    pub(crate) fn evaluate(self, id: &str) -> Result<f64> {
        let value = match self {
            Self::Exponential { s, observed } => {
                let expected = s.exp();
                if !expected.is_finite() || expected <= 0. {
                    return Err(Error(format!("{id}: exp(s) is out of range")));
                }
                100. * (observed / expected - 1.)
            }
            Self::Budget {
                latency_ms,
                limit_ms,
            } => latency_ms - limit_ms,
        };
        if !value.is_finite() {
            return Err(Error(format!("{id}: the result is not finite")));
        }
        Ok(value)
    }
}

#[derive(Debug, Serialize)]
pub struct Sample {
    pub identity: String,
    pub input: SampleInput,
    pub value: f64,
    pub exceeds: bool,
}

#[derive(Clone, Copy, Debug, serde::Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub samples: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid_points_declared: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid_points_in_view: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct View {
    pub ids: Vec<String>,
    pub coverage: Coverage,
    pub max_abs: f64,
    pub exceedances: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Grid {
    pub start: f64,
    pub step: f64,
    pub end: f64,
}

impl Grid {
    pub(crate) fn ordinal(self, coordinate: f64) -> Result<usize> {
        grid_index((self.start, self.step, self.end), coordinate)
    }
}

#[derive(Debug, Serialize)]
pub struct Evaluation {
    pub scope: Scope,
    pub claim: Claim,
    pub dataset: Dataset,
    pub method: Method,
    pub threshold: f64,
    #[serde(skip)]
    pub declared_grid: Option<Grid>,
    pub views: BTreeMap<String, View>,
    pub samples: BTreeMap<String, Sample>,
}

struct Manifest {
    scope: Scope,
    claim: Claim,
    dataset: Dataset,
    file: String,
    key: String,
    required: Vec<String>,
    rule: Method,
    threshold: f64,
    views: BTreeMap<String, Vec<String>>,
    grid: Option<(f64, f64, f64)>,
}

fn manifest_field<'a>(v: &'a Value, path: &[&str]) -> Result<&'a Value> {
    let mut cur = v;
    for p in path {
        cur = cur
            .get(*p)
            .ok_or_else(|| Error(format!("manifest has no {}", path.join("."))))?;
    }
    Ok(cur)
}

fn text(v: &Value, path: &[&str]) -> Result<String> {
    manifest_field(v, path)?
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| Error(format!("manifest {} is not text", path.join("."))))
}

fn number(v: &Value, path: &[&str]) -> Result<f64> {
    manifest_field(v, path)?
        .as_f64()
        .filter(|n| n.is_finite())
        .ok_or_else(|| {
            Error(format!(
                "manifest {} is not a finite number",
                path.join(".")
            ))
        })
}

fn revision(v: &Value, path: &[&str]) -> Result<i64> {
    manifest_field(v, path)?
        .as_i64()
        .filter(|n| *n >= 0)
        .ok_or_else(|| {
            Error(format!(
                "manifest {} must be a nonnegative integer",
                path.join(".")
            ))
        })
}

pub(crate) fn valid_identity(value: &str) -> bool {
    !value.is_empty()
        && !value.contains(['/', '@', '#'])
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn identity(v: &Value, path: &[&str]) -> Result<String> {
    let value = text(v, path)?;
    if valid_identity(&value) {
        Ok(value)
    } else {
        Err(Error(format!("invalid identifier for {}", path.join("."))))
    }
}

fn id_list(v: &Value) -> Result<Vec<String>> {
    v.as_array()
        .ok_or_else(|| Error("expected a list of identifiers".into()))?
        .iter()
        .map(|x| {
            x.as_str()
                .filter(|id| valid_identity(id))
                .map(str::to_string)
                .ok_or_else(|| Error("invalid sample identifier".into()))
        })
        .collect()
}

fn parse_manifest(v: &Value) -> Result<Manifest> {
    if v.get("contract").and_then(Value::as_i64) != Some(1) {
        return Err(Error("unsupported contract version".into()));
    }
    let rule = Method::parse(&text(v, &["rule"])?)?;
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
        Some(_) if rule != Method::ExpV1 => {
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
            if step <= 0.0
                || end < start
                || !points.is_finite()
                || (points - points.round()).abs() > GRID_TOLERANCE
            {
                return Err(Error(
                    "grid needs a positive step and an end that lies on the grid".into(),
                ));
            }
            Some((start, step, end))
        }
    };
    Ok(Manifest {
        scope: Scope {
            lab: identity(v, &["scope", "lab"])?,
            project: identity(v, &["scope", "project"])?,
        },
        claim: Claim {
            alias: identity(v, &["claim", "alias"])?,
            revision: revision(v, &["claim", "revision"])?,
            text: text(v, &["claim", "text"])?,
        },
        dataset: Dataset {
            alias: identity(v, &["dataset", "alias"])?,
            revision: revision(v, &["dataset", "revision"])?,
            sha256: text(v, &["dataset", "sha256"])?,
            key: text(v, &["dataset", "key"])?,
        },
        file: text(v, &["dataset", "file"])?,
        key: text(v, &["dataset", "key"])?,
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
    if header.iter().collect::<BTreeSet<_>>().len() != header.len() {
        return Err(Error("CSV repeats a column".into()));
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
    load_bytes(m, &bytes)
}

fn load_bytes(m: Manifest, bytes: &[u8]) -> Result<(Manifest, Table)> {
    if sha256_hex(bytes) != m.dataset.sha256 {
        return Err(Error(format!(
            "{} does not match its declared SHA-256",
            m.file
        )));
    }
    let table = parse_csv(
        std::str::from_utf8(bytes).map_err(|_| Error("CSV is not UTF-8".into()))?,
        &m.key,
    )?;
    let have: BTreeSet<&String> = table.cells.keys().collect();
    let want: BTreeSet<&String> = m.required.iter().collect();
    if want.len() != m.required.len() {
        return Err(Error("manifest repeats a required identifier".into()));
    }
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

/// Projection input comes from the same verified source read as the inventory.
pub(crate) fn evaluate_captured<'a>(
    manifest: &str,
    dataset: impl FnOnce(&str) -> Result<&'a str>,
) -> Result<Evaluation> {
    let m = parse_manifest(&serde_json::from_str(manifest)?)?;
    let text = dataset(&m.file)?;
    let (m, table) = load_bytes(m, text.as_bytes())?;
    evaluate_table(m, table)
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
    Ok(evaluate_table(m, table)?.cli_value())
}

fn evaluate_table(m: Manifest, table: Table) -> Result<Evaluation> {
    let prefix = format!(
        "{}/{}/{}@{}",
        m.scope.lab, m.scope.project, m.dataset.alias, m.dataset.revision
    );
    let mut samples = BTreeMap::new();
    let mut indices = BTreeSet::new();
    for (id, row) in table.cells {
        let n = numeric(&row, &id, m.rule.columns())?;
        let input = m.rule.input(&n);
        let value = input.evaluate(&id)?;
        if let (Some(g), SampleInput::Exponential { s, .. }) = (m.grid, input) {
            indices.insert(grid_index(g, s)?);
        }
        let identity = format!("{prefix}#{id}");
        samples.insert(
            id,
            Sample {
                identity,
                input,
                value,
                exceeds: m.rule.exceeds(value, m.threshold),
            },
        );
    }
    let declared = m
        .grid
        .map(|(a, s, b)| {
            (((b - a) / s).round() as usize)
                .checked_add(1)
                .ok_or_else(|| Error("declared grid is too large".into()))
        })
        .transpose()?;
    if let Some(d) = declared {
        if indices.len() != samples.len() || indices.len() != d {
            return Err(Error(
                "the samples do not cover the declared grid exactly once".into(),
            ));
        }
    }
    let views = m
        .views
        .into_iter()
        .map(|(name, ids)| {
            let count = ids.len();
            let mut max_abs = 0.0_f64;
            let mut exceedances = Vec::new();
            for (position, id) in ids.iter().enumerate() {
                let sample = &samples[id];
                max_abs = max_abs.max(sample.value.abs());
                if sample.exceeds {
                    exceedances.push(position);
                }
            }
            let coverage = Coverage {
                samples: count,
                grid_points_declared: declared,
                grid_points_in_view: declared.map(|_| count),
            };
            (
                name,
                View {
                    ids,
                    coverage,
                    max_abs,
                    exceedances,
                },
            )
        })
        .collect();
    Ok(Evaluation {
        scope: m.scope,
        claim: m.claim,
        dataset: m.dataset,
        method: m.rule,
        threshold: m.threshold,
        declared_grid: m.grid.map(|(start, step, end)| Grid { start, step, end }),
        views,
        samples,
    })
}

impl Evaluation {
    fn cli_value(&self) -> Value {
        let views: serde_json::Map<_, _> = self
            .views
            .iter()
            .map(|(name, view)| {
                let row = |id: &String| {
                    let sample = &self.samples[id];
                    json!({"key": id, "sample": sample.identity, "value": sample.value})
                };
                let values: Vec<_> = view.ids.iter().map(row).collect();
                let exceedances: Vec<_> = view
                    .exceedances
                    .iter()
                    .map(|position| row(&view.ids[*position]))
                    .collect();
                (
                    name.clone(),
                    json!({
                        "count": view.ids.len(), "coverage": view.coverage, "max_abs": view.max_abs,
                        "exceedances": exceedances, "values": values,
                    }),
                )
            })
            .collect();
        json!({
            "scope": self.scope,
            "claim": self.claim,
            "dataset": self.dataset,
            "rule": self.method.id(),
            "unit": self.method.unit(),
            "comparison": self.method.comparison(),
            "threshold": self.threshold,
            "sampled_result": views,
            "inference": "result of the listed samples only; it does not establish the claim beyond them",
        })
    }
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
