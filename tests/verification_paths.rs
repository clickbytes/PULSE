use pulse::solution::{Local, Mapping, Provider};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";

struct Demo {
    manifest: PathBuf,
    map: PathBuf,
    receipt: PathBuf,
    source: PathBuf,
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pulse"))
        .args(args)
        .output()
        .unwrap()
}

fn success(args: &[&str]) -> Value {
    let output = run(args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn demo(root: &Path) -> Demo {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples/solution");
    let source = root.join("source");
    let mut mappings = Mapping::new();
    for (repository, relative) in [
        ("papers", "claims/C-0013.md"),
        ("model", "study/claims/C-0013.md"),
        ("measurements", "series/a/latency.samples.json"),
    ] {
        let path = source.join(repository);
        let destination = path.join(relative);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(fixture.join(repository).join(relative), destination).unwrap();
        mappings.insert(
            repository.into(),
            Local {
                provider: Provider::Folder,
                path,
            },
        );
    }
    let manifest = root.join("manifest.json");
    let map = root.join("local.json");
    let receipt = root.join("receipt.json");
    fs::copy(fixture.join("research.solution.json"), &manifest).unwrap();
    fs::write(&map, serde_json::to_vec(&mappings).unwrap()).unwrap();
    success(&[
        "solution",
        "capture",
        manifest.to_str().unwrap(),
        "--map",
        map.to_str().unwrap(),
        "--state",
        receipt.to_str().unwrap(),
        "--keep",
        "--select",
        CLAIM,
        "--sample",
        "A-02",
    ]);
    Demo {
        manifest,
        map,
        receipt,
        source: source.join("papers"),
    }
}

fn queue(demo: &Demo, db: &Path) -> Output {
    run(&[
        "verify",
        "queue",
        db.to_str().unwrap(),
        "--receipt",
        demo.receipt.to_str().unwrap(),
        "--map",
        demo.map.to_str().unwrap(),
        "--id",
        "queue",
        "--actor",
        "researcher",
    ])
}

fn alias(path: &Path, target: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, path).unwrap();
    #[cfg(windows)]
    {
        let output = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", "New-Item -ItemType Junction -Path $env:PULSE_TEST_ALIAS -Target $env:PULSE_TEST_ROOT | Out-Null"])
            .env("PULSE_TEST_ALIAS", path)
            .env("PULSE_TEST_ROOT", target)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn cli_refuses_source_destinations_before_opening_sqlite() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let linked = tmp.path().join("via-alias");
    alias(&linked, &demo.source);
    for db in [
        demo.source.join("checks.sqlite"),
        demo.source.join("missing/new/checks.sqlite"),
        linked.join("checks.sqlite"),
        linked.join("missing/new/checks.sqlite"),
    ] {
        let output = queue(&demo, &db);
        assert!(!output.status.success(), "created {}", db.display());
        assert!(String::from_utf8_lossy(&output.stderr).contains("outside source"));
        assert!(!db.exists());
    }
}

#[test]
fn cli_protects_retained_inputs_and_leaves_invalid_requests_unwritten() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let archive = tmp.path().join("receipt.json.files");
    let db = archive.join("checks.sqlite");
    let output = queue(&demo, &db);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("outside manifest, mapping and snapshot")
    );
    assert!(!db.exists());

    let file = tmp.path().join("invalid.sqlite");
    let output = run(&[
        "verify",
        "queue",
        file.to_str().unwrap(),
        "--receipt",
        demo.receipt.to_str().unwrap(),
        "--map",
        demo.map.to_str().unwrap(),
        "--id",
        "queue",
        "--actor",
        "researcher",
        "--unrecognized",
        "value",
    ]);
    assert!(!output.status.success());
    assert!(!file.exists());
    let sidecar = tmp.path().join("invalid.sqlite-wal");
    alias(&sidecar, &demo.source);
    let output = queue(&demo, &file);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("outside source"));
    assert!(!file.exists());
}

#[test]
fn list_reads_version_one_without_migrating_it() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let db = tmp.path().join("checks.sqlite");
    assert!(queue(&demo, &db).status.success());
    let raw = rusqlite::Connection::open(&db).unwrap();
    raw.execute_batch(
        "DROP TABLE handoff_policy;
         DROP TABLE handoffs;
         DROP TABLE handoff_commands;
         DROP TABLE editorial_events;
         DROP TABLE editorial_store;
         PRAGMA user_version = 1;",
    )
    .unwrap();
    drop(raw);
    let before = fs::read(&db).unwrap();
    let tasks = success(&["verify", "list", db.to_str().unwrap()]);
    assert_eq!(tasks.as_array().unwrap().len(), 1);
    assert_eq!(fs::read(&db).unwrap(), before);
    let name = db.to_str().unwrap();
    let invalid = run(&["verify", "migrate", name, "--other", "invalid"]);
    assert!(!invalid.status.success());
    assert_eq!(fs::read(&db).unwrap(), before);
    let migration = success(&["verify", "migrate", name]);
    assert_eq!(migration["store_id"].as_str().unwrap().len(), 32);
    assert_eq!(success(&["verify", "list", name]), tasks);
    assert_eq!(success(&["verify", "migrate", name]), migration);
    let absent = tmp.path().join("unopened.db");
    assert!(!run(&["verify", "migrate", absent.to_str().unwrap()])
        .status
        .success());
    assert!(!absent.exists());
}

#[test]
fn cli_handoff_rejects_an_approval_after_the_manifest_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let db = tmp.path().join("checks.sqlite");
    let queued = queue(&demo, &db);
    assert!(
        queued.status.success(),
        "{}",
        String::from_utf8_lossy(&queued.stderr)
    );
    let queued: Value = serde_json::from_slice(&queued.stdout).unwrap();
    let task = queued["task"].as_str().unwrap();
    let attempt = queued["attempt"].as_str().unwrap();
    let file = db.to_str().unwrap();
    success(&[
        "verify",
        "run",
        file,
        "--id",
        "run",
        "--task",
        task,
        "--attempt",
        attempt,
    ]);
    let finding = success(&[
        "verify",
        "propose",
        file,
        "--id",
        "find",
        "--task",
        task,
        "--attempt",
        attempt,
        "--actor",
        "author",
    ]);
    success(&[
        "verify",
        "accept",
        file,
        "--id",
        "accept",
        "--task",
        task,
        "--attempt",
        attempt,
        "--actor",
        "reviewer",
        "--reason",
        "checked",
        "--finding",
        finding["finding"]["id"].as_str().unwrap(),
    ]);
    let handoff_args = |id: &str, action: &str| {
        [
            "verify",
            "handoff",
            file,
            "--id",
            id,
            "--manifest",
            demo.manifest.to_str().unwrap(),
            "--map",
            demo.map.to_str().unwrap(),
            "--action",
            action,
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>()
    };
    let handoff = |id: &str, body: Value| {
        let args = handoff_args(id, &body.to_string());
        success(&args.iter().map(String::as_str).collect::<Vec<_>>())
    };
    handoff(
        "enable",
        json!({"kind":"set_enabled","enabled":true,"actor":"owner"}),
    );
    let created = handoff(
        "share",
        json!({"kind":"propose","task":task,"attempt":attempt,"recipient":"replication","purpose":"check sample","author":"owner","forward_from":null}),
    );
    let id = created["handoff"].as_str().unwrap();
    let approval = handoff(
        "approve",
        json!({"kind":"approve","handoff":id,"reviewer":"reviewer"}),
    );
    let before = fs::read(&db).unwrap();
    let mut revised: Value = serde_json::from_slice(&fs::read(&demo.manifest).unwrap()).unwrap();
    revised["nodes"][2]["name"] = json!("Renamed recipient study");
    fs::write(&demo.manifest, revised.to_string()).unwrap();
    let body = json!({"kind":"deliver","handoff":id,"approval":approval["approval"]["id"],"actor":"owner"});
    let args = handoff_args("deliver", &body.to_string());
    let rejected = run(&args.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(!rejected.status.success());
    assert_eq!(fs::read(&db).unwrap(), before);
}
