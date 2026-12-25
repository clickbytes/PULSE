use pulse::{
    solution::{relations::EvidenceRole, Mapping, Workspace},
    verification::{
        editorial::{EditorialAction, EditorialScope},
        handoff::{study, HandoffAction as H, HandoffOutcome as O, RecipientDecision},
        inbox::{HandoffEligibility as E, HandoffPhase as P, InboxSource},
        Action, Decision, FrozenSample, Outcome, VerificationStore,
    },
};
use rusqlite::Connection;

fn workspace() -> Workspace {
    load_workspace(include_str!("../docs/examples/experiments/research.solution.json").into())
}

fn load_workspace(raw: String) -> Workspace {
    let map: Mapping =
        serde_json::from_str(include_str!("../docs/examples/experiments/local.json")).unwrap();
    Workspace::load(raw, &map).unwrap()
}

fn queue(store: &mut VerificationStore, workspace: &Workspace) -> (String, String) {
    let target = FrozenSample::from_experiment(workspace, "seed-grid", "fine", "S013").unwrap();
    let Outcome::Queued { task, attempt } = store
        .execute(
            "queue",
            &Action::Queue {
                target: Box::new(target),
                requested_by: "analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected queued task")
    };
    (task, attempt)
}

#[test]
fn inbox_snapshot_matches_transfer_and_response_gates() {
    let workspace = workspace();
    let scope = EditorialScope::from_workspace(&workspace);
    let temp = tempfile::tempdir().unwrap();
    let db = temp.path().join("store.sqlite");
    let mut store = VerificationStore::open(&db).unwrap();
    let (task, attempt) = queue(&mut store, &workspace);
    store
        .execute(
            "run",
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    let Outcome::Proposed { finding } = store
        .execute(
            "propose",
            &Action::Propose {
                task: task.clone(),
                attempt: attempt.clone(),
                author: "analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected proposal")
    };
    store
        .execute(
            "accept",
            &Action::Assess {
                task: task.clone(),
                attempt: attempt.clone(),
                finding: finding.id,
                decision: Decision::Accept,
                reviewer: "reviewer".into(),
                reason: "checked".into(),
                record: Default::default(),
            },
        )
        .unwrap();
    let finding = store.editorial_candidate(&scope, &task, &attempt).unwrap();
    let editorial = store
        .execute_editorial(
            "link",
            &scope,
            Some(&workspace),
            &EditorialAction::Link {
                finding,
                role: EvidenceRole::Challenges,
                editor: "editor".into(),
                reason: "applies here".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    let recipient = study(&workspace, "synapse").unwrap();
    let policy = |enabled| H::SetEnabled {
        enabled,
        actor: "owner".into(),
    };
    store
        .execute_handoff("enable", &workspace, &policy(true))
        .unwrap();
    let propose = |purpose: &str| H::ProposeExperiment {
        task: task.clone(),
        attempt: attempt.clone(),
        recipient: recipient.clone(),
        purpose: purpose.into(),
        author: "analyst".into(),
    };
    let O::Proposed { handoff } = store
        .execute_handoff("handoff", &workspace, &propose("review"))
        .unwrap()
    else {
        panic!("expected handoff proposal")
    };
    let O::Proposed {
        handoff: undelivered,
    } = store
        .execute_handoff("second", &workspace, &propose("compare"))
        .unwrap()
    else {
        panic!("expected second handoff proposal")
    };
    let reader = VerificationStore::open_read_only(&db).unwrap();
    let snapshot = || reader.inbox_snapshot(&workspace).unwrap();
    let initial = snapshot();
    assert_eq!(initial.handoff_actions[&handoff], E::Available(P::Approve));
    assert_eq!(
        initial.store_id.as_deref(),
        Some(editorial.store_id.as_str())
    );
    assert_eq!(initial.editorial.unwrap().events, [editorial]);
    let other = load_workspace(
        include_str!("../docs/examples/experiments/research.solution.json")
            .replace("rule-comparison", "other-solution"),
    );
    let empty = reader.inbox_snapshot(&other).unwrap();
    assert_eq!(empty.scope.solution, "other-solution");
    assert_eq!(empty.store_id, initial.store_id);
    assert!(empty.tasks.is_empty());
    assert!(empty.exchange.records.is_empty());
    assert!(empty.editorial.unwrap().events.is_empty());
    let O::Approved { approval } = store
        .execute_handoff(
            "approve",
            &workspace,
            &H::Approve {
                handoff: handoff.clone(),
                reviewer: "reviewer".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected approval")
    };
    assert_eq!(
        snapshot().handoff_actions[&handoff],
        E::Available(P::Deliver)
    );
    store
        .execute_handoff(
            "deliver",
            &workspace,
            &H::Deliver {
                handoff: handoff.clone(),
                approval: approval.id,
                actor: "sender".into(),
            },
        )
        .unwrap();
    store
        .execute_handoff("disable", &workspace, &policy(false))
        .unwrap();
    store
        .execute(
            "retry",
            &Action::Retry {
                task: task.clone(),
                attempt,
                requested_by: "analyst".into(),
            },
        )
        .unwrap();
    let after_retry = snapshot();
    assert_eq!(after_retry.tasks[0].attempts.len(), 2);
    assert_eq!(
        after_retry.handoff_actions[&handoff],
        E::Available(P::Respond)
    );
    let E::Blocked {
        phase: P::Approve,
        reason,
    } = &after_retry.handoff_actions[&undelivered]
    else {
        panic!("expected blocked approval")
    };
    let operation = store
        .execute_handoff(
            "approve-blocked",
            &workspace,
            &H::Approve {
                handoff: undelivered,
                reviewer: "reviewer".into(),
            },
        )
        .unwrap_err();
    assert_eq!(*reason, operation.to_string());
    store
        .execute_handoff(
            "respond",
            &workspace,
            &H::Respond {
                handoff: handoff.clone(),
                recipient,
                actor: "recipient".into(),
                reason: "reviewed".into(),
                decision: RecipientDecision::Defer,
            },
        )
        .unwrap();
    assert_eq!(snapshot().handoff_actions[&handoff], E::Recorded);

    Connection::open(&db)
        .unwrap()
        .execute(
            "UPDATE handoffs SET state = json_set(state, '$.payload.value', -999) WHERE id = ?1",
            [handoff],
        )
        .unwrap();
    assert_eq!(
        reader.inbox_snapshot(&workspace).unwrap_err().source,
        InboxSource::Exchange
    );
}

#[test]
fn legacy_inbox_reads_without_migration_and_reports_invalid_tasks() {
    let workspace = workspace();
    for version in [1, 2] {
        let temp = tempfile::tempdir().unwrap();
        let db = temp.path().join("store.sqlite");
        let mut store = VerificationStore::open(&db).unwrap();
        let (task, _) = queue(&mut store, &workspace);
        drop(store);
        let raw = Connection::open(&db).unwrap();
        raw.execute_batch("DROP TABLE editorial_events; DROP TABLE editorial_store;")
            .unwrap();
        if version == 1 {
            raw.execute_batch(
                "DROP TABLE handoff_policy; DROP TABLE handoffs; DROP TABLE handoff_commands;",
            )
            .unwrap();
        }
        raw.pragma_update(None, "user_version", version).unwrap();
        let before = std::fs::read(&db).unwrap();
        let reader = VerificationStore::open_read_only(&db).unwrap();
        let inbox = reader.inbox_snapshot(&workspace).unwrap();
        assert_eq!(inbox.tasks[0].id, task);
        assert_eq!(inbox.exchange_available, version == 2);
        assert!(inbox.store_id.is_none());
        assert!(inbox.editorial.is_none());
        assert_eq!(std::fs::read(&db).unwrap(), before);
        raw.execute(
            "UPDATE verification_tasks SET state = json_set(state, '$.attempts', json('[]'))",
            [],
        )
        .unwrap();
        assert_eq!(
            reader.inbox_snapshot(&workspace).unwrap_err().source,
            InboxSource::Tasks
        );
    }
}
