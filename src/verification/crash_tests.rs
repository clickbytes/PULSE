use super::*;
use crate::solution::Mapping;
use std::{io::Write, process::Command};

const CHILD: &str = "verification::crash_tests::crash_worker";
const PROBE: &str = "crash-probe";
const PHASES: [&str; 4] = ["queue", "run", "propose", "assess"];
const BOUNDARY: &str = "PULSE_VERIFICATION_TEST_BOUNDARY";
const PHASE: &str = "PULSE_VERIFICATION_TEST_PHASE";
const DATABASE: &str = "PULSE_VERIFICATION_TEST_DATABASE";

pub(super) fn abort_at(boundary: &str, command: &str) {
    if command == PROBE && std::env::var(BOUNDARY).as_deref() == Ok(boundary) {
        let mut output = std::io::stdout().lock();
        writeln!(output, "aborting verification {boundary}").unwrap();
        output.flush().unwrap();
        std::process::abort();
    }
}

fn action(store: &VerificationStore, phase: &str) -> Action {
    if phase == "queue" {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut map: Mapping =
            serde_json::from_str(include_str!("../../docs/examples/solution/local.json")).unwrap();
        for entry in map.values_mut() {
            entry.path = root.join(&entry.path);
        }
        let w = Workspace::load(
            include_str!("../../docs/examples/solution/research.solution.json").into(),
            &map,
        )
        .unwrap();
        let target =
            FrozenSample::from_workspace(&w, "lab-01/latency/papers/claims/C-0013.md", "A-02")
                .unwrap();
        return Action::Queue {
            target: Box::new(target),
            requested_by: "Requester".into(),
        };
    }
    let task = store.tasks().unwrap().pop().unwrap();
    let attempt = task.attempts.last().unwrap();
    match phase {
        "run" => Action::Run {
            task: task.id,
            attempt: attempt.id.clone(),
        },
        "propose" => Action::Propose {
            task: task.id,
            attempt: attempt.id.clone(),
            author: "Analyst".into(),
        },
        "assess" => Action::Assess {
            task: task.id,
            attempt: attempt.id.clone(),
            finding: attempt.finding.as_ref().unwrap().id.clone(),
            decision: Decision::Accept,
            reviewer: "Reviewer".into(),
            reason: "Frozen observation checked.".into(),
            record: Default::default(),
        },
        _ => panic!("unknown test phase {phase}"),
    }
}

#[test]
#[ignore = "spawn only from the isolated crash test"]
fn crash_worker() {
    let phase = std::env::var(PHASE).unwrap();
    let db = std::env::var_os(DATABASE).unwrap();
    let mut store = VerificationStore::open(Path::new(&db)).unwrap();
    let request = action(&store, &phase);
    store.execute(PROBE, &request).unwrap();
    panic!("transaction returned without reaching the requested abort boundary");
}

fn recorded_outcome(store: &VerificationStore) -> Option<Outcome> {
    store
        .connection
        .query_row(
            "SELECT outcome FROM verification_commands WHERE id = ?1",
            [PROBE],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .unwrap()
        .map(|value| serde_json::from_str(&value).unwrap())
}

fn assert_phase(store: &VerificationStore, completed: usize) {
    let tasks = store.tasks().unwrap();
    assert_eq!(tasks.len(), usize::from(completed > 0));
    if let Some(task) = tasks.first() {
        assert_eq!(task.target.sample(), "A-02");
        assert_eq!(task.attempts.len(), 1);
        let attempt = &task.attempts[0];
        assert_eq!(attempt.observation.is_some(), completed >= 2);
        assert_eq!(attempt.finding.is_some(), completed >= 3);
        assert_eq!(
            attempt.assessment.as_ref().map(|a| a.decision),
            (completed >= 4).then_some(Decision::Accept)
        );
    }
}

#[test]
fn subprocess_abort_separates_uncommitted_and_unacknowledged_phases() {
    for (index, phase) in PHASES.into_iter().enumerate() {
        for (boundary, committed) in [("before commit", false), ("after commit", true)] {
            let temp = tempfile::tempdir().unwrap();
            let db = temp.path().join("verification.sqlite");
            let mut store = VerificationStore::open(&db).unwrap();
            for prior in &PHASES[..index] {
                let request = action(&store, prior);
                store.execute(prior, &request).unwrap();
            }
            let request = action(&store, phase);
            assert_phase(&store, index);
            drop(store);

            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", CHILD, "--ignored", "--nocapture"])
                .current_dir(temp.path())
                .env(PHASE, phase)
                .env(DATABASE, &db)
                .env(BOUNDARY, boundary)
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                stdout.contains(&format!("aborting verification {boundary}")),
                "{phase}: {stdout}\n{stderr}"
            );
            assert!(
                !output.status.success(),
                "{phase} unexpectedly returned successfully"
            );
            assert!(!stderr.contains("panicked"), "{phase}: {stderr}");

            let mut recovered = VerificationStore::open(&db).unwrap();
            assert_phase(&recovered, index + usize::from(committed));
            let old_outcome = recorded_outcome(&recovered);
            assert_eq!(old_outcome.is_some(), committed, "{phase} {boundary}");
            let replay = recovered.execute(PROBE, &request).unwrap();
            if let Some(old) = old_outcome {
                assert_eq!(replay, old);
            }
            assert_eq!(recorded_outcome(&recovered), Some(replay.clone()));
            assert_eq!(recovered.execute(PROBE, &request).unwrap(), replay);
            assert_phase(&recovered, index + 1);
        }
    }
}
