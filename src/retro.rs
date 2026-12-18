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
pub(crate) const SUPPORT: [&str; 4] = ["assumes", "evidence", "sources", "needs"];

/// One declared edge: (from record, field, to record).
pub(crate) type Edge = (String, String, String);

pub(crate) fn edges_of(snap: &record::Snapshot) -> Vec<Edge> {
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

fn view(snap: &record::Snapshot, id: &str) -> (Value, BTreeSet<String>) {
    let support: BTreeSet<String> = edges_of(snap)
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
    (v, support)
}

/// Records that declare a reliance on `id`, directly or through others, breadth first: (record, the
/// field it was reached by, distance). Prose mentions are not reliance. One pass over an index, so a
/// chain of tens of thousands of records stays linear.
pub(crate) fn dependants(edges: &[Edge], id: &str) -> Vec<(String, String, usize)> {
    let mut into: std::collections::HashMap<&str, Vec<(&str, &str)>> =
        std::collections::HashMap::new();
    for (f, k, t) in edges.iter().filter(|e| e.1 != "mentions") {
        into.entry(t.as_str())
            .or_default()
            .push((f.as_str(), k.as_str()));
    }
    let mut seen = BTreeSet::from([id.to_string()]);
    let mut queue = VecDeque::from([(id.to_string(), 0usize)]);
    let mut out = Vec::new();
    while let Some((cur, depth)) = queue.pop_front() {
        for (f, k) in into.get(cur.as_str()).into_iter().flatten() {
            if seen.insert((*f).to_string()) {
                out.push(((*f).to_string(), (*k).to_string(), depth + 1));
                queue.push_back(((*f).to_string(), depth + 1));
            }
        }
    }
    out
}

/// The record as it stood at `at`, and what a later look at `now` corrects.
pub fn retrospect(git: &Git, id: &str, at: &str, now: &str) -> Result<Value> {
    if !git.is_ancestor(at, now)? {
        return Err(crate::git::Error(format!(
            "{at} is not an ancestor of {now}; a retrospective answer looks forward in history"
        )));
    }
    // Each commit is read once (REVIEW-IT3 S12), also when `at` and `now` name the same commit.
    let snap = record::load(git, now)?;
    let then_snap = if git.commit(at)? == snap.commit {
        None
    } else {
        Some(record::load(git, at)?)
    };
    let (then, then_support) = view(then_snap.as_ref().unwrap_or(&snap), id);
    let (cur, cur_support) = view(&snap, id);
    // Records that depend on this one, directly or through other records, as of `now`.
    let all = edges_of(&snap);
    let affected: Vec<Value> = dependants(&all, id)
        .into_iter()
        .map(|(f, k, depth)| json!({"record": f, "via": k, "depth": depth}))
        .collect();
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
    // Only a status says "withdrawn". A record that is absent now was deleted, renamed or moved; the
    // file path alone cannot tell which, so that is reported as its own fact.
    let withdrawn = status_now
        .as_deref()
        .is_some_and(|s| WITHDRAWN.contains(&s.to_ascii_lowercase().as_str()));
    let absent_now = then["present"] == true && cur["present"] == false;
    Ok(json!({
        "claim": id,
        "historical": then,
        "current": cur,
        "corrections": {
            "status_changed": status_then != status_now,
            "statement_changed": then["statement"] != cur["statement"],
            "absent_at_now": absent_now,
            "support_added": if absent_now { Value::Null } else { json!(cur_support.difference(&then_support).collect::<Vec<_>>()) },
            "support_removed": if absent_now { Value::Null } else { json!(then_support.difference(&cur_support).collect::<Vec<_>>()) },
            "withdrawn": withdrawn,
        },
        "affected": affected,
        "cited_in_prose_by": cited_in_prose,
    }))
}
