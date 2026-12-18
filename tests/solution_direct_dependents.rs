use pulse::solution::{
    relations::{Endpoint, EvidenceRole, Origin},
    timeline::{ReviewChange, ReviewEvent, ReviewJournal},
    Mapping, Workspace,
};
use std::{fs, sync::Arc};

fn fixture() -> (Workspace, Endpoint, Endpoint, Endpoint) {
    let map: Mapping =
        serde_json::from_slice(&fs::read("docs/examples/solution/local.json").unwrap()).unwrap();
    let w = Workspace::load(
        fs::read_to_string("docs/examples/solution/research.solution.json").unwrap(),
        &map,
    )
    .unwrap();
    let find = |suffix: &str| {
        w.relationships
            .nodes()
            .find(|e| e.key.ends_with(suffix))
            .unwrap()
            .clone()
    };
    let claim = find("/papers/claims/C-0013.md");
    let alias = find("/replication/model/study/claims/C-0013.md");
    assert_ne!(claim, alias);
    let target = find("/questions/Q-0001.md");
    (w, claim, alias, target)
}

fn event(id: &str, sequence: u64, claim: &Endpoint, change: ReviewChange) -> ReviewEvent {
    ReviewEvent {
        id: id.into(),
        sequence,
        occurred_at: 20 - sequence as i64,
        author: "author".into(),
        reviewer: "editor".into(),
        claim: claim.clone(),
        change,
    }
}

fn record(basis: Vec<Endpoint>) -> ReviewChange {
    ReviewChange::Record {
        role: EvidenceRole::Challenges,
        basis,
        reason: "recorded reason".into(),
    }
}

#[test]
fn exact_basis_lookup_shares_provenance_and_retains_joint_missing_and_cycles() {
    let (w, basis, alias, target) = fixture();
    let old = Endpoint {
        revision: "older".into(),
        ..basis.clone()
    };
    let missing = Endpoint {
        revision: "older".into(),
        ..alias.clone()
    };
    let lab = &w.manifest.lab_id;
    let solution = &w.manifest.solution_id;
    let journal = ReviewJournal {
        lab_id: lab.clone(),
        solution_id: solution.clone(),
        events: vec![
            event(
                "exact",
                1,
                &target,
                record(vec![basis.clone(), basis.clone()]),
            ),
            event(
                "joint",
                3,
                &target,
                record(vec![basis.clone(), missing.clone()]),
            ),
            event("self", 4, &basis, record(vec![basis.clone()])),
            event("old", 5, &target, record(vec![old.clone()])),
            event(
                "close",
                7,
                &target,
                ReviewChange::Withdraw {
                    supersedes: "exact".into(),
                    reason: "withdrawn".into(),
                },
            ),
        ],
    };
    let empty = journal.graph(&w, 0).unwrap();
    assert_eq!(
        empty
            .direct_dependents(lab, solution, &basis, 0, 10)
            .unwrap()
            .total,
        0
    );
    let graph = journal.graph(&w, 6).unwrap();
    let page = graph
        .direct_dependents(lab, solution, &basis, 0, 1)
        .unwrap();
    assert_eq!(
        (page.recorded_through, page.total, page.offset, page.limit),
        (5, 3, 0, 1)
    );
    let exact = &page.rows[0];
    assert_eq!(exact.entry.id, "exact");
    assert_eq!(exact.entry.basis, [basis.clone(), basis.clone()]);
    assert!(!exact.circular);
    assert!(exact.missing.is_empty());
    let neighbors = graph.index.neighbors(&basis, None, 0, 100).unwrap();
    assert!(neighbors.categories.iter().flat_map(|c| &c.rows).any(
        |r| matches!(&r.origin, Origin::Journal { entry } if Arc::ptr_eq(entry, &exact.entry))
    ));
    let page = graph
        .direct_dependents(lab, solution, &basis, 1, 100)
        .unwrap();
    assert_eq!(page.total, 3);
    assert_eq!(page.rows.len(), 2);
    assert_eq!(page.rows[0].entry.id, "joint");
    assert_eq!(&*page.rows[0].missing, std::slice::from_ref(&missing));
    assert_eq!(&*page.rows[0].claim, &target);
    assert!(page.rows[1].circular);
    assert_eq!(page.rows[1].entry.id, "self");
    assert_eq!(
        graph
            .direct_dependents(lab, solution, &alias, 0, 10)
            .unwrap()
            .total,
        0
    );
    let old_page = graph.direct_dependents(lab, solution, &old, 0, 10).unwrap();
    assert_eq!(&*old_page.rows[0].missing, std::slice::from_ref(&old));
    assert!(graph
        .direct_dependents(lab, "other", &basis, 0, 10)
        .is_err());
    assert!(graph
        .direct_dependents("other", solution, &basis, 0, 10)
        .is_err());
    assert!(graph
        .direct_dependents(lab, solution, &basis, 0, 0)
        .is_err());
    assert!(graph
        .direct_dependents(lab, solution, &basis, 0, 101)
        .is_err());
    assert!(graph
        .direct_dependents(lab, solution, &basis, usize::MAX, 10)
        .unwrap()
        .rows
        .is_empty());
    let latest = journal.graph(&w, u64::MAX).unwrap();
    let page = latest
        .direct_dependents(lab, solution, &basis, 0, 10)
        .unwrap();
    assert_eq!(page.total, 2);
    assert_eq!(page.rows[0].entry.id, "joint");
}
