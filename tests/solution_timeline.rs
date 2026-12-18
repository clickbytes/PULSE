use pulse::solution::{
    relations::{Endpoint, EntityKind, EvidenceRole},
    timeline::{ReviewChange, ReviewDependents, ReviewEvent, ReviewJournal},
};
use std::collections::BTreeSet;

fn endpoint(name: &str, revision: &str) -> Endpoint {
    Endpoint {
        kind: EntityKind::Document,
        key: format!("lab/study/papers/{name}.md"),
        revision: revision.into(),
    }
}

fn event(id: &str, sequence: u64, day: i64, change: ReviewChange) -> ReviewEvent {
    ReviewEvent {
        id: id.into(),
        sequence,
        occurred_at: day * 86_400,
        author: "author".into(),
        reviewer: "reviewer".into(),
        claim: endpoint("claim", "v1"),
        change,
    }
}

fn journal() -> ReviewJournal {
    let basis = vec![endpoint("finding", "data-v1")];
    ReviewJournal {
        lab_id: "lab".into(),
        solution_id: "solution".into(),
        events: vec![
            event(
                "initial",
                3,
                1,
                ReviewChange::Record {
                    role: EvidenceRole::Supports,
                    basis: basis.clone(),
                    reason: "initial assessment".into(),
                },
            ),
            event(
                "corrected",
                5,
                5,
                ReviewChange::Correct {
                    supersedes: "initial".into(),
                    role: EvidenceRole::Challenges,
                    basis: basis.clone(),
                    reason: "rechecked selection".into(),
                },
            ),
            event(
                "tied",
                6,
                5,
                ReviewChange::Correct {
                    supersedes: "corrected".into(),
                    role: EvidenceRole::Inconclusive,
                    basis,
                    reason: "same-day scope review".into(),
                },
            ),
            event(
                "withdrawn",
                8,
                8,
                ReviewChange::Withdraw {
                    supersedes: "tied".into(),
                    reason: "source withdrawn".into(),
                },
            ),
        ],
    }
}

#[test]
fn delayed_evidence_correction_and_withdrawal_leave_history_reproducible() {
    let complete = journal();
    let claim = endpoint("claim", "v1");
    let dependent = endpoint("dependent", "v1");
    let transitive = endpoint("transitive", "v1");
    let unrelated = endpoint("unrelated", "v2");
    let dependents = ReviewDependents::from([
        (claim.clone(), BTreeSet::from([dependent.clone()])),
        (dependent.clone(), BTreeSet::from([transitive.clone()])),
        (transitive.clone(), BTreeSet::from([claim])),
        (endpoint("claim", "v2"), BTreeSet::from([unrelated])),
    ]);

    let empty = complete
        .overlay("lab", "solution", 2, 8, &dependents)
        .unwrap();
    assert!(empty.historical.is_empty());
    assert_eq!(empty.subsequent[0].event.id, "initial");
    assert_eq!(empty.subsequent[0].event.occurred_at, 86_400);

    let initial_only = ReviewJournal {
        events: complete.events[..1].to_vec(),
        ..complete.clone()
    };
    let day_four = initial_only
        .overlay("lab", "solution", 4, 4, &dependents)
        .unwrap();
    let retrospective = complete
        .overlay("lab", "solution", 4, 8, &dependents)
        .unwrap();
    assert_eq!(day_four.historical, retrospective.historical);
    assert_eq!(day_four.historical_active, retrospective.historical_active);
    assert_eq!(retrospective.historical_active[0].id, "initial");
    assert_eq!(
        retrospective
            .subsequent
            .iter()
            .map(|impact| impact.event.id.as_str())
            .collect::<Vec<_>>(),
        ["corrected", "tied", "withdrawn"]
    );
    assert_eq!(
        retrospective.subsequent[2].dependents,
        BTreeSet::from([dependent, transitive])
    );
    assert!(retrospective.current_active.is_empty());

    let tied_day = complete
        .overlay("lab", "solution", 5, 6, &dependents)
        .unwrap();
    assert_eq!(tied_day.historical_active[0].id, "corrected");
    assert_eq!(tied_day.current_active[0].id, "tied");
    assert_eq!(
        tied_day.current_active[0].occurred_at,
        tied_day.historical_active[0].occurred_at
    );
    let bytes = serde_json::to_vec(&complete).unwrap();
    let reloaded: ReviewJournal = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        reloaded
            .overlay("lab", "solution", 4, 8, &dependents)
            .unwrap(),
        retrospective
    );
}

#[test]
fn rejects_mismatched_identity_order_and_stale_or_retargeted_corrections() {
    let valid = journal();
    assert!(valid.validate("elsewhere", "solution").is_err());
    assert!(valid.validate("lab", "another").is_err());
    assert!(valid
        .overlay("lab", "solution", 5, 4, &ReviewDependents::new())
        .is_err());

    let mut invalid = valid.clone();
    invalid.events.swap(0, 1);
    assert!(invalid.validate("lab", "solution").is_err());

    let mut invalid = valid.clone();
    invalid.events[2].id = "initial".into();
    assert!(invalid.validate("lab", "solution").is_err());

    let mut invalid = valid.clone();
    invalid.events[2].claim.revision = "v2".into();
    assert!(invalid.validate("lab", "solution").is_err());

    let mut invalid = valid.clone();
    invalid.events[0].claim.revision.clear();
    assert!(invalid.validate("lab", "solution").is_err());

    let mut invalid = valid.clone();
    invalid.events[0].claim.key = "elsewhere/study/papers/claim.md".into();
    assert!(invalid.validate("lab", "solution").is_err());

    let stale = ReviewChange::Correct {
        supersedes: "initial".into(),
        role: EvidenceRole::Supports,
        basis: vec![endpoint("finding", "data-v1")],
        reason: "stale answer".into(),
    };
    let mut invalid = valid.clone();
    invalid.events[2].change = stale;
    assert!(invalid.validate("lab", "solution").is_err());

    let mut invalid = valid;
    invalid.events.push(event(
        "late",
        9,
        9,
        ReviewChange::Withdraw {
            supersedes: "tied".into(),
            reason: "already withdrawn".into(),
        },
    ));
    assert!(invalid.validate("lab", "solution").is_err());
}

#[test]
fn affected_dependent_assessments_remain_active_until_reviewed() {
    let mut journal = journal();
    let dependent = endpoint("dependent", "v1");
    journal.events.insert(
        0,
        ReviewEvent {
            claim: dependent.clone(),
            ..event(
                "dependent-review",
                2,
                2,
                ReviewChange::Record {
                    role: EvidenceRole::Supports,
                    basis: vec![endpoint("claim", "v1")],
                    reason: "independent assessment".into(),
                },
            )
        },
    );
    let dependents =
        ReviewDependents::from([(endpoint("claim", "v1"), BTreeSet::from([dependent.clone()]))]);
    let overlay = journal
        .overlay("lab", "solution", 4, 8, &dependents)
        .unwrap();
    assert_eq!(journal.at("lab", "solution", 4, 8).unwrap(), overlay);
    assert_eq!(
        overlay
            .current_active
            .iter()
            .map(|event| event.id.as_str())
            .collect::<Vec<_>>(),
        ["dependent-review"]
    );
    assert_eq!(
        overlay.subsequent.last().unwrap().dependents,
        BTreeSet::from([dependent])
    );
}

#[test]
fn event_time_compares_exact_dependencies_against_the_through_cut() {
    let a = endpoint("claim", "v1");
    let b = endpoint("dependent", "v1");
    let b2 = endpoint("dependent", "v2");
    let c = endpoint("transitive", "v1");
    let input = endpoint("finding", "data-v1");
    let review = |id, seq, claim: &Endpoint, change| ReviewEvent {
        claim: claim.clone(),
        ..event(id, seq, 1, change)
    };
    let record = |basis: Vec<_>| ReviewChange::Record {
        role: EvidenceRole::Supports,
        basis,
        reason: "recorded input".into(),
    };
    let correct = |id: &str, basis: Vec<_>| ReviewChange::Correct {
        supersedes: id.into(),
        role: EvidenceRole::Challenges,
        basis,
        reason: "changed scope".into(),
    };
    let complete = ReviewJournal {
        events: vec![
            review("a", 1, &a, record(vec![input.clone()])),
            review("b", 2, &b, record(vec![a.clone(), a.clone()])),
            review("b-independent", 4, &b, record(vec![a.clone()])),
            review("a-first-change", 5, &a, correct("a", vec![input.clone()])),
            review("a-self", 6, &a, record(vec![a.clone()])),
            review("b-change", 7, &b, correct("b", vec![input.clone()])),
            review(
                "a-second-change",
                8,
                &a,
                correct("a-first-change", vec![input.clone()]),
            ),
            review(
                "b-withdraw",
                9,
                &b,
                ReviewChange::Withdraw {
                    supersedes: "b-independent".into(),
                    reason: "basis removed".into(),
                },
            ),
            review("b-new-revision", 10, &b2, record(vec![a.clone()])),
            review("c-depends", 12, &c, record(vec![b2.clone()])),
            review("a-cycle", 13, &a, record(vec![c.clone()])),
            review("c-later", 15, &c, correct("c-depends", vec![input])),
        ],
        ..journal()
    };
    let history = complete.at("lab", "solution", 1, 14).unwrap();
    assert!(history
        .subsequent
        .iter()
        .all(|change| change.dependents.is_empty()));
    let newer = complete
        .impact_at_changes("lab", "solution", 1, 14)
        .unwrap();
    assert_eq!(
        (newer.historical_cut, newer.through, newer.through_sequence),
        (1, 14, 13)
    );
    let change = |id| {
        newer
            .changes
            .iter()
            .find(|change| change.event.id == id)
            .unwrap()
    };
    let first = change("a-first-change");
    let second = change("a-second-change");
    assert_eq!(first.before_sequence, 4);
    assert_eq!(second.before_sequence, 7);
    assert_eq!(first.before, BTreeSet::from([b.clone()]));
    assert_eq!(second.before, first.before);
    assert_eq!(*first.through, BTreeSet::from([b2.clone(), c.clone()]));
    assert!(std::sync::Arc::ptr_eq(&first.through, &second.through));
    assert_eq!(first.added_by_through, BTreeSet::from([b2, c]));
    assert_eq!(first.removed_by_through, BTreeSet::from([b]));
    assert!(newer
        .changes
        .iter()
        .all(|change| change.event.sequence < 15));
}
