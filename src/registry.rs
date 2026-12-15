//! A second record format: claims kept as `[[claim]]` tables in `registry/*.toml` (time-matters).
//! The history is read the same way as for Markdown records: from git objects, never a checkout.
use crate::git::{Batch, Error, Git, Result};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub struct Claim {
    pub id: String,
    pub file: String,
    pub status: String,
    pub kind: String,
    pub statement: String,
    pub assumes: usize,
    pub evidence: usize,
}

/// Claims of every parsable registry file at one commit, and the files that could not be parsed.
pub fn load(git: &Git, batch: &mut Batch, rev: &str) -> Result<(Vec<Claim>, Vec<String>)> {
    let (mut claims, mut bad) = (Vec::new(), Vec::new());
    for name in git.list(rev, "registry")? {
        if !name.ends_with(".toml") {
            continue;
        }
        let path = format!("registry/{name}");
        let Some(text) = batch.read_text(rev, &path)? else {
            continue;
        };
        let Ok(doc) = text.parse::<toml::Table>() else {
            bad.push(path);
            continue;
        };
        let Some(items) = doc.get("claim").and_then(|c| c.as_array()) else {
            continue;
        };
        for c in items.iter().filter_map(|c| c.as_table()) {
            let s = |k: &str| c.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let n = |k: &str| c.get(k).and_then(|v| v.as_array()).map_or(0, Vec::len);
            claims.push(Claim {
                id: s("id"),
                file: path.clone(),
                status: s("status"),
                kind: s("kind"),
                statement: s("statement"),
                assumes: n("assumes"),
                evidence: n("evidence"),
            });
        }
    }
    Ok((claims, bad))
}

fn counts<'a>(it: impl Iterator<Item = &'a str>) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for k in it {
        *m.entry(k.to_string()).or_default() += 1;
    }
    m
}

pub fn summary(git: &Git, rev: &str) -> Result<Value> {
    let (claims, bad) = load(git, &mut git.batch()?, rev)?;
    if claims.is_empty() && bad.is_empty() {
        return Err(Error(
            "no registry/*.toml with [[claim]] tables at this revision".into(),
        ));
    }
    Ok(json!({
        "claims": claims.len(),
        "status_counts": counts(claims.iter().map(|c| c.status.as_str())),
        "kind_counts": counts(claims.iter().map(|c| c.kind.as_str())),
        "claims_per_file": counts(claims.iter().map(|c| c.file.as_str())),
        "with_assumes": claims.iter().filter(|c| c.assumes > 0).count(),
        "with_evidence": claims.iter().filter(|c| c.evidence > 0).count(),
        "unparsable_files": bad,
    }))
}

/// Status transitions and statement edits between consecutive commits that touched the registry.
pub fn history(git: &Git, rev: &str) -> Result<Value> {
    let commits = {
        let mut v = git.lines_pub(&["log", "--format=%H", rev, "--", "registry"])?;
        v.reverse();
        v
    };
    let mut batch = git.batch()?;
    let mut prev: BTreeMap<String, (String, String)> = BTreeMap::new();
    let (mut transitions, mut edits) = (Vec::new(), Vec::new());
    for c in &commits {
        let (claims, _) = load(git, &mut batch, c)?;
        let now: BTreeMap<String, (String, String)> = claims
            .into_iter()
            .map(|c| (c.id, (c.status, c.statement)))
            .collect();
        let mut here: Vec<(&String, &(String, String))> = now.iter().collect();
        here.sort();
        for (id, (status, statement)) in here {
            if let Some((ps, pt)) = prev.get(id) {
                if ps != status {
                    transitions.push(json!([id, Git::short(c), ps, status]));
                }
                if pt != statement {
                    edits.push(json!([id, Git::short(c)]));
                }
            }
        }
        prev = now;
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
    }))
}
