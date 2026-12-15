//! Which record formats a repository uses at a revision. A repository can use more than one.
use crate::git::{Git, Result};
use crate::{record, registry};
use serde_json::{json, Value};

pub fn detect(git: &Git, rev: &str) -> Result<Value> {
    let commit = git.commit(rev)?;
    // Presence only: nothing is parsed here, so this is cheap enough to run over a whole workspace.
    let has_ids = git.read(&commit, "IDS.txt").ok().flatten().is_some();
    let mut record_files = 0;
    for dir in record::KINDS {
        record_files += git
            .list(&commit, dir)?
            .iter()
            .filter(|n| n.strip_suffix(".md").is_some_and(record::is_id))
            .count();
    }
    let mut found = Vec::new();
    if has_ids || record_files > 0 {
        found.push(json!({"format": "researchgraph", "evidence": format!("{record_files} record files{}", if has_ids { ", IDS.txt present" } else { "" }), "command": "pulse scan"}));
    }
    let reg = registry::load(git, &mut git.batch()?, &commit)?;
    if !reg.claims.is_empty() || !reg.unparsable.is_empty() || !reg.malformed.is_empty() {
        found.push(json!({"format": "registry-toml", "evidence": format!("{} claims in registry/*.toml", reg.claims.len()), "command": "pulse registry"}));
    }
    Ok(json!({
        "formats": found,
        "note": if found.is_empty() { "no known record format; nothing was read" } else { "" },
    }))
}
