use pulse::{
    solution::{relations::EvidenceRole, Mapping, Workspace},
    verification::{
        editorial::{EditorialAction, EditorialScope},
        handoff::{study, HandoffAction, HandoffOutcome, RecipientDecision},
        Action, Decision, FrozenSample, Outcome, VerificationStore,
    },
};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::{path::Path, process::Command};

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

fn queue(w: &Workspace) -> Action {
    Action::Queue {
        target: Box::new(
            FrozenSample::from_experiment(w, "synapse-budget", "all", "S013").unwrap(),
        ),
        requested_by: "analyst".into(),
    }
}

fn corrupt_value(db: &Connection, task: &str) {
    let state: String = db
        .query_row(
            "SELECT state FROM verification_tasks WHERE id = ?1",
            [task],
            |row| row.get(0),
        )
        .unwrap();
    let mut state: Value = serde_json::from_str(&state).unwrap();
    let value = &mut state["attempts"][0]["observation"]["value"];
    assert_eq!(*value, json!(-1.0));
    *value = json!(-999.0);
    db.execute(
        "UPDATE verification_tasks SET state = ?1 WHERE id = ?2",
        [state.to_string().as_str(), task],
    )
    .unwrap();
}

#[test]
fn same_band_corruption_blocks_check_editorial_and_recipient_use_but_allows_retraction() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("verification.sqlite");
    let w = workspace();
    let scope = EditorialScope::from_workspace(&w);
    let mut store = VerificationStore::open(&file).unwrap();
    let Outcome::Queued { task, attempt } = store.execute("q", &queue(&w)).unwrap() else {
        panic!("expected queued attempt");
    };
    let run = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    let propose = Action::Propose {
        task: task.clone(),
        attempt: attempt.clone(),
        author: "analyst".into(),
    };
    let Outcome::Finished { observation } = store.execute("r", &run).unwrap() else {
        panic!("expected observation");
    };
    assert_eq!(observation.value, Some(-1.0));
    let Outcome::Proposed { finding } = store.execute("p", &propose).unwrap() else {
        panic!("expected finding");
    };
    let accept = Action::Assess {
        task: task.clone(),
        attempt: attempt.clone(),
        finding: finding.id,
        decision: Decision::Accept,
        reviewer: "reviewer".into(),
        reason: "checked original data".into(),
        record: Default::default(),
    };
    store.execute("a", &accept).unwrap();
    let proposal = HandoffAction::ProposeExperiment {
        task: task.clone(),
        attempt: attempt.clone(),
        recipient: study(&w, "seed").unwrap(),
        purpose: "Review original observation".into(),
        author: "operator".into(),
    };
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
    let HandoffOutcome::Proposed { handoff } =
        store.execute_handoff("send", &w, &proposal).unwrap()
    else {
        panic!("expected handoff");
    };
    let approve = HandoffAction::Approve {
        handoff: handoff.clone(),
        reviewer: "reviewer".into(),
    };
    let HandoffOutcome::Approved { approval } =
        store.execute_handoff("approve", &w, &approve).unwrap()
    else {
        panic!("expected approval");
    };
    let delivery = HandoffAction::Deliver {
        handoff: handoff.clone(),
        approval: approval.id,
        actor: "sender".into(),
    };
    store.execute_handoff("deliver", &w, &delivery).unwrap();
    let recipient = study(&w, "seed").unwrap();
    assert_eq!(
        store
            .handoff_for(&w, &recipient, &handoff)
            .unwrap()
            .payload
            .value,
        -1.0
    );
    let candidate = store.editorial_candidate(&scope, &task, &attempt).unwrap();
    let link = EditorialAction::Link {
        finding: candidate,
        role: EvidenceRole::Inconclusive,
        editor: "editor".into(),
        reason: "applies only to this point".into(),
        occurred_at: None,
    };
    let raw = Connection::open(&file).unwrap();
    corrupt_value(&raw, &task);

    let reader = VerificationStore::open_read_only(&file).unwrap();
    let corrupt = "stored verification observation differs";
    assert!(reader.task(&task).unwrap_err().0.contains(corrupt));
    assert!(reader.tasks().unwrap_err().0.contains(corrupt));
    assert!(reader
        .editorial_candidate(&scope, &task, &attempt)
        .unwrap_err()
        .0
        .contains(corrupt));
    for (id, action) in [
        ("r", &run),
        ("a", &accept),
        ("a2", &accept),
        ("p2", &propose),
    ] {
        assert!(store.execute(id, action).unwrap_err().0.contains(corrupt));
    }
    assert!(store
        .execute_editorial("link", &scope, Some(&w), &link)
        .unwrap_err()
        .0
        .contains(corrupt));
    let reply = HandoffAction::Respond {
        handoff: handoff.clone(),
        recipient: recipient.clone(),
        decision: RecipientDecision::Defer,
        actor: "recipient".into(),
        reason: "Review first".into(),
    };
    for (id, action) in [
        ("send", &proposal),
        ("other", &proposal),
        ("approve", &approve),
        ("deliver", &delivery),
        ("respond", &reply),
    ] {
        assert!(store
            .execute_handoff(id, &w, action)
            .unwrap_err()
            .0
            .contains(corrupt));
    }
    assert!(reader
        .handoff_for(&w, &recipient, &handoff)
        .unwrap_err()
        .0
        .contains(corrupt));
    assert_eq!(
        reader.handoff(&handoff).unwrap().unwrap().payload.value,
        -1.0
    );
    let path = file.to_str().unwrap();
    for args in [
        vec!["list", path],
        vec!["candidate", path, "--task", &task, "--attempt", &attempt],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_pulse"))
            .arg("verify")
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(corrupt));
    }
    let withdraw = HandoffAction::Withdraw {
        handoff: handoff.clone(),
        actor: "operator".into(),
        reason: "Observation record damaged".into(),
    };
    assert_eq!(
        store.execute_handoff("withdraw", &w, &withdraw).unwrap(),
        store.execute_handoff("withdraw", &w, &withdraw).unwrap()
    );
    let audit = store.exchange(&w).unwrap();
    assert_eq!(audit.records.len(), 1);
    assert!(audit.records[0].withdrawal.is_some());
}

#[test]
fn replay_compares_the_recorded_outcome_and_old_attempt_after_retry() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("verification.sqlite");
    let w = workspace();
    let mut store = VerificationStore::open(&file).unwrap();
    let Outcome::Queued { task, attempt } = store.execute("q", &queue(&w)).unwrap() else {
        panic!("expected queued attempt");
    };
    let run = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    let original = store.execute("r", &run).unwrap();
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
    assert_eq!(store.execute("r", &run).unwrap(), original);
    let raw = Connection::open(&file).unwrap();
    let mut outcome = serde_json::to_value(original).unwrap();
    outcome["observation"]["value"] = json!(-999.0);
    raw.execute(
        "UPDATE verification_commands SET outcome = ?1 WHERE id = 'r'",
        [outcome.to_string()],
    )
    .unwrap();
    assert!(store.task(&task).unwrap().is_some());
    assert!(store.execute("r", &run).unwrap_err().0.contains("differs"));
}
