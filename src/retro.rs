//! Historical and retrospective answers about one record (A06). The historical answer is read from
//! the commit it names and cannot change when later commits arrive. The retrospective answer
//! compares it with a later revision: what was corrected and which records depend on it.
use crate::git::{Git, Result};
use crate::{record, relations};
use serde_json::{json, Value};
use std::collections::{BTreeSet, VecDeque};

/// Statuses that mean the record no longer stands.
const WITHDRAWN: [&str; 2] = ["withdrawn", "retracted"];
/// Edge kinds that are a record's own support, as opposed to a mention in prose.
const SUPPORT: [&str; 4] = ["assumes", "evidence", "sources", "needs"];

/// One declared edge: (from record, field, to record).
type Edge = (String, String, String);

fn edges_of(snap: &record::Snapshot) -> Vec<Edge> {
    let text = |e: &Value, i: usize| e[i].as_str().unwrap_or("").to_string();
    relations::graph(snap)["edges"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|e| (text(e, 0), text(e, 1), text(e, 2)))
                .collect()
        })
        .unwrap_or_default()
}

fn view(git: &Git, rev: &str, id: &str) -> Result<(Value, BTreeSet<String>)> {
    let snap = record::load(git, rev)?;
    let support: BTreeSet<String> = edges_of(&snap)
        .into_iter()
        .filter(|(f, k, _)| f == id && SUPPORT.contains(&k.as_str()))
        .map(|(_, _, t)| t)
        .collect();
    let rec = snap.records.iter().find(|r| r.id == id);
    let v = json!({
        "commit": Git::short(&snap.commit),
        "present": rec.is_some(),
        "status": rec.and_then(|r| r.status()),
        "statement": rec.and_then(|r| r.statement()),
        "support": support,
    });
    Ok((v, support))
}

/// The record as it stood at `at`, and what a later look at `now` corrects.
pub fn retrospect(git: &Git, id: &str, at: &str, now: &str) -> Result<Value> {
    let (then, then_support) = view(git, at, id)?;
    let (cur, cur_support) = view(git, now, id)?;
    // Records that depend on this one, directly or through other records, as of `now`.
    let snap = record::load(git, now)?;
    let all = edges_of(&snap);
    let mut seen = BTreeSet::from([id.to_string()]);
    let mut queue = VecDeque::from([(id.to_string(), 0usize)]);
    let mut affected = Vec::new();
    while let Some((cur_id, depth)) = queue.pop_front() {
        for (f, k, t) in &all {
            if t == &cur_id && k != "mentions" && seen.insert(f.clone()) {
                affected.push(json!({"record": f, "via": k, "depth": depth + 1}));
                queue.push_back((f.clone(), depth + 1));
            }
        }
    }
    // Prose citations are a separate kind of evidence and are not mixed into `affected`.
    let cited_in_prose: Vec<String> = relations::cites(&snap)["edges"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|e| e[2] == id)
                .filter_map(|e| e[0].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let status_then = then["status"].as_str().map(str::to_string);
    let status_now = cur["status"].as_str().map(str::to_string);
    let withdrawn = status_now
        .as_deref()
        .is_some_and(|s| WITHDRAWN.contains(&s))
        || (then["present"] == true && cur["present"] == false);
    Ok(json!({
        "claim": id,
        "historical": then,
        "current": cur,
        "corrections": {
            "status_changed": status_then != status_now,
            "statement_changed": then["statement"] != cur["statement"],
            "support_added": cur_support.difference(&then_support).collect::<Vec<_>>(),
            "support_removed": then_support.difference(&cur_support).collect::<Vec<_>>(),
            "withdrawn": withdrawn,
        },
        "affected": affected,
        "cited_in_prose_by": cited_in_prose,
    }))
}
