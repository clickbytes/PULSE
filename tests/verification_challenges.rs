use pulse::{
    solution::{relations::EvidenceRole, Mapping, Workspace},
    verification::{
        editorial::{
            challenges::{ChallengeStatus, EditorialCut},
            AcceptedFindingRef, EditorialAction, EditorialChange, EditorialEvent, EditorialScope,
        },
        Action, Decision, FrozenSample, Outcome, VerificationStore,
    },
};

const RAW: &str = include_str!("../docs/examples/experiments/research.solution.json");
const MAP: &str = include_str!("../docs/examples/experiments/local.json");

fn workspace(raw: &str) -> Workspace {
    let map: Mapping = serde_json::from_str(MAP).unwrap();
    Workspace::load(raw.into(), &map).unwrap()
}

fn accepted(store: &mut VerificationStore, w: &Workspace, id: &str) -> AcceptedFindingRef {
    let target = FrozenSample::from_experiment(w, "seed-grid", "fine", "S013").unwrap();
    let Outcome::Queued { task, attempt } = store
        .execute(
            &format!("{id}-queue"),
            &Action::Queue {
                target: Box::new(target),
                requested_by: "analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected queued attempt")
    };
    store
        .execute(
            &format!("{id}-run"),
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    let Outcome::Proposed { finding } = store
        .execute(
            &format!("{id}-propose"),
            &Action::Propose {
                task: task.clone(),
                attempt: attempt.clone(),
                author: "analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected proposed finding")
    };
    store
        .execute(
            &format!("{id}-accept"),
            &Action::Assess {
                task: task.clone(),
                attempt: attempt.clone(),
                finding: finding.id,
                decision: Decision::Accept,
                reviewer: "reviewer".into(),
                reason: "checked recorded sample".into(),
                record: Default::default(),
            },
        )
        .unwrap();
    let scope = EditorialScope::from_workspace(w);
    store.editorial_candidate(&scope, &task, &attempt).unwrap()
}

fn write(
    store: &mut VerificationStore,
    w: &Workspace,
    id: &str,
    action: &EditorialAction,
) -> EditorialEvent {
    store
        .execute_editorial(id, &EditorialScope::from_workspace(w), Some(w), action)
        .unwrap()
}

fn link(finding: AcceptedFindingRef, role: EvidenceRole) -> EditorialAction {
    EditorialAction::Link {
        finding,
        role,
        editor: "editor".into(),
        reason: "same displayed label".into(),
        occurred_at: Some(200),
    }
}

fn correct(head: &EditorialEvent, role: EvidenceRole) -> EditorialAction {
    EditorialAction::Correct {
        head: head.id.clone(),
        role,
        editor: "editor".into(),
        reason: "same displayed label".into(),
        occurred_at: Some(100),
    }
}

fn withdraw(head: &EditorialEvent) -> EditorialAction {
    EditorialAction::Withdraw {
        head: head.id.clone(),
        editor: "editor".into(),
        reason: "withdrawn".into(),
        occurred_at: Some(50),
    }
}

#[test]
fn recording_cut_distinguishes_active_updated_removed_transient_and_relinked_challenges() {
    let w = workspace(RAW);
    let scope = EditorialScope::from_workspace(&w);
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("store.sqlite")).unwrap();
    let empty = store.editorial_at(&scope, u64::MAX).unwrap();
    let zero = EditorialCut::from_projection(&empty).unwrap();
    assert_eq!(zero.through(), 0);
    assert!(empty.challenge_changes(&zero).unwrap().rows.is_empty());

    let stable = accepted(&mut store, &w, "stable");
    let updated = accepted(&mut store, &w, "updated");
    let turns = accepted(&mut store, &w, "turns");
    let removed = accepted(&mut store, &w, "removed");
    let transient = accepted(&mut store, &w, "transient");
    let stable = write(
        &mut store,
        &w,
        "stable-link",
        &link(stable, EvidenceRole::Challenges),
    );
    let update_root = write(
        &mut store,
        &w,
        "update-link",
        &link(updated, EvidenceRole::Challenges),
    );
    let support = write(
        &mut store,
        &w,
        "support-link",
        &link(turns.clone(), EvidenceRole::Supports),
    );
    let remove_root = write(
        &mut store,
        &w,
        "remove-link",
        &link(removed.clone(), EvidenceRole::Challenges),
    );

    let basis =
        EditorialCut::from_projection(&store.editorial_at(&scope, u64::MAX).unwrap()).unwrap();
    assert_eq!(basis.through(), 4);
    let serialized = serde_json::to_value(&basis).unwrap();
    assert_eq!(serialized.as_object().unwrap().len(), 5);
    let restored: EditorialCut = serde_json::from_value(serialized).unwrap();
    assert_eq!(basis, restored);

    let update = write(
        &mut store,
        &w,
        "correct-reason",
        &correct(&update_root, EvidenceRole::Challenges),
    );
    let challenge = write(
        &mut store,
        &w,
        "role-change",
        &correct(&support, EvidenceRole::Challenges),
    );
    let close = write(&mut store, &w, "close", &withdraw(&remove_root));
    let relink = write(
        &mut store,
        &w,
        "relink",
        &link(removed, EvidenceRole::Challenges),
    );
    let transient = write(
        &mut store,
        &w,
        "transient-link",
        &link(transient, EvidenceRole::Challenges),
    );
    let cleared = write(
        &mut store,
        &w,
        "transient-cleared",
        &correct(&transient, EvidenceRole::Inconclusive),
    );

    let snapshot = store.inbox_snapshot(&w).unwrap();
    let latest = snapshot.editorial.unwrap();
    let changes = latest.challenge_changes(&restored).unwrap();
    assert_eq!(changes.scope, &scope);
    assert_eq!(changes.store_id, basis.store_id());
    assert_eq!((changes.after, changes.through), (4, 10));
    assert_eq!(
        changes
            .rows
            .iter()
            .map(|row| row.status)
            .collect::<Vec<_>>(),
        [
            ChallengeStatus::Unchanged,
            ChallengeStatus::Updated,
            ChallengeStatus::New,
            ChallengeStatus::Removed,
            ChallengeStatus::New,
            ChallengeStatus::Transient,
        ]
    );
    let rows = &changes.rows;
    assert_eq!(rows[0].previous_head, Some(&stable));
    assert_eq!(rows[0].current_head, &stable);
    assert_eq!(rows[1].previous_head, Some(&update_root));
    assert_eq!(rows[1].current_head, &update);
    assert_eq!(rows[1].became_challenge, Some(&update_root));
    assert_eq!(rows[2].previous_head, Some(&support));
    assert_eq!(rows[2].current_head, &challenge);
    assert!(challenge.occurred_at < support.occurred_at);
    assert_eq!(rows[2].became_challenge, Some(&challenge));
    assert_eq!(rows[2].finding, &turns);
    assert_eq!(rows[3].previous_head, Some(&remove_root));
    assert_eq!(rows[3].current_head, &close);
    assert_eq!(rows[3].effective_role, None);
    assert_eq!(rows[3].became_challenge, Some(&remove_root));
    assert_ne!(rows[3].link, rows[4].link);
    assert_eq!(rows[3].finding, rows[4].finding);
    assert_eq!(rows[4].became_challenge, Some(&relink));
    assert_eq!(rows[5].previous_head, None);
    assert_eq!(rows[5].current_head, &cleared);
    assert_eq!(rows[5].effective_role, Some(EvidenceRole::Inconclusive));
    assert_eq!(rows[5].became_challenge, Some(&transient));
    assert_eq!(rows[2].claim, rows[4].claim);

    let since_zero = latest.challenge_changes(&zero).unwrap();
    assert_eq!(since_zero.rows[0].status, ChallengeStatus::New);
    assert_eq!(since_zero.rows[3].status, ChallengeStatus::Transient);
}

#[test]
fn tokens_require_scoped_prefix_even_when_event_labels_and_store_ids_match() {
    let w = workspace(RAW);
    let other = workspace(&RAW.replace("rule-comparison", "other-solution"));
    let a = EditorialScope::from_workspace(&w);
    let b = EditorialScope::from_workspace(&other);
    let temp = tempfile::tempdir().unwrap();
    let original = temp.path().join("original.sqlite");
    let copied = temp.path().join("fork.sqlite");
    let mut store = VerificationStore::open(&original).unwrap();
    let zero_a = EditorialCut::from_projection(&store.editorial_at(&a, 0).unwrap()).unwrap();
    let zero_b = EditorialCut::from_projection(&store.editorial_at(&b, 0).unwrap()).unwrap();
    assert_eq!(zero_a.store_id(), zero_b.store_id());
    assert_ne!(zero_a.prefix_digest(), zero_b.prefix_digest());
    let from_a = accepted(&mut store, &w, "a");
    let from_b = accepted(&mut store, &other, "b");
    drop(store);
    std::fs::copy(&original, &copied).unwrap();

    let mut store = VerificationStore::open(&original).unwrap();
    let mut divergent = VerificationStore::open(&copied).unwrap();
    let command = link(from_a.clone(), EvidenceRole::Challenges);
    let recorded = write(&mut store, &w, "same-command", &command);
    let fork = write(
        &mut divergent,
        &w,
        "same-command",
        &link(from_a, EvidenceRole::Supports),
    );
    let other = write(
        &mut store,
        &other,
        "other-link",
        &link(from_b, EvidenceRole::Challenges),
    );
    assert_eq!(recorded.id, fork.id);
    assert_eq!(recorded.sequence, fork.sequence);
    assert_eq!(recorded.reason, other.reason);
    let prior = store.editorial_at(&a, 1).unwrap();
    let cut = EditorialCut::from_projection(&prior).unwrap();
    assert!(store
        .editorial_at(&b, 1)
        .unwrap()
        .challenge_changes(&cut)
        .is_err());
    let fork = divergent.editorial_at(&a, 1).unwrap();
    assert!(fork
        .challenge_changes(&cut)
        .unwrap_err()
        .to_string()
        .contains("prefix differs"));
    assert!(divergent
        .editorial_at(&a, 0)
        .unwrap()
        .challenge_changes(&cut)
        .unwrap_err()
        .to_string()
        .contains("earlier than"));
    let separate = VerificationStore::open(&temp.path().join("separate.sqlite")).unwrap();
    assert!(separate
        .editorial_at(&a, 0)
        .unwrap()
        .challenge_changes(&zero_a)
        .unwrap_err()
        .to_string()
        .contains("another store"));
    assert_eq!(
        prior.challenge_changes(&cut).unwrap().rows[0].status,
        ChallengeStatus::Unchanged
    );
    let next = write(
        &mut store,
        &w,
        "next",
        &correct(&recorded, EvidenceRole::Challenges),
    );
    let mut current = store.editorial_at(&a, u64::MAX).unwrap();
    let delta = current.challenge_changes(&cut).unwrap();
    assert_eq!(delta.rows[0].previous_head, Some(&recorded));
    assert_eq!(delta.rows[0].current_head, &next);
    assert_eq!(delta.rows[0].status, ChallengeStatus::Updated);
    let EditorialChange::Correct { supersedes, .. } = &mut current.events[1].change else {
        panic!()
    };
    *supersedes = "invalid prior head".into();
    assert!(current
        .challenge_changes(&cut)
        .unwrap_err()
        .to_string()
        .contains("inconsistent head"));
}
