//! What changed in a repository since a revision the researcher last looked at.
use crate::git::{Git, Result};
use crate::record;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub fn changes(git: &Git, from: &str, to: &str) -> Result<Value> {
    let (a, b) = (git.commit(from)?, git.commit(to)?);
    let tags = git.tags()?;
    let linear = git.is_ancestor(&a, &b)?;
    let tags_after: Vec<String> = tags
        .iter()
        .filter(|t| {
            git.is_ancestor(&t.commit, &b).unwrap_or(false)
                && !git.is_ancestor(&t.commit, &a).unwrap_or(false)
        })
        .map(|t| t.name.clone())
        .collect();
    let (old, new) = (record::load(git, &a)?, record::load(git, &b)?);
    let status = |s: &record::Snapshot| -> BTreeMap<String, String> {
        s.records
            .iter()
            .map(|r| (r.id.clone(), r.status().unwrap_or("").to_string()))
            .collect()
    };
    let (so, sn) = (status(&old), status(&new));
    let added: Vec<&String> = sn.keys().filter(|k| !so.contains_key(*k)).collect();
    let removed: Vec<&String> = so.keys().filter(|k| !sn.contains_key(*k)).collect();
    let changed: Vec<Value> = sn
        .iter()
        .filter(|(k, v)| so.get(*k).is_some_and(|o| o != *v))
        .map(|(k, v)| json!({"record": k, "from": so[k], "to": v}))
        .collect();
    let dirs = ["data"];
    Ok(json!({
        "from_is_ancestor_of_to": linear,
        "from": Git::short(&a),
        "to": Git::short(&b),
        "commits": git.count(&format!("{a}..{b}"))?,
        "tags_after": tags_after,
        "records_added": added,
        "records_removed": removed,
        "status_changes": changed,
        "data_files_added": git.added_between(&a, &b, &dirs)?,
    }))
}
