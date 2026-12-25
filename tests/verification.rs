use pulse::{
    solution::{Mapping, Workspace},
    verification::{Action, CheckResult, Decision, FrozenSample, Outcome, VerificationStore},
};
use std::{fs, path::Path};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const SERIES: &str = "series/a/latency.samples.json";
const RAW: &str = include_str!("../docs/examples/solution/research.solution.json");
const MAP: &str = include_str!("../docs/examples/solution/local.json");

fn copies(root: &Path) -> Mapping {
    let mut map: Mapping = serde_json::from_str(MAP).unwrap();
    let base = root.join("measurements");
    let series = base.join(SERIES);
    fs::create_dir_all(series.parent().unwrap()).unwrap();
    fs::copy(map["measurements"].path.join(SERIES), series).unwrap();
    map.get_mut("measurements").unwrap().path = base;
    map
}

fn queue(store: &mut VerificationStore, target: FrozenSample) -> (String, String) {
    let Outcome::Queued { task, attempt } = store
        .execute(
            "queue",
            &Action::Queue {
                target: Box::new(target),
                requested_by: "researcher".into(),
            },
        )
        .unwrap()
    else {
        panic!("queue should return a task")
    };
    (task, attempt)
}

#[test]
fn observation_proposal_and_dismissal_survive_restart_and_retry() {
    let tmp = tempfile::tempdir().unwrap();
    let map = copies(tmp.path());
    let workspace = Workspace::load(RAW.into(), &map).unwrap();
    let exact = FrozenSample::from_workspace(&workspace, CLAIM, "A-02").unwrap();
    let original_hash = exact.hash().to_owned();
    let db = tmp.path().join("verification.sqlite");
    let mut store = VerificationStore::open(&db).unwrap();
    let (task, attempt) = queue(&mut store, exact);
    let run = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    assert!(store
        .execute_checked("wrong-target", &run, Some("another-input"))
        .is_err());
    assert!(store.task(&task).unwrap().unwrap().attempts[0]
        .observation
        .is_none());
    let propose = Action::Propose {
        task: task.clone(),
        attempt: attempt.clone(),
        author: "author".into(),
    };
    assert!(store.execute("early", &propose).is_err());
    assert_eq!(
        store.task(&task).unwrap().unwrap().attempts[0].finding,
        None
    );
    drop(store);

    fs::remove_file(map["measurements"].path.join(SERIES)).unwrap();
    let mut store = VerificationStore::open(&db).unwrap();
    let finished = store.execute("run", &run).unwrap();
    let Outcome::Finished { observation } = &finished else {
        panic!("expected observation")
    };
    assert_eq!(observation.value, Some(18.4));
    assert_eq!(observation.unit, "ms");
    assert_eq!(observation.threshold, 20.0);
    assert_eq!(observation.result, CheckResult::AtOrBelowThreshold);
    assert_eq!(observation.input_hash, original_hash);
    assert_eq!(
        store.task(&task).unwrap().unwrap().attempts[0].finding,
        None
    );
    let proposed = store.execute("propose", &propose).unwrap();
    let Outcome::Proposed { finding } = &proposed else {
        panic!("expected finding")
    };
    assert_eq!(store.execute("propose", &propose).unwrap(), proposed);
    assert!(store.execute("duplicate finding", &propose).is_err());
    let assess = Action::Assess {
        task: task.clone(),
        attempt: attempt.clone(),
        finding: finding.id.clone(),
        decision: Decision::Dismiss,
        reviewer: "reviewer".into(),
        reason: "out of scope".into(),
        record: Default::default(),
    };
    let dismissed = store.execute("dismiss", &assess).unwrap();
    let retry = Action::Retry {
        task: task.clone(),
        attempt: attempt.clone(),
        requested_by: "reviewer".into(),
    };
    let Outcome::Queued {
        attempt: retry_attempt,
        ..
    } = store.execute("retry", &retry).unwrap()
    else {
        panic!("expected retry")
    };
    assert_ne!(retry_attempt, attempt);
    assert!(store.execute("stale run", &run).is_err());
    assert!(store.execute("stale review", &assess).is_err());
    assert_eq!(store.execute("dismiss", &assess).unwrap(), dismissed);
    let retry_run = Action::Run {
        task: task.clone(),
        attempt: retry_attempt,
    };
    assert_eq!(store.execute("run retry", &retry_run).unwrap(), finished);
    let saved = store.task(&task).unwrap().unwrap();
    assert_eq!(saved.attempts.len(), 2);
    assert_eq!(saved.attempts[0].finding.as_ref(), Some(finding));
    assert_eq!(
        saved.attempts[0].assessment.as_ref().unwrap().decision,
        Decision::Dismiss
    );
    assert_eq!(saved.attempts[1].finding, None);
}

#[test]
fn rollback_leaves_no_assessment_then_32_replays_commit_one_decision() {
    let tmp = tempfile::tempdir().unwrap();
    let workspace = Workspace::load(RAW.into(), &copies(tmp.path())).unwrap();
    let exact = FrozenSample::from_workspace(&workspace, CLAIM, "A-04").unwrap();
    let db = tmp.path().join("verification.sqlite");
    let mut store = VerificationStore::open(&db).unwrap();
    let (task, attempt) = queue(&mut store, exact);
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
                author: "author".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected finding")
    };
    let accept = Action::Assess {
        task: task.clone(),
        attempt: attempt.clone(),
        finding: finding.id.clone(),
        decision: Decision::Accept,
        reviewer: "reviewer".into(),
        reason: "scope confirmed".into(),
        record: Default::default(),
    };
    let raw = rusqlite::Connection::open(&db).unwrap();
    raw.execute_batch(
        "CREATE TRIGGER interrupted BEFORE INSERT ON verification_commands
         WHEN NEW.id = 'decision' BEGIN SELECT RAISE(ABORT, 'interrupted'); END;",
    )
    .unwrap();
    assert!(store
        .execute("decision", &accept)
        .unwrap_err()
        .0
        .contains("interrupted"));
    drop(store);
    let store = VerificationStore::open(&db).unwrap();
    assert_eq!(
        store.task(&task).unwrap().unwrap().attempts[0].assessment,
        None
    );
    raw.execute_batch("DROP TRIGGER interrupted").unwrap();
    drop(raw);
    let barrier = std::sync::Barrier::new(4);
    let outcomes: Vec<_> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    let mut worker = VerificationStore::open(&db).unwrap();
                    barrier.wait();
                    (0..8)
                        .map(|_| worker.execute("decision", &accept).unwrap())
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect()
    });
    assert_eq!(outcomes.len(), 32);
    assert!(outcomes.iter().all(|outcome| outcome == &outcomes[0]));
    drop(store);

    let mut store = VerificationStore::open(&db).unwrap();
    assert_eq!(store.execute("decision", &accept).unwrap(), outcomes[0]);
    let conflict = Action::Assess {
        task: task.clone(),
        attempt,
        finding: finding.id,
        decision: Decision::Dismiss,
        reviewer: "reviewer".into(),
        reason: "changed mind".into(),
        record: Default::default(),
    };
    assert!(store
        .execute("decision", &conflict)
        .unwrap_err()
        .0
        .contains("conflicting"));
    assert!(store.execute("another decision", &conflict).is_err());
    let tasks = store.tasks().unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].attempts.len(), 1);
    assert_eq!(
        tasks[0].attempts[0].assessment.as_ref().unwrap().decision,
        Decision::Accept
    );
}

#[test]
fn unavailable_data_cannot_produce_a_finding_and_foreign_databases_are_untouched() {
    let tmp = tempfile::tempdir().unwrap();
    let workspace = Workspace::load(RAW.into(), &copies(tmp.path())).unwrap();
    assert!(FrozenSample::from_workspace(&workspace, CLAIM, "missing").is_err());
    let exact = FrozenSample::from_workspace(&workspace, CLAIM, "A-03").unwrap();
    let mut store = VerificationStore::open(&tmp.path().join("verification.sqlite")).unwrap();
    let (task, attempt) = queue(&mut store, exact);
    let Outcome::Finished { observation } = store
        .execute(
            "run",
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap()
    else {
        panic!("expected unavailable observation")
    };
    assert_eq!(observation.result, CheckResult::Unavailable);
    assert_eq!(observation.value, None);
    assert!(store
        .execute(
            "propose",
            &Action::Propose {
                task,
                attempt,
                author: "author".into()
            }
        )
        .is_err());

    let foreign = tmp.path().join("foreign.sqlite");
    let raw = rusqlite::Connection::open(&foreign).unwrap();
    raw.execute_batch("CREATE TABLE unrelated (id INTEGER)")
        .unwrap();
    let before = fs::read(&foreign).unwrap();
    assert!(VerificationStore::open(&foreign).is_err());
    assert_eq!(fs::read(&foreign).unwrap(), before);
}

#[test]
fn committed_work_is_recovered_after_a_process_exits_before_acknowledgment() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let worker = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "verification_exit_after_commit_worker",
            "--ignored",
        ])
        .env("PULSE_VERIFICATION_TEST_ROOT", root)
        .output()
        .unwrap();
    assert_eq!(
        worker.status.code(),
        Some(73),
        "{}\n{}",
        String::from_utf8_lossy(&worker.stdout),
        String::from_utf8_lossy(&worker.stderr)
    );
    let mut reopened = VerificationStore::open(&root.join("verification.sqlite")).unwrap();
    let workspace = Workspace::load(RAW.into(), &copies(root)).unwrap();
    let (task, attempt) = queue(
        &mut reopened,
        FrozenSample::from_workspace(&workspace, CLAIM, "A-02").unwrap(),
    );
    assert_eq!(reopened.tasks().unwrap().len(), 1);
    let recovered = reopened.task(&task).unwrap().unwrap();
    assert_eq!(recovered.attempts.len(), 1);
    assert_eq!(recovered.attempts[0].id, attempt);
}

#[test]
#[ignore = "spawned by the process recovery test"]
fn verification_exit_after_commit_worker() {
    let Some(root) = std::env::var_os("PULSE_VERIFICATION_TEST_ROOT") else {
        return;
    };
    let root = Path::new(&root);
    let workspace = Workspace::load(RAW.into(), &copies(root)).unwrap();
    let mut store = VerificationStore::open(&root.join("verification.sqlite")).unwrap();
    queue(
        &mut store,
        FrozenSample::from_workspace(&workspace, CLAIM, "A-02").unwrap(),
    );
    std::process::exit(73);
}
