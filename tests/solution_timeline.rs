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
