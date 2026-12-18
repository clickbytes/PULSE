use pulse::{
    solution::{Mapping, Workspace},
    verification::{Action, FrozenSample, VerificationStore},
};
use serde_json::{json, Value};
use std::{
    path::Path,
    process::{Command, Output},
};

const SECRET: &str = "private actor text";
const MANIFEST: &str = include_str!("../docs/examples/experiments/research.solution.json");

struct Demo {
    root: tempfile::TempDir,
    workspace: Workspace,
}

impl Demo {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let base = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut map: Mapping =
            serde_json::from_str(include_str!("../docs/examples/experiments/local.json")).unwrap();
        for local in map.values_mut() {
            local.path = base.join(&local.path);
        }
        std::fs::write(root.path().join("manifest.json"), MANIFEST).unwrap();
        std::fs::write(
            root.path().join("map.json"),
            serde_json::to_vec(&map).unwrap(),
        )
        .unwrap();
        let workspace = Workspace::load(MANIFEST.into(), &map).unwrap();
        Self { root, workspace }
    }

    fn run(&self, db: &str, extra: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pulse"))
            .current_dir(self.root.path())
            .args([
                "verify",
                "inbox",
                db,
                "--manifest",
                "manifest.json",
                "--map",
                "map.json",
            ])
            .args(extra)
            .output()
            .unwrap()
    }

    fn read(&self, extra: &[&str]) -> Value {
        let output = self.run("store.sqlite", extra);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(!stdout.contains(SECRET));
        assert!(!stdout.contains("fixtures"));
        assert!(!stdout.contains("store.sqlite"));
        assert!(!stdout.contains("manifest.json"));
        serde_json::from_str(&stdout).unwrap()
    }
}

#[test]
fn inbox_cli_limits_scope_pages_and_private_data() {
    let demo = Demo::new();
    let db = demo.root.path().join("store.sqlite");
    let mut store = VerificationStore::open(&db).unwrap();
    for (id, experiment, view) in [
        ("one", "seed-grid", "fine"),
        ("two", "seed-grid", "fine"),
        ("other-study", "synapse-budget", "all"),
    ] {
        let target =
            FrozenSample::from_experiment(&demo.workspace, experiment, view, "S013").unwrap();
        store
            .execute(
                id,
                &Action::Queue {
                    target: Box::new(target),
                    requested_by: SECRET.into(),
                },
            )
            .unwrap();
    }
    let store_id = store.editorial_store_id().unwrap();
    drop(store);
    let before = std::fs::read(&db).unwrap();
    let first = demo.read(&["--study", "seed", "--status", "work", "--limit", "1"]);
    assert_eq!(
        first["scope"],
        json!({"lab":"demo","solution":"rule-comparison"})
    );
    assert_eq!(first["store_id"], json!(store_id));
    assert_eq!(
        first["sources"],
        json!({
            "verification":true,"handoffs":true,"editorial":true,"editorial_through":0
        })
    );
    assert_eq!(
        first["counts"],
        json!({"work":2,"decisions":0,"blocked":0,"recorded":0})
    );
    assert_eq!(
        first["page"],
        json!({"offset":0,"limit":1,"total":2,"next_offset":1})
    );
    let second = demo.read(&[
        "--study", "seed", "--status", "work", "--limit", "1", "--offset", "1",
    ]);
    assert_eq!(
        second["page"],
        json!({"offset":1,"limit":1,"total":2,"next_offset":null})
    );
    assert_ne!(first["rows"][0]["key"], second["rows"][0]["key"]);
    for row in [first["rows"][0].clone(), second["rows"][0].clone()] {
        assert_eq!(row["study"], "seed");
        assert_eq!(row["key"]["kind"], "check");
        assert_ne!(row["key"]["id"], "task:other-study");
        assert_eq!(row["record"]["phase"], "run");
        assert!(row["record"]["input_hash"].is_string());
        assert!(row["record"].get("value").is_none());
    }
    let filtered = demo.read(&["--study", "seed", "--status", "decision"]);
    assert_eq!(filtered["counts"]["work"], 2);
    assert_eq!(filtered["page"]["total"], 0);
    assert_eq!(filtered["rows"], json!([]));
    assert_eq!(std::fs::read(&db).unwrap(), before);

    let revised = MANIFEST.replace("SEED + SYNAPSE", "Revised dashboard");
    std::fs::write(demo.root.path().join("manifest.json"), revised).unwrap();
    let stale = demo.read(&["--study", "seed"]);
    assert_ne!(stale["manifest_hash"], first["manifest_hash"]);
    assert_eq!(stale["rows"][0]["source"], "changed");
    assert_eq!(stale["rows"][0]["status"], "work");

    let different = MANIFEST.replace("rule-comparison", "different-solution");
    std::fs::write(demo.root.path().join("manifest.json"), different).unwrap();
    let unrelated = demo.read(&[]);
    assert_eq!(unrelated["scope"]["solution"], "different-solution");
    assert_eq!(unrelated["page"]["total"], 0);
    assert_eq!(unrelated["rows"], json!([]));
}

#[test]
fn inbox_cli_rejects_bad_options_and_protected_database_and_leaves_legacy_untouched() {
    let demo = Demo::new();
    let db = demo.root.path().join("store.sqlite");
    drop(VerificationStore::open(&db).unwrap());
    for extra in [
        vec!["--limit", "0"],
        vec!["--limit", "101"],
        vec!["--offset", "-1"],
        vec!["--study", "unknown"],
        vec!["--study", "lab"],
        vec!["--status", "pending"],
        vec!["--limit", "1", "--limit", "2"],
        vec!["--receipt", "unused"],
    ] {
        assert!(
            !demo.run("store.sqlite", &extra).status.success(),
            "{extra:?}"
        );
    }
    assert!(!demo.run("missing.sqlite", &[]).status.success());
    assert!(!demo.root.path().join("missing.sqlite").exists());
    let protected = demo.run("manifest.json", &[]);
    assert!(!protected.status.success());
    assert!(String::from_utf8_lossy(&protected.stderr).contains("outside manifest"));

    let sql = rusqlite::Connection::open(&db).unwrap();
    sql.execute_batch(
        "DROP TABLE editorial_events; DROP TABLE editorial_store; PRAGMA user_version=2;",
    )
    .unwrap();
    drop(sql);
    let before = std::fs::read(&db).unwrap();
    let legacy = demo.read(&[]);
    assert_eq!(legacy["store_id"], Value::Null);
    assert_eq!(legacy["sources"]["editorial"], false);
    assert_eq!(legacy["sources"]["editorial_through"], Value::Null);
    assert_eq!(std::fs::read(&db).unwrap(), before);
}
