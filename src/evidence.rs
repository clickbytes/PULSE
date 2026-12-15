//! The evidence behind one record and what else rests on the same evidence (the question
//! "what changes if this evidence changes"). Read from declared fields only; prose citations are
//! listed separately because they do not say that a record relies on another.
use crate::git::{Git, Result};
use crate::retro::{edges_of, SUPPORT};
use crate::{record, relations};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub fn evidence(git: &Git, rev: &str, id: &str) -> Result<Value> {
    let snap = record::load(git, rev)?;
    let by_id: BTreeMap<&str, &record::Record> =
        snap.records.iter().map(|r| (r.id.as_str(), r)).collect();
    let edges = edges_of(&snap);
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
    let mut seen = BTreeSet::from([id.to_string()]);
    let mut queue = VecDeque::from([id.to_string()]);
    let mut rests_on_it = Vec::new();
    while let Some(cur) = queue.pop_front() {
        for (f, k, t) in &edges {
            if *t == cur && k != "mentions" && seen.insert(f.clone()) {
                rests_on_it.push(f.clone());
                queue.push_back(f.clone());
            }
        }
    }
    let cites = relations::cites(&snap);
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
    Ok(json!({
        "commit": Git::short(&snap.commit),
        "record": describe(id),
        "present": by_id.contains_key(id),
        "support": support,
        "rests_on_it": rests_on_it,
        "cited_in_prose_by": cited_by,
        "cites_in_prose": cites_out,
    }))
}
