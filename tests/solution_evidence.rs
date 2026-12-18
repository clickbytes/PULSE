use pulse::solution::{
    cli,
    relations::{Direction, Endpoint, EntityKind, EvidenceRole, Origin, RelationKind},
    timeline::{ReviewChange, ReviewEvent, ReviewJournal},
    Mapping, Workspace,
};
use std::fs;

const MANIFEST: &str = "docs/examples/solution/research.solution.json";
const MAP: &str = "docs/examples/solution/local.json";

fn fixture() -> (Workspace, ReviewJournal, Endpoint, Endpoint) {
    let local: Mapping = serde_json::from_slice(&fs::read(MAP).unwrap()).unwrap();
    let w = Workspace::load(fs::read_to_string(MANIFEST).unwrap(), &local).unwrap();
    let find = |suffix: &str| {
        w.relationships
            .nodes()
            .find(|e| e.key.ends_with(suffix))
            .unwrap()
            .clone()
    };
    let claim = find("/claims/C-0013.md");
    let question = find("/questions/Q-0001.md");
    let measurement = find("/series/a/latency.samples.json");
    let event = |id: &str, sequence: u64, change| ReviewEvent {
        id: id.into(),
        sequence,
        occurred_at: 100 - sequence as i64,
        author: "analyst".into(),
        reviewer: "editor".into(),
        claim: claim.clone(),
        change,
    };
    let journal = ReviewJournal {
        lab_id: w.manifest.lab_id.clone(),
        solution_id: w.manifest.solution_id.clone(),
        events: vec![
            event(
                "initial",
                1,
                ReviewChange::Record {
                    role: EvidenceRole::Supports,
                    basis: vec![question.clone(), measurement.clone(), measurement.clone()],
                    reason: "Observed median".into(),
                },
            ),
            event(
                "corrected",
                3,
                ReviewChange::Correct {
                    supersedes: "initial".into(),
                    role: EvidenceRole::Challenges,
                    basis: vec![measurement],
                    reason: "Sample missing".into(),
                },
            ),
            event(
                "withdrawn",
                4,
                ReviewChange::Withdraw {
                    supersedes: "corrected".into(),
                    reason: "Clarify population".into(),
                },
            ),
        ],
    };
    (w, journal, claim, question)
}
#[test]
fn graph_tracks_recorded_cut_without_changing_the_underlying_mentions() {
    let (w, j, claim, question) = fixture();
    let base = w
        .relationships
        .neighbors(&claim, None, 0, 100)
        .unwrap()
        .total;
    let old = j.graph(&w, 2).unwrap();
    assert_eq!(old.recorded_through, 1);
    let at = old.index.neighbors(&claim, None, 0, 100).unwrap();
    assert_eq!(at.total, base + 2);
    let supports = at
        .categories
        .iter()
        .find(|c| c.category.kind == RelationKind::Evidence(EvidenceRole::Supports))
        .unwrap();
    assert_eq!(supports.category.direction, Direction::Incoming);
    assert_eq!(supports.total, 2);
    let entries: Vec<_> = supports
        .rows
        .iter()
        .map(|r| match &r.origin {
            Origin::Journal { entry } => entry,
            _ => panic!(),
        })
        .collect();
    assert!(std::sync::Arc::ptr_eq(entries[0], entries[1]));
    assert_eq!(entries[0].basis.len(), 3);
    let parallel = old.index.neighbors(&question, None, 0, 100).unwrap();
    assert_eq!(
        parallel
            .categories
            .iter()
            .flat_map(|c| &c.rows)
            .filter(|r| r.target == claim)
            .count(),
        2
    );
    let corrected = j.graph(&w, 3).unwrap();
    let now = corrected.index.neighbors(&claim, None, 0, 100).unwrap();
    assert_eq!(now.total, base + 1);
    assert!(now
        .categories
        .iter()
        .any(|c| c.category.kind == RelationKind::Evidence(EvidenceRole::Challenges)));
    let withdrawn = j.graph(&w, u64::MAX).unwrap();
    assert_eq!(withdrawn.active, 0);
    assert_eq!(
        withdrawn
            .index
            .neighbors(&claim, None, 0, 100)
            .unwrap()
            .total,
        base
    );
    assert_eq!(
        w.relationships
            .neighbors(&claim, None, 0, 100)
            .unwrap()
            .total,
        base
    );
}
#[test]
fn joint_basis_is_never_truncated_to_available_inputs() {
    let (w, mut j, claim, _) = fixture();
    let ReviewChange::Record { basis, .. } = &mut j.events[0].change else {
        unreachable!()
    };
    basis[0].revision = "older".into();
    let g = j.graph(&w, 1).unwrap();
    assert_eq!(g.active, 1);
    assert_eq!(g.unavailable.len(), 1);
    assert_eq!(g.unavailable[0].missing[0].revision, "older");
    assert_eq!(g.unavailable[0].missing[0].kind, EntityKind::Document);
    assert_eq!(
        g.index.neighbors(&claim, None, 0, 10).unwrap().total,
        w.relationships
            .neighbors(&claim, None, 0, 10)
            .unwrap()
            .total
    );
    assert!(j.graph(&w, 3).unwrap().unavailable.is_empty());
    j.solution_id = "other".into();
    assert!(j.graph(&w, 1).is_err());
}
#[test]
fn neighbors_requires_an_explicit_editorial_cut_and_reveals_input_digest() {
    let (_, j, claim, _) = fixture();
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("journal.json");
    let bytes = serde_json::to_vec(&j).unwrap();
    fs::write(&path, &bytes).unwrap();
    let mut args = [
        "neighbors",
        MANIFEST,
        "--map",
        MAP,
        "--select",
        &claim.key,
        "--journal",
        path.to_str().unwrap(),
    ]
    .map(str::to_owned)
    .to_vec();
    assert!(cli(&args).is_err());
    args.extend(["--at".into(), "3".into()]);
    let response = cli(&args).unwrap();
    assert_eq!(
        response["review"]["journal_sha256"],
        pulse::solution::digest(&bytes)
    );
    assert_eq!(response["review"]["graph"]["recorded_through"], 3);
    assert!(response["neighbors"]["categories"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["rows"][0]["origin"]["entry"]["id"] == "corrected"));
}

#[test]
fn self_and_transitive_circular_assessments_remain_inspectable_at_each_cut() {
    let (w, mut j, claim, question) = fixture();
    let another_repo = w
        .relationships
        .nodes()
        .find(|e| e.key.ends_with("/model/study/claims/C-0013.md"))
        .unwrap()
        .clone();
    let measurement = w
        .relationships
        .nodes()
        .find(|e| e.kind == EntityKind::Measurement)
        .unwrap()
        .clone();
    let event = |id: &str, sequence, target: &Endpoint, change| ReviewEvent {
        id: id.into(),
        sequence,
        occurred_at: 0,
        author: "author".into(),
        reviewer: "editor".into(),
        claim: target.clone(),
        change,
    };
    let record = |basis| ReviewChange::Record {
        role: EvidenceRole::Supports,
        basis,
        reason: "recorded input".into(),
    };
    let withdraw = |id: &str| ReviewChange::Withdraw {
        supersedes: id.into(),
        reason: "withdrawn".into(),
    };
    j.events = vec![
        event(
            "self",
            1,
            &claim,
            record(vec![claim.clone(), claim.clone()]),
        ),
        event("withdraw-self", 2, &claim, withdraw("self")),
        event(
            "joint",
            3,
            &claim,
            record(vec![another_repo.clone(), measurement.clone()]),
        ),
        event("middle", 4, &another_repo, record(vec![question.clone()])),
        event("close-cycle", 5, &question, record(vec![claim.clone()])),
        event("open-cycle", 6, &question, withdraw("close-cycle")),
    ];
    let one = j.graph(&w, 1).unwrap();
    assert_eq!(one.cycles[0].endpoints, std::slice::from_ref(&claim));
    assert_eq!(one.cycles[0].reviews, ["self"]);
    assert!(j.graph(&w, 2).unwrap().cycles.is_empty());

    let cross = j.graph(&w, 5).unwrap();
    assert_eq!(cross.cycles.len(), 1);
    assert_eq!(
        cross.cycles[0].endpoints,
        [claim.clone(), question, another_repo.clone()]
    );
    assert_eq!(cross.cycles[0].reviews, ["joint", "middle", "close-cycle"]);
    let page = cross
        .index
        .neighbors(
            &claim,
            Some(pulse::solution::relations::Category {
                direction: Direction::Incoming,
                kind: RelationKind::CircularEvidence(EvidenceRole::Supports),
            }),
            0,
            10,
        )
        .unwrap();
    assert_eq!(page.matching, 2);
    let rows = page.categories.iter().flat_map(|category| &category.rows);
    for row in rows {
        let Origin::Journal { entry } = &row.origin else {
            panic!("expected review edge")
        };
        assert_eq!(entry.circular_basis, std::slice::from_ref(&another_repo));
    }

    let opened = j.graph(&w, 6).unwrap();
    assert!(opened.cycles.is_empty());
    let page = opened.index.neighbors(&claim, None, 0, 10).unwrap();
    assert_eq!(
        page.categories
            .iter()
            .find(|row| row.category.kind == RelationKind::Evidence(EvidenceRole::Supports))
            .unwrap()
            .total,
        2
    );
    let older_claim = Endpoint {
        revision: "earlier".into(),
        ..claim.clone()
    };
    j.events.push(event(
        "prior-revision",
        7,
        &claim,
        record(vec![older_claim.clone()]),
    ));
    let distinct = j.graph(&w, 7).unwrap();
    assert!(distinct.cycles.is_empty());
    assert_eq!(distinct.unavailable[0].missing, [older_claim]);
}

#[test]
fn long_recorded_dependency_cycle_has_one_diagnostic_and_finite_impact() {
    let (w, mut j, _, _) = fixture();
    const SIZE: usize = 4096;
    let vertex = |i| Endpoint {
        kind: EntityKind::Document,
        key: format!("lab-01/study/source/claim-{i:04}.md"),
        revision: "pinned".into(),
    };
    j.events = (0..SIZE)
        .map(|i| ReviewEvent {
            id: format!("edge-{i}"),
            sequence: (i + 1) as u64,
            occurred_at: 0,
            author: "author".into(),
            reviewer: "editor".into(),
            claim: vertex((i + 1) % SIZE),
            change: ReviewChange::Record {
                basis: vec![vertex(i)],
                role: EvidenceRole::Supports,
                reason: "dependency chain".into(),
            },
        })
        .collect();
    let cyclic = j.graph(&w, SIZE as u64).unwrap();
    assert_eq!(cyclic.cycles.len(), 1);
    assert_eq!(cyclic.cycles[0].endpoints.len(), SIZE);
    assert_eq!(cyclic.cycles[0].reviews.len(), SIZE);
    assert_eq!(cyclic.unavailable.len(), SIZE);
    assert!(j.graph(&w, SIZE as u64 - 1).unwrap().cycles.is_empty());
    let change = j
        .impact_at_changes("lab-01", "sol-01", SIZE as u64 - 1, SIZE as u64)
        .unwrap();
    let change = &change.changes[0];
    assert_eq!(change.before.len(), SIZE - 1);
    assert_eq!(*change.through, change.before);
    assert!(!change.through.contains(&vertex(0)));
}
