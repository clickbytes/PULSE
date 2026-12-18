//! A second record format: claims kept as `[[claim]]` tables in `registry/*.toml` (time-matters).
//! The history is read the same way as for Markdown records: from git objects, never a checkout.
use crate::git::{Batch, Error, Git, Result};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Claim {
    pub id: String,
    pub file: String,
    pub status: String,
    pub kind: String,
    pub statement: String,
    pub assumes: usize,
    pub evidence: usize,
}

/// Everything read from the registry at one commit. Nothing is dropped without a trace.
#[derive(Default)]
pub struct Loaded {
    pub claims: Vec<Claim>,
    /// Files that could not be read as UTF-8 TOML, or are not files.
    pub unparsable: Vec<String>,
    /// Claim entries that are skipped because they are malformed, with the reason.
    pub malformed: Vec<Value>,
}

/// Claims of every registry file at one commit.
pub fn load(git: &Git, batch: &mut Batch, rev: &str) -> Result<Loaded> {
    let mut out = Loaded::default();
    let names = match batch.list(rev, "registry") {
        Ok(Some(n)) => n,
        _ => git.list(rev, "registry")?,
    };
    for name in names {
        if !name.ends_with(".toml") {
            continue;
        }
        let path = format!("registry/{name}");
        let text = match batch.read_text(rev, &path) {
            Ok(Some(t)) => t,
            Ok(None) => continue,
            Err(_) => {
                out.unparsable.push(path);
                continue;
            }
        };
        let Ok(doc) = text.trim_start_matches('\u{feff}').parse::<toml::Table>() else {
            out.unparsable.push(path);
            continue;
        };
        let items = match doc.get("claim") {
            Some(toml::Value::Array(a)) => a.as_slice(),
            Some(_) => {
                out.malformed.push(json!({"file": path, "reason": "`claim` must be an array of tables ([[claim]])"}));
                continue;
            }
            None => continue,
        };
        for (i, item) in items.iter().enumerate() {
            let bad = |reason: &str| json!({"file": path, "index": i, "reason": reason});
            let Some(c) = item.as_table() else {
                out.malformed.push(bad("entry is not a table"));
                continue;
            };
            let text_of = |k: &str| c.get(k).and_then(|v| v.as_str()).map(str::to_string);
            let n = |k: &str| c.get(k).and_then(|v| v.as_array()).map_or(0, Vec::len);
            let Some(id) = text_of("id").filter(|s| !s.is_empty()) else {
                out.malformed.push(bad("claim without a text id"));
                continue;
            };
            let Some(status) = text_of("status") else {
                out.malformed
                    .push(bad(&format!("{id}: status is missing or not text")));
                continue;
            };
            out.claims.push(Claim {
                id,
                file: path.clone(),
                status,
                kind: text_of("kind").unwrap_or_default(),
                statement: text_of("statement").unwrap_or_default(),
                assumes: n("assumes"),
                evidence: n("evidence"),
            });
        }
    }
    Ok(out)
}

fn counts<'a>(it: impl Iterator<Item = &'a str>) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for k in it {
        *m.entry(k.to_string()).or_default() += 1;
    }
    m
}

pub fn summary(git: &Git, rev: &str) -> Result<Value> {
    let Loaded {
        claims,
        unparsable: bad,
        malformed,
    } = load(git, &mut git.batch()?, rev)?;
    if claims.is_empty() && bad.is_empty() && malformed.is_empty() {
        return Err(Error(
            "no registry/*.toml with [[claim]] tables at this revision".into(),
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    let duplicates: Vec<&str> = claims
        .iter()
        .filter(|c| !seen.insert(c.id.as_str()))
        .map(|c| c.id.as_str())
        .collect();
    Ok(json!({
        "claims": claims.len(),
        "status_counts": counts(claims.iter().map(|c| c.status.as_str())),
        "kind_counts": counts(claims.iter().map(|c| c.kind.as_str())),
        "claims_per_file": counts(claims.iter().map(|c| c.file.as_str())),
        "with_assumes": claims.iter().filter(|c| c.assumes > 0).count(),
        "with_evidence": claims.iter().filter(|c| c.evidence > 0).count(),
        "unparsable_files": bad,
        "malformed_claims": malformed,
        "duplicate_ids": duplicates,
    }))
}

type State = BTreeMap<String, (String, String)>;

fn state_at(
    git: &Git,
    batch: &mut Batch,
    cache: &mut std::collections::HashMap<String, State>,
    unreadable: &mut std::collections::BTreeSet<String>,
    commit: &str,
) -> Result<State> {
    if let Some(s) = cache.get(commit) {
        return Ok(s.clone());
    }
    let loaded = load(git, batch, commit)?;
    if !loaded.unparsable.is_empty() || !loaded.malformed.is_empty() {
        unreadable.insert(commit.to_string());
    }
    let state: State = loaded
        .claims
        .into_iter()
        .map(|c| (c.id, (c.status, c.statement)))
        .collect();
    cache.insert(commit.to_string(), state.clone());
    Ok(state)
}

/// Status transitions and statement edits: each commit that changed the registry is compared with
/// its parents and counts only for values no parent had (git's combined-diff rule), so a change on a
/// side branch is neither hidden by a merge nor counted twice.
pub fn history(git: &Git, rev: &str) -> Result<Value> {
    let commits = git.changes_of(rev, "registry")?;
    let mut batch = git.batch()?;
    let mut cache = std::collections::HashMap::new();
    let mut unreadable = std::collections::BTreeSet::new();
    let (mut transitions, mut edits) = (Vec::new(), Vec::new());
    for (c, parents) in &commits {
        let now = state_at(git, &mut batch, &mut cache, &mut unreadable, c)?;
        let mut before = Vec::new();
        for p in parents {
            before.push(state_at(git, &mut batch, &mut cache, &mut unreadable, p)?);
        }
        for (id, (status, statement)) in &now {
            let had: Vec<&(String, String)> = before.iter().filter_map(|s| s.get(id)).collect();
            let Some(first) = had.first() else { continue };
            if had.iter().all(|(ps, _)| ps != status) {
                transitions.push(json!([id, Git::short(c), first.0, status]));
            }
            if had.iter().all(|(_, pt)| pt != statement) {
                edits.push(json!([id, Git::short(c)]));
            }
        }
    }
    let pair = |t: &Value| {
        format!(
            "{}->{}",
            t[2].as_str().unwrap_or(""),
            t[3].as_str().unwrap_or("")
        )
    };
    let pairs = counts(
        transitions
            .iter()
            .map(pair)
            .collect::<Vec<_>>()
            .iter()
            .map(String::as_str),
    );
    let mut with: Vec<&str> = transitions.iter().filter_map(|t| t[0].as_str()).collect();
    with.sort();
    with.dedup();
    Ok(json!({
        "commits_touching_registry": commits.len(),
        "status_transitions": transitions.len(),
        "claims_with_transition": with.len(),
        "transition_pairs": pairs,
        "statement_edits": edits,
        "transitions": transitions,
        // Commits where a registry file did not parse or an entry was malformed. Claims in such a
        // commit are missing from the comparison, so a change across it can be lost; it is reported.
        "commits_with_unreadable_registry": unreadable.iter().map(|c| Git::short(c)).collect::<Vec<_>>(),
    }))
}
