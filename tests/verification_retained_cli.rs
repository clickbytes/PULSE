use pulse::{
    solution::{digest, Local, Mapping, Provider, Workspace},
    verification::{Action, Decision, FrozenSample, Outcome, VerificationStore},
};
use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const SOLUTION: &str = include_str!("../docs/examples/solution/research.solution.json");
const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const OTHER: &str = "lab-01/replication/model/study/claims/C-0013.md";
const DATA: &[u8] =
    include_bytes!("../docs/examples/solution/measurements/series/a/latency.samples.json");

fn command(root: &Path, database: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pulse"))
        .current_dir(root)
        .args(["verify", "evidence", database])
        .args(args)
        .output()
        .unwrap()
}

fn read(root: &Path, database: &str, args: &[&str]) -> Value {
    let output = command(root, database, args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn rejects(root: &Path, database: &str, args: &[&str], reason: &str) {
    let output = command(root, database, args);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && stderr.contains(reason),
        "{stderr}"
    );
}

fn setup(root: &Path) -> String {
    let checkout = tempfile::tempdir_in(root).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples/solution");
    for relative in [
        "papers/claims/C-0013.md",
        "model/study/claims/C-0013.md",
        "measurements/series/a/latency.samples.json",
    ] {
        let destination = checkout.path().join(relative);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(fixture.join(relative), destination).unwrap();
    }
    let map: Mapping = ["papers", "model", "measurements"]
        .into_iter()
        .map(|repo| {
            (
                repo.into(),
                Local {
                    provider: Provider::Folder,
                    path: checkout.path().join(repo),
                },
            )
        })
        .collect();
    let w = Workspace::load(SOLUTION.into(), &map).unwrap();
    w.save_selection(&root.join("snapshot.json"), true, Some(OTHER.into()), None)
        .unwrap();
    let other_manifest = Workspace::load(format!("{SOLUTION}\n"), &map).unwrap();
    other_manifest
        .save(&root.join("different.json"), true)
        .unwrap();
    let mut store = VerificationStore::open(&root.join("store.sqlite")).unwrap();
    let Outcome::Queued { task, attempt } = store
        .execute(
            "q",
            &Action::Queue {
                target: Box::new(FrozenSample::from_workspace(&w, CLAIM, "A-04").unwrap()),
                requested_by: "researcher".into(),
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
                author: "researcher".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected finding")
    };
    store
        .execute(
            "accept",
            &Action::Assess {
                task: task.clone(),
                attempt: attempt.clone(),
                finding: finding.id,
                decision: Decision::Accept,
                reviewer: "reader".into(),
                reason: "checked".into(),
                record: Default::default(),
            },
        )
        .unwrap();
    store
        .execute(
            "retry",
            &Action::Retry {
                task,
                attempt,
                requested_by: "researcher".into(),
            },
        )
        .unwrap();
    checkout.close().unwrap();
    store.editorial_store_id().unwrap().unwrap()
}

const BASE: &[&str] = &[
    "--task",
    "task:q",
    "--attempt",
    "attempt:q",
    "--receipt",
    "snapshot.json",
];

#[test]
fn offline_evidence_requires_the_exact_occurrence_and_never_uses_live_sources() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let store = setup(root);
    let original_db = fs::read(root.join("store.sqlite")).unwrap();
    let original_receipt = fs::read(root.join("snapshot.json")).unwrap();
    let archive_blob = root.join("snapshot.json.files").join(digest(DATA));
    let mut guarded = BASE.to_vec();
    guarded.extend(["--store", &store]);
    let report = read(root, "store.sqlite", &guarded);
    assert_eq!(report["store_id"], store);
    assert_eq!(report["task"], "task:q");
    assert_eq!(report["attempt"], "attempt:q");
    assert_eq!(report["finding"], "finding:propose");
    assert_eq!(report["assessment"]["decision"], "accept");
    assert_eq!(report["retained"]["target"]["key"], CLAIM);
    assert_eq!(report["retained"]["target"]["sample"], "A-04");
    assert_eq!(report["retained"]["comparison"], "upper");
    assert_eq!(report["retained"]["observation"], report["recorded"]);
    assert_eq!(report["recorded"]["value"], 21.5);
    assert_eq!(report["retained"]["data"]["status"], "available_exact");
    assert_eq!(fs::read(&archive_blob).unwrap(), DATA);

    let mut wrong = BASE.to_vec();
    wrong[3] = "attempt:retry";
    rejects(root, "store.sqlite", &wrong, "no recorded finding");
    wrong[3] = "attempt:missing";
    rejects(root, "store.sqlite", &wrong, "unknown attempt");
    wrong[3] = "attempt:q";
    wrong[5] = "different.json";
    rejects(
        root,
        "store.sqlite",
        &wrong,
        "different solution manifest revision",
    );
    wrong[5] = "snapshot.json";
    wrong.extend(["--store", "different-store"]);
    rejects(root, "store.sqlite", &wrong, "does not match --store");
    rejects(
        root,
        "store.sqlite",
        &["--task", "task:q", "--receipt", "snapshot.json"],
        "--attempt required",
    );
    let mut duplicate = BASE.to_vec();
    duplicate.extend(["--attempt", "attempt:retry"]);
    rejects(root, "store.sqlite", &duplicate, "repeated argument");
    let mut extra = BASE.to_vec();
    extra.extend(["--map", "unused.json"]);
    rejects(root, "store.sqlite", &extra, "unexpected evidence argument");
    rejects(root, "absent.sqlite", BASE, "database not found");
    assert!(!root.join("absent.sqlite").exists());
    fs::remove_file(archive_blob).unwrap();
    let missing = read(root, "store.sqlite", BASE);
    assert_eq!(missing["recorded"], report["recorded"]);
    assert_eq!(missing["retained"]["data"]["status"], "missing");
    assert!(missing["retained"]["observation"].is_null());
    assert_eq!(fs::read(root.join("store.sqlite")).unwrap(), original_db);
    assert_eq!(
        fs::read(root.join("snapshot.json")).unwrap(),
        original_receipt
    );
}

#[test]
fn legacy_store_stays_read_only_and_protected_receipt_paths_reject_database_and_sidecars() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let store_id = setup(root);
    let db = root.join("store.sqlite");
    fs::copy(&db, root.join("snapshot.json.files/contained.sqlite")).unwrap();
    rejects(
        root,
        "snapshot.json.files/contained.sqlite",
        BASE,
        "outside manifest, mapping and snapshot",
    );
    rejects(
        root,
        "snapshot.json",
        BASE,
        "outside manifest, mapping and snapshot",
    );
    let sidecar = root.join("store.sqlite-journal");
    fs::copy(root.join("snapshot.json"), &sidecar).unwrap();
    let mut args = BASE.to_vec();
    args[5] = "store.sqlite-journal";
    rejects(
        root,
        "store.sqlite",
        &args,
        "outside manifest, mapping and snapshot",
    );
    fs::remove_file(sidecar).unwrap();

    let raw = rusqlite::Connection::open(&db).unwrap();
    raw.execute_batch(
        "DROP TABLE editorial_events; DROP TABLE editorial_store; PRAGMA user_version=2;",
    )
    .unwrap();
    drop(raw);
    let before = fs::read(&db).unwrap();
    assert!(read(root, "store.sqlite", BASE)["store_id"].is_null());
    let mut guarded = BASE.to_vec();
    guarded.extend(["--store", &store_id]);
    rejects(root, "store.sqlite", &guarded, "does not match --store");
    assert_eq!(fs::read(db).unwrap(), before);
}
