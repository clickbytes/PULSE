use super::*;
use crate::{
    solution::Mapping,
    verification::{Action, Decision, FrozenSample, Outcome, VerificationStore},
};
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

const CHILD: &str = "verification::editorial::store::recovery::editorial_crash_worker";
const CONFIG: &str = "PULSE_EDITORIAL_CRASH_CONFIG";
const BOUNDARY: &str = "PULSE_EDITORIAL_CRASH_BOUNDARY";
const PROBE: &str = "editorial-abort-probe";

pub(super) fn abort_at(boundary: &str, command: &str) {
    if command == PROBE
        && std::env::var_os(CONFIG).is_some()
        && std::env::var(BOUNDARY).as_deref() == Ok(boundary)
    {
        println!("editorial abort {boundary}");
        std::io::stdout().flush().unwrap();
        std::process::abort();
    }
}

#[derive(Serialize, Deserialize)]
struct Worker {
    database: PathBuf,
    receipt: PathBuf,
    scope: EditorialScope,
    action: EditorialAction,
}

#[test]
#[ignore = "launched by the editorial process termination test"]
fn editorial_crash_worker() {
    let path = std::env::var_os(CONFIG).expect("worker config");
    let worker: Worker = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let workspace = Workspace::reopen(&worker.receipt, &Mapping::new()).unwrap();
    VerificationStore::open(&worker.database)
        .unwrap()
        .execute_editorial(PROBE, &worker.scope, Some(&workspace), &worker.action)
        .unwrap();
    panic!("worker returned past the configured abort");
}

fn accepted(store: &mut VerificationStore, target: FrozenSample) -> (String, String) {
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
        panic!("expected queued attempt");
    };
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
        panic!("expected proposed finding");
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
                reason: "checked frozen sample".into(),
                record: Default::default(),
            },
        )
        .unwrap();
    (task, attempt)
}

fn example(name: &str) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let example = root.join("docs/examples").join(name);
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(example.join("local.json")).unwrap()).unwrap();
    for local in mapping.values_mut() {
        local.path = root.join(&local.path);
    }
    Workspace::load(
        std::fs::read_to_string(example.join("research.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

#[test]
fn subprocess_abort_recovers_editorial_history() {
    for name in ["solution", "experiments"] {
        let parent = tempfile::tempdir().unwrap();
        let receipt = parent.path().join("retained.json");
        example(name).save(&receipt, true).unwrap();
        let workspace = Workspace::reopen(&receipt, &Mapping::new()).unwrap();
        let sample = if name == "solution" {
            FrozenSample::from_workspace(
                &workspace,
                "lab-01/latency/papers/claims/C-0013.md",
                "A-02",
            )
        } else {
            FrozenSample::from_experiment(&workspace, "seed-grid", "fine", "S013")
        }
        .unwrap();

        for sequence in 1..=3 {
            for boundary in ["before commit", "after commit"] {
                let scratch = tempfile::tempdir_in(parent.path()).unwrap();
                let database = scratch.path().join("check.sqlite");
                let scope = EditorialScope {
                    lab: sample.lab().into(),
                    solution: sample.solution().into(),
                };
                let mut store = VerificationStore::open(&database).unwrap();
                let (task, attempt) = accepted(&mut store, sample.clone());
                let accepted_task = store.task(&task).unwrap().unwrap();
                let link = EditorialAction::Link {
                    finding: store.editorial_candidate(&scope, &task, &attempt).unwrap(),
                    role: EvidenceRole::Supports,
                    editor: "editor".into(),
                    reason: "supports the pinned claim".into(),
                    occurred_at: Some(33),
                };
                let action = if sequence == 1 {
                    link
                } else {
                    let head = store
                        .execute_editorial("link", &scope, Some(&workspace), &link)
                        .unwrap()
                        .id;
                    let correction = EditorialAction::Correct {
                        head,
                        role: EvidenceRole::Challenges,
                        editor: "editor".into(),
                        reason: "original reading needs correction".into(),
                        occurred_at: Some(22),
                    };
                    if sequence == 2 {
                        correction
                    } else {
                        let head = store
                            .execute_editorial("correct", &scope, Some(&workspace), &correction)
                            .unwrap()
                            .id;
                        EditorialAction::Withdraw {
                            head,
                            editor: "editor".into(),
                            reason: "interpretation withdrawn".into(),
                            occurred_at: None,
                        }
                    }
                };
                let previous = store.editorial_at(&scope, sequence - 1).unwrap();
                drop(store);

                let config = scratch.path().join("worker.json");
                let worker = Worker {
                    database,
                    receipt: receipt.clone(),
                    scope,
                    action,
                };
                std::fs::write(&config, serde_json::to_vec(&worker).unwrap()).unwrap();
                let output = Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", CHILD, "--ignored", "--nocapture"])
                    .env(CONFIG, &config)
                    .env(BOUNDARY, boundary)
                    .current_dir(scratch.path())
                    .output()
                    .unwrap();
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert!(
                    !output.status.success()
                        && stdout.contains(&format!("editorial abort {boundary}"))
                        && !stderr.contains("panicked"),
                    "{name} event {sequence} {boundary}: {stdout}\n{stderr}"
                );

                let Worker {
                    database,
                    scope,
                    action,
                    ..
                } = worker;
                let mut store = VerificationStore::open(&database).unwrap();
                assert_eq!(store.task(&task).unwrap(), Some(accepted_task));
                let historical = store.editorial_at(&scope, sequence - 1).unwrap();
                assert_eq!(historical.events, previous.events);
                assert_eq!(historical.active, previous.active);
                let committed = boundary == "after commit";
                let current = store.editorial_at(&scope, u64::MAX).unwrap();
                assert_eq!(current.recorded_through, sequence - u64::from(!committed));
                let saved = command(&store.connection, PROBE).unwrap();
                assert_eq!(saved.is_some(), committed);
                let event = store
                    .execute_editorial(PROBE, &scope, (!committed).then_some(&workspace), &action)
                    .unwrap();
                if let Some(saved) = saved {
                    assert_eq!(
                        event,
                        saved
                            .event(&scope, current.store_id.as_deref().unwrap())
                            .unwrap()
                    );
                }
                assert_eq!(event.sequence, sequence);
                assert_eq!(
                    store
                        .execute_editorial(PROBE, &scope, None, &action)
                        .unwrap(),
                    event
                );
                drop(store);

                let reader = VerificationStore::open_read_only(&database).unwrap();
                let historical = reader.editorial_at(&scope, sequence - 1).unwrap();
                assert_eq!(historical.events, previous.events);
                assert_eq!(historical.active, previous.active);
                let current = reader.editorial_at(&scope, u64::MAX).unwrap();
                assert_eq!(current.recorded_through, sequence);
                assert_eq!(current.events.len() as u64, sequence);
                assert_eq!(current.events.last(), Some(&event));
                match sequence {
                    1 => assert_eq!(current.active[0].role, EvidenceRole::Supports),
                    2 => assert_eq!(current.active[0].role, EvidenceRole::Challenges),
                    _ => assert!(current.active.is_empty()),
                }
            }
        }
    }
}
