//! What needs the author's attention in one repository: records whose status says "not decided yet",
//! each with the records it waits for. Nothing here changes any record.
use crate::git::{Git, Result};
use crate::{record, registry, relations};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Statuses that mean someone still has to act or decide.
const ATTENTION: [&str; 2] = ["open", "proposed"];
/// Statuses that mean a record no longer holds anything up.
pub const SETTLED: [&str; 8] = [
    "done",
    "answered",
    "accepted",
    "closed",
    "superseded",
    "dropped",
    "withdrawn",
    "refuted",
];

pub(crate) fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .chars()
        .take(160)
        .collect()
}

/// A `needs` entry that names the author: `author` in any letter case. The one rule of this count,
/// of the queue order and filter (`view::QueueRow::needs_author`) and of the window (SH3-10).
pub fn names_author(need: &str) -> bool {
    need.eq_ignore_ascii_case("author")
}

pub fn inbox(git: &Git, rev: &str) -> Result<Value> {
    inbox_in(git, &record::load(git, rev)?)
}

/// The same answer from an already loaded snapshot (the window's per-commit cache).
pub(crate) fn inbox_in(git: &Git, snap: &record::Snapshot) -> Result<Value> {
    // Every status an identifier has: a duplicated id must not let one settled copy hide an open one.
    let mut status: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for r in &snap.records {
        if let Some(s) = r.status() {
            status
                .entry(r.id.as_str())
                .or_default()
                .push(s.to_ascii_lowercase());
        }
    }
    let graph = relations::graph(snap);
    let mut waits: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for e in graph["edges"].as_array().into_iter().flatten() {
        if e[1] == "blocked_by" {
            waits
                .entry(e[0].as_str().unwrap_or("").to_string())
                .or_default()
                .push(e[2].as_str().unwrap_or("").to_string());
        }
    }
    let mut items = Vec::new();
    for r in &snap.records {
        let s = r.status().unwrap_or("").to_ascii_lowercase();
        if !ATTENTION.contains(&s.as_str()) {
            continue;
        }
        // A blocker that is not in a settled state, or is not a record here at all, still blocks.
        let blockers: Vec<&String> = waits
            .get(&r.id)
            .into_iter()
            .flatten()
            .filter(|b| {
                !status
                    .get(b.as_str())
                    .is_some_and(|all| all.iter().all(|st| SETTLED.contains(&st.as_str())))
            })
            .collect();
        let field = |k: &str| {
            r.fields
                .get(k)
                .map(|v| v.trim().trim_matches('"').to_string())
                .filter(|v| !v.is_empty())
        };
        let title =
            field("title").unwrap_or_else(|| first_line(&r.statement().unwrap_or_default()));
        // `needs: [author]` names who has to act; the brackets are a list, not part of the name.
        let needs: Vec<String> = field("needs")
            .map(|v| {
                v.split([',', '\n'])
                    .map(|x| {
                        x.trim()
                            .trim_start_matches("- ")
                            .trim_matches(['[', ']', '"', '\'', ' '])
                            .to_string()
                    })
                    .filter(|x| !x.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        items.push(json!({
            "id": r.id,
            "kind": r.dir,
            "status": s,
            "title": title,
            "sort": field("sort"),
            "needs": needs,
            "waiting_on": blockers,
            "ready": blockers.is_empty(),
        }));
    }
    // Claims of a TOML registry (`registry/*.toml`) wait in the same way: `open` means undecided.
    let reg = registry::load(git, &mut git.batch()?, &snap.commit)?;
    for c in reg
        .claims
        .iter()
        .filter(|c| ATTENTION.contains(&c.status.to_ascii_lowercase().as_str()))
    {
        items.push(json!({
            "id": c.id,
            "kind": "registry claim",
            "status": c.status.to_ascii_lowercase(),
            "title": first_line(&c.statement),
            "claim_kind": c.kind,
            "file": c.file,
            "sort": null,
            "needs": [],
            "waiting_on": [],
            "ready": true,
        }));
    }
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for i in &items {
        *counts
            .entry(format!(
                "{} {}",
                i["kind"].as_str().unwrap_or(""),
                i["status"].as_str().unwrap_or("")
            ))
            .or_default() += 1;
    }
    Ok(json!({
        "commit": Git::short(&snap.commit),
        "count": items.len(),
        "ready": items.iter().filter(|i| i["ready"] == true).count(),
        // Registry files that did not parse hide their claims from this list; say so.
        "unreadable_registry_files": reg.unparsable,
        "malformed_registry_claims": reg.malformed.len(),
        "needs_author": items.iter().filter(|i| i["needs"].as_array().is_some_and(|n| n.iter().any(|x| x.as_str().is_some_and(names_author)))).count(),
        "counts": counts,
        "items": items,
    }))
}
