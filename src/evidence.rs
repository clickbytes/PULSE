//! The evidence behind one record and what else rests on the same evidence (the question
//! "what changes if this evidence changes"). Read from declared fields only; prose citations are
//! listed separately because they do not say that a record relies on another.
use crate::git::{Git, Result};
use crate::retro::{dependants, edges_of, Edge, SUPPORT};
use crate::{record, relations};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub fn evidence(git: &Git, rev: &str, id: &str) -> Result<Value> {
    let snap = record::load(git, rev)?;
    let edges = edges_of(&snap);
    let cites = relations::cites(&snap);
    Ok(evidence_in(&snap, &edges, &cites, id))
}

/// The same answer from an already loaded snapshot, its declared edges and its prose citations,
/// so a caller that asks about many records loads the commit once (the window, `view::Session`).
pub(crate) fn evidence_in(
    snap: &record::Snapshot,
    edges: &[Edge],
    cites: &Value,
    id: &str,
) -> Value {
    let by_id: BTreeMap<&str, &record::Record> =
        snap.records.iter().map(|r| (r.id.as_str(), r)).collect();
    let describe = |rid: &str| match by_id.get(rid) {
        Some(r) => {
            json!({"id": rid, "kind": r.dir, "status": r.status(), "title": r.fields.get("title").map(|t| t.trim().trim_matches('"').to_string())})
        }
        None => json!({"id": rid, "kind": null, "status": null, "title": null, "missing": true}),
    };
    let targets: BTreeSet<&String> = edges
        .iter()
        .filter(|(f, k, _)| f == id && SUPPORT.contains(&k.as_str()))
        .map(|(_, _, t)| t)
        .collect();
    let support: Vec<Value> = targets
        .iter()
        .map(|t| {
            // Records other than this one that declare the same support.
            let also: BTreeSet<&String> = edges
                .iter()
                .filter(|(f, k, to)| to == *t && f != id && SUPPORT.contains(&k.as_str()))
                .map(|(f, _, _)| f)
                .collect();
            let mut d = describe(t);
            d["also_supports"] = json!(also);
            d
        })
        .collect();
    // Everything that declares a reliance on this record, directly or through others.
    let rests_on_it: Vec<String> = dependants(edges, id)
        .into_iter()
        .map(|(f, _, _)| f)
        .collect();
    let cited_by: Vec<&str> = cites["edges"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e[2] == id)
        .filter_map(|e| e[0].as_str())
        .collect();
    let cites_out: Vec<&str> = cites["edges"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e[0] == id)
        .filter_map(|e| e[2].as_str())
        .collect();
    json!({
        "commit": Git::short(&snap.commit),
        "record": describe(id),
        "present": by_id.contains_key(id),
        "support": support,
        "rests_on_it": rests_on_it,
        "cited_in_prose_by": cited_by,
        "cites_in_prose": cites_out,
    })
}
