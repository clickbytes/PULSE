//! Which record formats a repository uses at a revision. A repository can use more than one.
use crate::git::{Git, Result};
use crate::{record, registry};
use serde_json::{json, Value};

pub fn detect(git: &Git, rev: &str) -> Result<Value> {
    let snap = record::load(git, rev)?;
    let mut found = Vec::new();
    if !snap.ids.is_empty() || !snap.records.is_empty() {
        found.push(json!({"format": "researchgraph", "evidence": format!("{} records, {} identifiers in IDS.txt", snap.records.len(), snap.ids.len()), "command": "pulse scan"}));
    }
    let reg = registry::load(git, &mut git.batch()?, rev)?;
    let (claims, bad) = (&reg.claims, &reg.unparsable);
    if !claims.is_empty() || !bad.is_empty() || !reg.malformed.is_empty() {
        found.push(json!({"format": "registry-toml", "evidence": format!("{} claims in registry/*.toml", claims.len()), "command": "pulse registry"}));
    }
    let unread = snap.problems.iter().filter(|p| p.path != "IDS.txt").count();
    Ok(json!({
        "formats": found,
        "unread_record_files": unread,
        "note": if found.is_empty() { "no known record format; nothing was read" } else { "" },
    }))
}
