//! Relations between records of one repository, read from two places that must stay apart:
//! identifiers declared in front-matter fields, and Markdown links in record bodies ("mentions").
//! A mention is not a declared dependency and is never counted as one.
use crate::record::{is_id, Record, Snapshot};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// Front-matter fields whose values name other records. The edge kind is the field name.
pub const DECLARED_FIELDS: [&str; 10] = [
    "assumes",
    "evidence",
    "sources",
    "blocks",
    "blocked_by",
    "answered_by",
    "needs",
    "supersedes",
    "superseded_by",
    "question",
];

/// Every `X-0000` found anywhere in `s`, in order.
pub fn ids_in(s: &str) -> Vec<String> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 6 <= b.len() {
        if let Some(c) = s.get(i..i + 6).filter(|c| is_id(c)) {
            out.push(c.to_string());
            i += 6;
        } else {
            i += 1;
        }
    }
    out
}

/// Targets of Markdown links `[text](target)` that end in `<ID>.md`. Web links are ignored.
pub fn link_targets(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(i) = rest.find("](") {
        let after = &rest[i + 2..];
        let Some(end) = after.find(')') else { break };
        let target = after[..end]
            .split_whitespace()
            .next()
            .unwrap_or("")
            .split('#')
            .next()
            .unwrap_or("");
        if !target.starts_with("http") {
            if let Some(stem) = target.strip_suffix(".md") {
                if stem.len() >= 6
                    && stem.is_char_boundary(stem.len() - 6)
                    && is_id(&stem[stem.len() - 6..])
                {
                    out.push(stem[stem.len() - 6..].to_string());
                }
            }
        }
        rest = &after[end..];
    }
    out
}

fn edges_of(r: &Record, out: &mut BTreeSet<(String, String, String)>) {
    for f in DECLARED_FIELDS {
        if let Some(v) = r.fields.get(f) {
            for t in bounded_ids(v).into_iter().filter(|t| *t != r.id) {
                out.insert((r.id.clone(), f.to_string(), t));
            }
        }
    }
    for t in link_targets(&r.body) {
        out.insert((r.id.clone(), "mentions".into(), t));
    }
}

/// The text of a body with every Markdown link target `(...)` removed, keeping the link text.
fn without_link_targets(body: &str) -> String {
    let mut out = String::new();
    let mut rest = body;
    while let Some(i) = rest.find("](") {
        out.push_str(&rest[..i + 1]);
        let after = &rest[i + 2..];
        match after.find(')') {
            Some(end) => rest = &after[end + 1..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Identifiers cited in running text: `X-0000` not glued to a letter or digit on either side.
pub fn prose_ids(body: &str) -> Vec<String> {
    bounded_ids(&without_link_targets(body))
}

/// Identifiers not glued to a letter or digit on either side.
pub fn bounded_ids(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    ids_in(text)
        .into_iter()
        .zip(positions(text))
        .filter(|(_, at)| {
            let before_ok = *at == 0 || !b[*at - 1].is_ascii_alphanumeric();
            let after_ok = b.get(*at + 6).is_none_or(|c| !c.is_ascii_digit());
            before_ok && after_ok
        })
        .map(|(id, _)| id)
        .collect()
}

/// Start offsets of the identifiers `ids_in` finds, in the same order.
fn positions(s: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 6 <= s.len() {
        if s.get(i..i + 6).is_some_and(is_id) {
            out.push(i);
            i += 6;
        } else {
            i += 1;
        }
    }
    out
}

/// Identifiers cited in the prose of record bodies. Kept apart from declared relations and links.
pub fn cites(snap: &Snapshot) -> Value {
    let mut edges = BTreeSet::new();
    for r in &snap.records {
        for t in prose_ids(&r.body).into_iter().filter(|t| *t != r.id) {
            edges.insert((r.id.clone(), "cites".to_string(), t));
        }
    }
    let known: BTreeSet<&String> = snap.records.iter().map(|r| &r.id).collect();
    let mut by_prefix: BTreeMap<String, usize> = BTreeMap::new();
    let mut cited: BTreeMap<&String, usize> = BTreeMap::new();
    for (_, _, t) in &edges {
        *by_prefix.entry(t[..1].to_string()).or_default() += 1;
        *cited.entry(t).or_default() += 1;
    }
    let mut top: Vec<(&String, usize)> = cited.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let triple = |e: &(String, String, String)| json!([e.0, e.1, e.2]);
    let dangling: Vec<Value> = edges
        .iter()
        .filter(|e| !known.contains(&e.2))
        .map(triple)
        .collect();
    json!({
        "edge_count": edges.len(),
        "by_target_prefix": by_prefix,
        "dangling_count": dangling.len(),
        "dangling": dangling,
        "most_cited": top.iter().take(10).map(|(t, n)| json!([t, n])).collect::<Vec<_>>(),
        "edges": edges.iter().map(triple).collect::<Vec<_>>(),
    })
}

pub fn graph(snap: &Snapshot) -> Value {
    let mut edges = BTreeSet::new();
    snap.records.iter().for_each(|r| edges_of(r, &mut edges));
    let known: BTreeSet<&String> = snap.records.iter().map(|r| &r.id).collect();
    let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, k, _) in &edges {
        *by_kind.entry(k.as_str()).or_default() += 1;
    }
    let mentions = by_kind.get("mentions").copied().unwrap_or(0);
    let triple = |e: &(String, String, String)| json!([e.0, e.1, e.2]);
    json!({
        "records": snap.records.len(),
        "edge_count": edges.len(),
        "counts_by_kind": by_kind,
        "declared_only_count": edges.len() - mentions,
        "mentions_only_count": mentions,
        "edges": edges.iter().map(triple).collect::<Vec<_>>(),
        "dangling": edges.iter().filter(|e| !known.contains(&e.2)).map(triple).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_found_in_flow_lists_and_prose() {
        assert_eq!(ids_in("[S-0001, S-0003]"), ["S-0001", "S-0003"]);
        assert_eq!(ids_in("analysis/x.py, data/y.csv"), Vec::<String>::new());
        assert_eq!(ids_in("C-0012 and Q-0003."), ["C-0012", "Q-0003"]);
    }

    #[test]
    fn prose_citations_ignore_link_targets_and_glued_identifiers() {
        assert_eq!(
            prose_ids("See C-0003, and (Q-0002). Not FC-0004 or C-00055 or X-1234567."),
            ["C-0003", "Q-0002"]
        );
        assert_eq!(
            prose_ids("[the claim](../claims/C-0009.md) and D-0001"),
            ["D-0001"]
        );
        assert_eq!(
            prose_ids("[C-0007](C-0007.md)"),
            ["C-0007"],
            "link text is prose, the target is not"
        );
        assert!(prose_ids("").is_empty());
    }

    #[test]
    fn only_local_record_links_are_mentions() {
        let body = "See [claim](../claims/C-0003.md#statement), [web](https://x.org/C-0004.md), [file](analysis/run.py) and [q](Q-0002.md).";
        assert_eq!(link_targets(body), ["C-0003", "Q-0002"]);
        assert!(link_targets("[unclosed](C-0001.md").is_empty());
    }
}
