use pulse::solution::{relations::*, Mapping, Workspace};

fn endpoint(key: impl Into<String>) -> Endpoint {
    Endpoint {
        kind: EntityKind::Document,
        key: key.into(),
        revision: "pinned".into(),
    }
}

fn evidence(id: &str, source: Endpoint, target: Endpoint, role: EvidenceRole) -> Relationship {
    AssessedLink {
        id: id.into(),
        source,
        target,
        role,
        author: "researcher".into(),
        reason: "reviewed sample".into(),
        basis: vec![endpoint("input")],
        reviewer: Some("reviewer".into()),
        review: ReviewState::Accepted,
    }
    .into()
}

#[test]
fn large_neighborhood_keeps_each_category_discoverable_and_filter_counts_exact() {
    let anchor = endpoint("anchor");
    let isolated = Endpoint {
        kind: EntityKind::Study,
        ..endpoint("isolated")
    };
    let peers: Vec<_> = (0..50_000)
        .map(|i| endpoint(format!("peer-{i:05}")))
        .collect();
    let mut edges: Vec<_> = peers
        .iter()
        .enumerate()
        .map(|(i, peer)| {
            evidence(
                &format!("support-{i}"),
                anchor.clone(),
                peer.clone(),
                EvidenceRole::Supports,
            )
        })
        .collect();
    edges.extend([
        evidence(
            "challenge",
            anchor.clone(),
            peers[0].clone(),
            EvidenceRole::Challenges,
        ),
        evidence(
            "inverse",
            peers[1].clone(),
            anchor.clone(),
            EvidenceRole::Challenges,
        ),
        evidence(
            "inconclusive",
            anchor.clone(),
            peers[2].clone(),
            EvidenceRole::Inconclusive,
        ),
    ]);
    let index = RelationshipIndex::new(
        [anchor.clone(), isolated.clone(), endpoint("input")]
            .into_iter()
            .chain(peers),
        edges,
    )
    .unwrap();
    let all = index.neighbors(&anchor, None, 0, usize::MAX).unwrap();
    assert_eq!(all.total, 50_003);
    assert_eq!(all.visible, RelationshipIndex::MAX_ROWS_PER_CATEGORY + 3);
    let challenge = Category {
        direction: Direction::Outgoing,
        kind: RelationKind::Evidence(EvidenceRole::Challenges),
    };
    let page = index.neighbors(&anchor, Some(challenge), 0, 1).unwrap();
    assert_eq!(page.total, all.total);
    assert_eq!(page.matching, 1);
    assert_eq!(page.visible, 1);
    assert_eq!(
        page.categories
            .iter()
            .map(|group| (group.category, group.total))
            .collect::<Vec<_>>(),
        all.categories
            .iter()
            .map(|group| (group.category, group.total))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        page.categories
            .iter()
            .find(|row| row.category == challenge)
            .unwrap()
            .rows[0]
            .target
            .key,
        "peer-00000"
    );
    let inverse = Category {
        direction: Direction::Incoming,
        ..challenge
    };
    let row = index
        .neighbors(&anchor, Some(inverse), 0, 1)
        .unwrap()
        .categories
        .into_iter()
        .find(|row| row.category == inverse)
        .unwrap();
    assert_eq!(row.total, 1);
    assert_eq!(row.rows[0].source.key, "peer-00001");
    let support = Category {
        kind: RelationKind::Evidence(EvidenceRole::Supports),
        ..challenge
    };
    let tail = index.neighbors(&anchor, Some(support), 49_999, 5).unwrap();
    assert_eq!(tail.visible, 1);
    assert_eq!(
        tail.categories
            .iter()
            .find(|row| row.category == support)
            .unwrap()
            .rows[0]
            .target
            .key,
        "peer-49999"
    );
    assert!(index.nodes().any(|node| node == &isolated));
    let empty = index.neighbors(&isolated, Some(challenge), 0, 10).unwrap();
    assert_eq!((empty.total, empty.visible), (0, 0));
    assert!(empty.categories.is_empty());
}

#[test]
fn solution_projects_mentions_lineage_and_supplied_assessment_with_exact_endpoints() {
    let raw = include_str!("../docs/examples/solution/research.solution.json");
    let map: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    let mut manifest: serde_json::Value = serde_json::from_str(raw).unwrap();
    manifest["nodes"][0]["children"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!("isolated"));
    manifest["nodes"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "id": "isolated",
            "kind": "research",
            "name": "Isolated study",
            "bindings": [{"repo": "papers", "role": "main", "root": "absent"}]
        }));
    let workspace = Workspace::load(manifest.to_string(), &map).unwrap();
    let base = RelationshipIndex::from_workspace(&workspace, []).unwrap();
    let find = |suffix: &str| {
        base.nodes()
            .find(|node| node.key.ends_with(suffix))
            .unwrap()
            .clone()
    };
    let question = find("papers/questions/Q-0001.md");
    let claim = find("papers/claims/C-0013.md");
    let measurement = find("measurements/series/a/latency.samples.json");
    let isolated = find("/isolated");
    assert_eq!(
        base.endpoints(EntityKind::Study, "lab-01/sol-01/isolated")
            .next(),
        Some(&isolated)
    );
    assert_eq!(base.neighbors(&isolated, None, 0, 10).unwrap().total, 0);
    assert_eq!(
        claim.revision,
        workspace.receipt.versions["papers"].revision
    );
    assert_eq!(
        measurement.revision,
        workspace.receipt.versions["measurements"].revision
    );

    let shared = base.neighbors(&measurement, None, 0, 10).unwrap();
    assert_eq!(shared.total, 2);
    assert_eq!(
        shared.categories[0].category,
        Category {
            direction: Direction::Incoming,
            kind: RelationKind::MeasurementLineage,
        }
    );
    assert!(shared.categories[0]
        .rows
        .iter()
        .any(|edge| edge.source == claim));
    let before = base.neighbors(&question, None, 0, 10).unwrap();
    assert!(before
        .categories
        .iter()
        .all(|row| !matches!(row.category.kind, RelationKind::Evidence(_))));
    let assessed = AssessedLink {
        id: "review-1".into(),
        source: question.clone(),
        target: claim.clone(),
        role: EvidenceRole::Challenges,
        author: "analyst".into(),
        reason: "scope limit".into(),
        basis: vec![measurement],
        reviewer: Some("reviewer".into()),
        review: ReviewState::Proposed,
    };
    let index = RelationshipIndex::from_workspace(&workspace, [assessed.clone()]).unwrap();
    let after = index.neighbors(&question, None, 0, 10).unwrap();
    let parallel: Vec<_> = after
        .categories
        .iter()
        .flat_map(|group| &group.rows)
        .map(|edge| edge.as_ref())
        .filter(|edge| edge.target == claim)
        .collect();
    assert_eq!(parallel.len(), 2);
    assert!(parallel
        .iter()
        .any(|edge| matches!(edge.origin, Origin::Mention { .. })));
    assert!(parallel.contains(&&Relationship::from(assessed.clone())));
    for invalid in [
        AssessedLink {
            basis: vec![endpoint("missing")],
            ..assessed.clone()
        },
        AssessedLink {
            author: " ".into(),
            ..assessed.clone()
        },
        AssessedLink {
            reason: String::new(),
            ..assessed.clone()
        },
        AssessedLink {
            review: ReviewState::Accepted,
            reviewer: None,
            ..assessed.clone()
        },
    ] {
        assert!(RelationshipIndex::from_workspace(&workspace, [invalid]).is_err());
    }
    let stale = AssessedLink {
        target: Endpoint {
            revision: "other".into(),
            ..claim
        },
        ..assessed
    };
    assert!(RelationshipIndex::from_workspace(&workspace, [stale]).is_err());
}

#[test]
fn ambiguous_alias_candidates_are_distinct_from_confirmed_mentions() {
    let tmp = tempfile::tempdir().unwrap();
    let claims = tmp.path().join("claims");
    std::fs::create_dir(&claims).unwrap();
    std::fs::write(
        claims.join("C-0013.md"),
        include_bytes!("../docs/examples/solution/papers/claims/C-0013.md"),
    )
    .unwrap();
    let mut map: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    map.get_mut("model").unwrap().path = tmp.path().to_owned();
    let mut manifest: serde_json::Value = serde_json::from_str(include_str!(
        "../docs/examples/solution/research.solution.json"
    ))
    .unwrap();
    manifest["nodes"][1]["bindings"][1]["role"] = serde_json::json!("records");
    let workspace = Workspace::load(manifest.to_string(), &map).unwrap();
    let index = RelationshipIndex::from_workspace(&workspace, []).unwrap();
    let question = index
        .endpoints(
            EntityKind::Document,
            "lab-01/latency/papers/questions/Q-0001.md",
        )
        .next()
        .unwrap();
    let page = index.neighbors(question, None, 0, 10).unwrap();
    assert!(!page
        .categories
        .iter()
        .any(|row| row.category.kind == RelationKind::Mention
            && row.category.direction == Direction::Outgoing));
    let candidates = page
        .categories
        .iter()
        .find(|row| row.category.kind == RelationKind::AmbiguousMention)
        .unwrap();
    assert_eq!(candidates.total, 2);
    assert!(candidates.rows.iter().all(|edge| matches!(
        &edge.origin, Origin::Mention { alias, ambiguous: true } if alias == "C-0013"
    )));
}
