use pulse::solution::{
    relations::{
        AssessedLink, Direction, Endpoint, EntityKind, EvidenceRole, Origin, PathDirection,
        PathLimit, PathOptions, PathOutcome, RelationKind, Relationship, RelationshipIndex,
        ReviewState,
    },
    timeline::{ReviewChange, ReviewEvent, ReviewJournal},
    Mapping, Workspace,
};
use std::collections::BTreeSet;

fn endpoint(key: &str) -> Endpoint {
    Endpoint {
        kind: EntityKind::Document,
        key: key.into(),
        revision: "pinned".into(),
    }
}

fn assessed(id: &str, from: &Endpoint, to: &Endpoint, role: EvidenceRole) -> Relationship {
    AssessedLink {
        id: id.into(),
        source: from.clone(),
        target: to.clone(),
        role,
        author: "author".into(),
        reason: format!("basis of {id}"),
        basis: vec![from.clone()],
        reviewer: Some("reviewer".into()),
        review: ReviewState::Accepted,
    }
    .into()
}

fn evidence_only(direction: PathDirection) -> PathOptions {
    PathOptions {
        direction,
        kinds: BTreeSet::from([RelationKind::Evidence(EvidenceRole::Supports)]),
        ..PathOptions::default()
    }
}

#[test]
fn shortest_path_keeps_deterministic_direction_and_typed_provenance() {
    let a = endpoint("lab/study/papers/claims/C-0001.md");
    let b = endpoint("lab/study/papers/claims/C-0002.md");
    let c = endpoint("lab/other/model/claims/C-0002.md");
    let end = endpoint("lab/study/papers/claims/C-0003.md");
    let study = Endpoint {
        kind: EntityKind::Study,
        ..endpoint("lab/solution/study")
    };
    let graph = RelationshipIndex::new(
        [a.clone(), b.clone(), c.clone(), end.clone(), study.clone()],
        [
            assessed("via-b", &a, &b, EvidenceRole::Supports),
            assessed("b-to-end", &b, &end, EvidenceRole::Supports),
            assessed("via-c", &a, &c, EvidenceRole::Supports),
            assessed("c-to-end", &c, &end, EvidenceRole::Supports),
            assessed("shorter-other-role", &a, &end, EvidenceRole::Challenges),
            Relationship {
                source: study.clone(),
                target: a.clone(),
                origin: Origin::Contains,
            },
        ],
    )
    .unwrap();
    let whitelisted = evidence_only(PathDirection::Outgoing);
    let result = graph.find_path(&a, &end, &whitelisted, || false).unwrap();
    assert_eq!(result.outcome, PathOutcome::Found);
    assert_eq!(result.steps.len(), 2);
    assert_eq!(result.steps[0].edge.target, c);
    assert_eq!(result.steps[0].direction, Direction::Outgoing);
    assert!(matches!(&result.steps[0].edge.origin, Origin::Assessed {
        id, reason, reviewer: Some(reviewer), basis, ..
    } if id == "via-c" && reason == "basis of via-c" && reviewer == "reviewer" && basis == std::slice::from_ref(&a)));
    assert_eq!(result.stats.known_filtered, 3);

    let inbound = graph
        .find_path(&end, &a, &evidence_only(PathDirection::Incoming), || false)
        .unwrap();
    assert_eq!(inbound.outcome, PathOutcome::Found);
    assert_eq!(inbound.steps[0].direction, Direction::Incoming);
    assert_eq!(inbound.steps[0].edge.target, end);
    assert_eq!(inbound.steps[0].edge.source, c);
    let outgoing = graph.find_path(&end, &a, &whitelisted, || false).unwrap();
    assert_eq!(outgoing.outcome, PathOutcome::NoPath);
    let default = graph
        .find_path(&study, &a, &PathOptions::default(), || false)
        .unwrap();
    assert_eq!(default.outcome, PathOutcome::NoPath);
    assert_eq!(default.stats.known_filtered, 1);
    let membership = PathOptions {
        kinds: BTreeSet::from([RelationKind::Contains]),
        ..PathOptions::default()
    };
    assert_eq!(
        graph
            .find_path(&study, &a, &membership, || false)
            .unwrap()
            .steps
            .len(),
        1
    );

    let fork = RelationshipIndex::new(
        [a.clone(), b.clone(), end.clone()],
        [
            assessed("left", &a, &b, EvidenceRole::Supports),
            assessed("right", &end, &b, EvidenceRole::Supports),
        ],
    )
    .unwrap();
    assert_eq!(
        fork.find_path(&a, &end, &whitelisted, || false)
            .unwrap()
            .outcome,
        PathOutcome::NoPath
    );
    let mixed = fork
        .find_path(&a, &end, &evidence_only(PathDirection::Both), || false)
        .unwrap();
    assert_eq!(mixed.outcome, PathOutcome::Found);
    assert_eq!(
        mixed
            .steps
            .iter()
            .map(|step| step.direction)
            .collect::<Vec<_>>(),
        [Direction::Outgoing, Direction::Incoming]
    );
}

#[test]
fn revision_variants_cycles_and_isolation_have_distinct_limit_results() {
    let start = endpoint("lab/study/papers/claims/C-0001.md");
    let middle = Endpoint {
        revision: "newer".into(),
        ..start.clone()
    };
    let end = endpoint("lab/study/papers/claims/C-0003.md");
    let isolated = endpoint("lab/study/papers/claims/C-0004.md");
    let graph = RelationshipIndex::new(
        [start.clone(), middle.clone(), end.clone(), isolated.clone()],
        [
            assessed("revised", &start, &middle, EvidenceRole::Supports),
            assessed("back", &middle, &start, EvidenceRole::Supports),
            assessed("destination", &middle, &end, EvidenceRole::Supports),
        ],
    )
    .unwrap();
    let options = evidence_only(PathDirection::Both);
    assert!(graph
        .find_path(&start, &start, &options, || false)
        .unwrap()
        .steps
        .is_empty());
    assert!(graph
        .find_path(
            &start,
            &Endpoint {
                revision: "absent".into(),
                ..start.clone()
            },
            &options,
            || false
        )
        .is_err());
    let complete = graph.find_path(&start, &end, &options, || false).unwrap();
    assert_eq!(complete.outcome, PathOutcome::Found);
    assert_eq!(complete.steps[0].edge.target, middle);
    let complete = graph
        .find_path(&start, &isolated, &options, || false)
        .unwrap();
    assert_eq!(complete.outcome, PathOutcome::NoPath);
    assert_eq!(complete.stats.discovered, 3);
    assert!(complete.limits.is_empty());

    let depth = graph
        .find_path(
            &start,
            &end,
            &PathOptions {
                max_depth: 1,
                ..options.clone()
            },
            || false,
        )
        .unwrap();
    assert_eq!(depth.outcome, PathOutcome::Limited);
    assert_eq!(depth.limits, BTreeSet::from([PathLimit::Depth]));
    assert!(depth.stats.known_unexamined > 0);
    let nodes = graph
        .find_path(
            &start,
            &end,
            &PathOptions {
                max_nodes: 1,
                ..options.clone()
            },
            || false,
        )
        .unwrap();
    assert_eq!(nodes.outcome, PathOutcome::Limited);
    assert_eq!(nodes.limits, BTreeSet::from([PathLimit::Nodes]));
    assert_eq!(nodes.stats.discovered, 1);
    let isolated_at_zero = graph
        .find_path(
            &isolated,
            &end,
            &PathOptions {
                max_depth: 0,
                ..options.clone()
            },
            || false,
        )
        .unwrap();
    assert_eq!(isolated_at_zero.outcome, PathOutcome::NoPath);
    assert_eq!(isolated_at_zero.stats.examined, 0);
    assert!(graph
        .find_path(
            &start,
            &end,
            &PathOptions {
                max_edges: PathOptions::MAX_EDGES + 1,
                ..options
            },
            || false
        )
        .is_err());
}

#[test]
fn an_explicitly_selected_circular_route_disappears_after_withdrawal() {
    let map: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    let w = Workspace::load(
        include_str!("../docs/examples/solution/research.solution.json").into(),
        &map,
    )
    .unwrap();
    let exact = |key| {
        w.relationships
            .endpoints(EntityKind::Document, key)
            .next()
            .unwrap()
            .clone()
    };
    let a = exact("lab-01/latency/papers/claims/C-0013.md");
    let b = exact("lab-01/replication/model/study/claims/C-0013.md");
    let event = |id: &str, sequence, claim: &Endpoint, change| ReviewEvent {
        id: id.into(),
        sequence,
        occurred_at: 17,
        author: "author".into(),
        reviewer: "editor".into(),
        claim: claim.clone(),
        change,
    };
    let basis = |input: &Endpoint| ReviewChange::Record {
        role: EvidenceRole::Supports,
        basis: vec![input.clone()],
        reason: "dependency".into(),
    };
    let j = ReviewJournal {
        lab_id: w.manifest.lab_id.clone(),
        solution_id: w.manifest.solution_id.clone(),
        events: vec![
            event("forward", 1, &b, basis(&a)),
            event("back", 2, &a, basis(&b)),
            event(
                "withdraw",
                3,
                &b,
                ReviewChange::Withdraw {
                    supersedes: "forward".into(),
                    reason: "source withdrawn".into(),
                },
            ),
        ],
    };
    let ordinary = evidence_only(PathDirection::Outgoing);
    let allowed_cycle = PathOptions {
        kinds: BTreeSet::from([RelationKind::CircularEvidence(EvidenceRole::Supports)]),
        ..ordinary.clone()
    };
    let first = j.graph(&w, 1).unwrap();
    assert_eq!(
        first
            .index
            .find_path(&a, &b, &ordinary, || false)
            .unwrap()
            .outcome,
        PathOutcome::Found
    );
    let cycle = j.graph(&w, 2).unwrap();
    assert_eq!(
        cycle
            .index
            .find_path(&a, &b, &ordinary, || false)
            .unwrap()
            .outcome,
        PathOutcome::NoPath
    );
    let found = cycle
        .index
        .find_path(&a, &b, &allowed_cycle, || false)
        .unwrap();
    assert_eq!(found.outcome, PathOutcome::Found);
    assert!(
        matches!(&found.steps[0].edge.origin, Origin::Journal { entry } if entry.id == "forward")
    );
    let remaining = j.graph(&w, 3).unwrap();
    assert_eq!(
        remaining
            .index
            .find_path(&a, &b, &ordinary, || false)
            .unwrap()
            .outcome,
        PathOutcome::NoPath
    );
    assert_eq!(
        remaining
            .index
            .find_path(&b, &a, &ordinary, || false)
            .unwrap()
            .outcome,
        PathOutcome::Found
    );
}
