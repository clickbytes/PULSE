use pulse::{
    solution::{relations::EvidenceRole, Mapping, Workspace},
    verification::{
        editorial::{EditorialAction, EditorialScope},
        handoff::{study, HandoffAction, HandoffOutcome, RecipientDecision},
        inbox::{
            CheckPhase, EditorialSelection, HandoffPhase, Inbox, InboxHandoffPhase, InboxItem,
            InboxKey, InboxReason, InboxRecord, InboxRow, InboxSnapshot, InboxStatus,
            SourceAvailability,
        },
        Action, Decision, FrozenSample, Outcome, VerificationStore,
    },
};
use std::path::Path;

fn workspace() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut mapping: Mapping =
        serde_json::from_str(include_str!("../docs/examples/experiments/local.json")).unwrap();
    for location in mapping.values_mut() {
        location.path = root.join(&location.path);
    }
    Workspace::load(
        include_str!("../docs/examples/experiments/research.solution.json").into(),
        &mapping,
    )
    .unwrap()
}

fn queue(store: &mut VerificationStore, w: &Workspace) -> (String, String) {
    let Outcome::Queued { task, attempt } = store
        .execute(
            "queue",
            &Action::Queue {
                target: Box::new(
                    FrozenSample::from_experiment(w, "seed-grid", "fine", "S013").unwrap(),
                ),
                requested_by: "analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected queued attempt")
    };
    (task, attempt)
}

fn view(store: &VerificationStore, w: &Workspace) -> (InboxSnapshot, Inbox) {
    let snapshot = store.inbox_snapshot(w).unwrap();
    let inbox = Inbox::project(w, &snapshot).unwrap();
    (snapshot, inbox)
}

fn check(inbox: &Inbox, key: &InboxKey, status: InboxStatus, phase: CheckPhase) {
    let row = inbox.row(key).unwrap();
    assert_eq!(row.status, status);
    assert!(matches!(row.item, InboxItem::Check { phase: actual, .. } if actual == phase));
}

fn handoff<'a>(inbox: &'a Inbox, key: &InboxKey, study: &str) -> &'a InboxRow {
    inbox
        .groups
        .iter()
        .find(|group| group.study.as_deref() == Some(study))
        .unwrap()
        .rows
        .iter()
        .find(|row| row.key == *key)
        .unwrap()
}

#[test]
fn current_phases_are_deduplicated_and_challenge_keeps_historical_accepted_attempt() {
    let temp = tempfile::tempdir().unwrap();
    let w = workspace();
    let mut store = VerificationStore::open(&temp.path().join("checks.sqlite")).unwrap();
    let (task, attempt) = queue(&mut store, &w);
    let key = InboxKey::Check(task.clone());
    let (queued, first) = view(&store, &w);
    check(&first, &key, InboxStatus::Work, CheckPhase::Run);
    assert_eq!(first.counts.work, 1);
    assert!(matches!(
        first.record(&queued, &key),
        Some(InboxRecord::Check(_, _))
    ));
    store
        .execute(
            "run",
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    let (ran, inbox) = view(&store, &w);
    assert!(first.record(&ran, &key).is_none());
    check(&inbox, &key, InboxStatus::Work, CheckPhase::Propose);
    assert_eq!(
        inbox.counts.recorded, 0,
        "exceedance is not an editorial role"
    );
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
        panic!("expected a proposed finding")
    };
    let (_, inbox) = view(&store, &w);
    check(&inbox, &key, InboxStatus::Decision, CheckPhase::Review);
    assert_eq!(inbox.counts.decisions, 1);
    store
        .execute(
            "accept",
            &Action::Assess {
                task: task.clone(),
                attempt: attempt.clone(),
                finding: finding.id,
                decision: Decision::Accept,
                reviewer: "reviewer".into(),
                reason: "checked data".into(),
                record: Default::default(),
            },
        )
        .unwrap();
    let (_, inbox) = view(&store, &w);
    check(
        &inbox,
        &key,
        InboxStatus::Recorded,
        CheckPhase::Assessed(Decision::Accept),
    );
    assert_eq!(inbox.counts.decisions, 0);

    let scope = EditorialScope::from_workspace(&w);
    let candidate = store.editorial_candidate(&scope, &task, &attempt).unwrap();
    let link = store
        .execute_editorial(
            "challenge",
            &scope,
            Some(&w),
            &EditorialAction::Link {
                finding: candidate,
                role: EvidenceRole::Challenges,
                editor: "editor".into(),
                reason: "fine point exceeds the stated limit".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    let editorial_key = InboxKey::Editorial(link.id.clone());

    store
        .execute_handoff(
            "enable",
            &w,
            &HandoffAction::SetEnabled {
                enabled: true,
                actor: "operator".into(),
            },
        )
        .unwrap();
    let recipient = study(&w, "synapse").unwrap();
    let HandoffOutcome::Proposed { handoff: transfer } = store
        .execute_handoff(
            "transfer",
            &w,
            &HandoffAction::ProposeExperiment {
                task: task.clone(),
                attempt: attempt.clone(),
                recipient: recipient.clone(),
                purpose: "Review original observation".into(),
                author: "sender".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected handoff")
    };
    let transfer_key = InboxKey::Handoff(transfer.clone());
    let (_, inbox) = view(&store, &w);
    let row = handoff(&inbox, &transfer_key, "seed");
    assert_eq!(row.status, InboxStatus::Decision);
    assert!(matches!(
        row.item,
        InboxItem::Handoff {
            phase: InboxHandoffPhase::Pending(HandoffPhase::Approve),
            ..
        }
    ));
    let mut unmounted = workspace();
    unmounted.view.experiments.remove("seed-grid");
    let (_, blocked) = view(&store, &unmounted);
    let row = handoff(&blocked, &transfer_key, "seed");
    assert_eq!(row.status, InboxStatus::Blocked);
    assert_eq!(row.source, SourceAvailability::Missing);
    assert!(matches!(row.reason, Some(InboxReason::HandoffBlocked(_))));
    assert_eq!(blocked.counts.decisions, 0);

    let HandoffOutcome::Approved { approval } = store
        .execute_handoff(
            "approve",
            &w,
            &HandoffAction::Approve {
                handoff: transfer.clone(),
                reviewer: "reviewer".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected approval")
    };
    let (_, inbox) = view(&store, &w);
    assert!(matches!(
        handoff(&inbox, &transfer_key, "seed").item,
        InboxItem::Handoff {
            phase: InboxHandoffPhase::Pending(HandoffPhase::Deliver),
            ..
        }
    ));

    store
        .execute_handoff(
            "deliver",
            &w,
            &HandoffAction::Deliver {
                handoff: transfer.clone(),
                approval: approval.id,
                actor: "sender".into(),
            },
        )
        .unwrap();
    store
        .execute(
            "retry",
            &Action::Retry {
                task: task.clone(),
                attempt: attempt.clone(),
                requested_by: "analyst".into(),
            },
        )
        .unwrap();
    let (snapshot, inbox) = view(&store, &w);
    check(&inbox, &key, InboxStatus::Work, CheckPhase::Run);
    let row = handoff(&inbox, &transfer_key, "synapse");
    assert_eq!(row.status, InboxStatus::Decision);
    assert!(matches!(&row.item, InboxItem::Handoff {
        reference, phase: InboxHandoffPhase::Pending(HandoffPhase::Respond),
    } if reference.attempt == attempt));
    let challenge = inbox.row(&editorial_key).unwrap();
    assert!(matches!(&challenge.item, InboxItem::Editorial {
        reference, role: EvidenceRole::Challenges,
    } if reference.finding.attempt == attempt));
    assert_eq!(inbox.counts.decisions, 1);
    assert_eq!(inbox.counts.recorded, 1);
    assert!(matches!(
        inbox.record(&snapshot, &editorial_key),
        Some(InboxRecord::Editorial(_))
    ));
    let target = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
    assert_eq!(
        inbox
            .editorial_for(&snapshot, &w, EditorialSelection::Sample(&target))
            .unwrap(),
        std::slice::from_ref(&editorial_key)
    );
    assert!(matches!(
        inbox.record(&snapshot, &transfer_key),
        Some(InboxRecord::Handoff(_))
    ));

    store
        .execute_handoff(
            "respond",
            &w,
            &HandoffAction::Respond {
                handoff: transfer,
                recipient,
                decision: RecipientDecision::RequestVerification,
                actor: "recipient".into(),
                reason: "seek independent data".into(),
            },
        )
        .unwrap();
    let (answered, latest) = view(&store, &w);
    assert!(inbox.record(&answered, &transfer_key).is_none());
    assert_eq!(latest.counts.decisions, 0);
    assert_eq!(latest.counts.work, 1);
    assert!(matches!(
        handoff(&latest, &transfer_key, "synapse").item,
        InboxItem::Handoff {
            phase: InboxHandoffPhase::Responded,
            ..
        }
    ));
    let current = store
        .execute_editorial(
            "correct",
            &scope,
            Some(&w),
            &EditorialAction::Correct {
                head: link.id,
                role: EvidenceRole::Inconclusive,
                editor: "editor".into(),
                reason: "review the scope again".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    let (corrected, latest) = view(&store, &w);
    assert!(inbox.record(&corrected, &editorial_key).is_none());
    assert!(inbox
        .editorial_for(&corrected, &w, EditorialSelection::Experiment("seed-grid"))
        .is_err());
    assert_eq!(
        latest
            .editorial_for(&corrected, &w, EditorialSelection::Experiment("seed-grid"))
            .unwrap(),
        std::slice::from_ref(&editorial_key)
    );
    assert!(matches!(
        latest.row(&editorial_key).unwrap().item,
        InboxItem::Editorial {
            role: EvidenceRole::Inconclusive,
            ..
        }
    ));
    store
        .execute_editorial(
            "withdraw",
            &scope,
            None,
            &EditorialAction::Withdraw {
                head: current.id,
                editor: "editor".into(),
                reason: "withdrawing interpretation".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    let (withdrawn, latest) = view(&store, &w);
    assert!(latest.row(&editorial_key).is_none());
    assert!(latest
        .editorial_for(&withdrawn, &w, EditorialSelection::Experiment("seed-grid"))
        .unwrap()
        .is_empty());
}

#[test]
fn frozen_work_survives_mount_loss_and_reused_ids_stay_in_their_store() {
    let temp = tempfile::tempdir().unwrap();
    let mut w = workspace();
    let mut a = VerificationStore::open(&temp.path().join("a.sqlite")).unwrap();
    let mut b = VerificationStore::open(&temp.path().join("b.sqlite")).unwrap();
    let (task, _) = queue(&mut a, &w);
    assert_eq!(queue(&mut b, &w).0, task);
    let key = InboxKey::Check(task);
    let (_, before) = view(&a, &w);
    let (other, _) = view(&b, &w);
    assert!(before.record(&other, &key).is_none());
    assert_eq!(before.row(&key).unwrap().source, SourceAvailability::Exact);
    w.view.experiments.remove("seed-grid");
    let (_, missing) = view(&a, &w);
    assert_eq!(
        missing.row(&key).unwrap().source,
        SourceAvailability::Missing
    );
    assert!(missing.row(&key).unwrap().reason.is_none());
    check(&missing, &key, InboxStatus::Work, CheckPhase::Run);
    w.manifest.nodes.retain(|node| node.id != "seed");
    let (_, missing) = view(&a, &w);
    assert_eq!(missing.groups[0].study, None);
    assert_eq!(missing.groups[0].rows[0].key, key);
}

#[test]
fn legacy_read_shows_unavailable_observation_without_creating_new_schema() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("legacy.sqlite");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut mapping: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    for location in mapping.values_mut() {
        location.path = root.join(&location.path);
    }
    let w = Workspace::load(
        include_str!("../docs/examples/solution/research.solution.json").into(),
        &mapping,
    )
    .unwrap();
    let mut store = VerificationStore::open(&path).unwrap();
    let Outcome::Queued { task, attempt } = store
        .execute(
            "queue",
            &Action::Queue {
                target: Box::new(
                    FrozenSample::from_workspace(
                        &w,
                        "lab-01/latency/papers/claims/C-0013.md",
                        "A-03",
                    )
                    .unwrap(),
                ),
                requested_by: "analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected queued attempt")
    };
    store
        .execute(
            "run",
            &Action::Run {
                task: task.clone(),
                attempt,
            },
        )
        .unwrap();
    drop(store);
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch(
        "DROP TABLE editorial_events; DROP TABLE editorial_store;
         DROP TABLE handoffs; DROP TABLE handoff_policy; DROP TABLE handoff_commands;
         PRAGMA user_version = 1;",
    )
    .unwrap();
    let reader = VerificationStore::open_read_only(&path).unwrap();
    let (snapshot, inbox) = view(&reader, &w);
    let key = InboxKey::Check(task);
    check(&inbox, &key, InboxStatus::Blocked, CheckPhase::Unavailable);
    assert_eq!(
        inbox.row(&key).unwrap().reason,
        Some(InboxReason::ObservationUnavailable)
    );
    assert_eq!(inbox.row(&key).unwrap().source, SourceAvailability::Exact);
    assert_eq!(inbox.counts.blocked, 1);
    assert_eq!(inbox.counts.decisions, 0);
    assert!(!inbox.editorial_available);
    assert!(inbox
        .editorial_for(
            &snapshot,
            &w,
            EditorialSelection::Document("lab-01/latency/papers/claims/C-0013.md"),
        )
        .is_err());
    assert!(!inbox.exchange_available);
    assert!(inbox.store_id.is_none());
    assert!(matches!(
        inbox.record(&snapshot, &key),
        Some(InboxRecord::Check(_, _))
    ));
    let schema: u32 = raw
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(schema, 1);
}
