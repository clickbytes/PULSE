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
    // Claims whose statement differs between the two revisions. The class says where the edit sits
    // relative to the claim's first tag, as in `pulse edits`: after it, before it, or across it.
    let mut statement_edits = Vec::new();
    for r in new.records.iter().filter(|r| r.dir == "claims") {
        let Some(before) = old.records.iter().find(|o| o.id == r.id && o.dir == r.dir) else {
            continue;
        };
        if before.statement() == r.statement() {
            continue;
        }
        let path = format!("claims/{}.md", r.id);
        let class = match crate::timeline::first_tag(git, &tags, &path)? {
            None => "unreleased",
            Some(t) if git.is_ancestor(&t.commit, &a)? => "post-release",
            // A tag at the end of the window contains every edit in it; one strictly inside
            // splits the window into edits before and after the release.
            Some(t) if t.commit != b && git.is_ancestor(&t.commit, &b)? => "across first tag",
            Some(_) => "draft",
        };
        statement_edits.push(json!({"record": r.id, "class": class}));
    }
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
        "statement_edits": statement_edits,
        "data_files_added": git.added_between(&a, &b, &dirs)?,
    }))
}
