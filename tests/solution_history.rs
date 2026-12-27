use pulse::solution::{
    digest,
    experiment::history::{HistoryProjection, ScopeCover},
    Local, Manifest, Mapping, Provider, Workspace,
};
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

const SOLUTION: &str = include_str!("../docs/examples/experiments/history.solution.json");
const LEGACY: &str = include_str!("../docs/examples/experiments/annotated.solution.json");
const HISTORY: &[u8] = include_bytes!("../fixtures/seed/history.json");
const CONTRACT: &[u8] = include_bytes!("../fixtures/seed/manifest.json");
const DATASET: &[u8] = include_bytes!("../fixtures/seed/seed.csv");

fn copy(root: &Path) -> Mapping {
    fs::create_dir_all(root).unwrap();
    for (name, bytes) in [
        ("history.json", HISTORY),
        ("manifest.json", CONTRACT),
        ("seed.csv", DATASET),
    ] {
        fs::write(root.join(name), bytes).unwrap();
    }
    Mapping::from([(
        "seed-data".into(),
        Local {
            provider: Provider::Folder,
            path: root.to_owned(),
        },
    )])
}

fn read(raw: &str, map: &Mapping) -> Workspace {
    Workspace::load(raw.into(), map).unwrap()
}

fn unavailable(workspace: &Workspace, expected: &str) {
    let e = &workspace.view.experiments["seed-grid"];
    let Some(HistoryProjection::Unavailable { reason, .. }) = &e.history else {
        panic!("expected unavailable history, found {:?}", e.history);
    };
    assert!(reason.contains(expected), "{reason}");
    assert_eq!(e.evaluation.views["coarse"].ids.len(), 9);
}

fn says_synthetic(workspace: &Workspace) -> bool {
    let history = workspace.view.experiments["seed-grid"].history.as_ref();
    history.unwrap().says_synthetic()
}

#[test]
fn actual_authored_history_and_computed_views_stay_distinct_through_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("seed");
    let map = copy(&repo);
    let workspace = read(SOLUTION, &map);
    let e = &workspace.view.experiments["seed-grid"];
    let Some(HistoryProjection::Available(h)) = &e.history else {
        panic!("{:?}", e.history);
    };
    assert!(h.synthetic);
    assert_eq!(h.artifact_experiment, "EXP-03");
    assert_eq!(h.claim, "C-017");
    assert_eq!(h.provenance.history.sha256, digest(HISTORY));
    assert_eq!(h.provenance.contract.sha256, digest(CONTRACT));
    assert_eq!(h.provenance.dataset.sha256, digest(DATASET));
    assert_eq!(h.provenance.history.stamp, h.provenance.history.sha256);
    assert_eq!(h.provenance.history.bytes, HISTORY.len() as u64);
    assert_eq!(h.milestones.len(), 8);
    assert_eq!(h.revision_history[0].scope, "sampled points");
    assert_eq!(h.revision_history[1].scope, "entire restricted interval");
    assert_eq!(h.runs[0].id, "RUN-031");
    assert_eq!(h.runs[0].at, "R-031");
    assert_eq!(h.runs[0].finding, "F-042");
    assert_eq!(h.runs[1].id, "RUN-041");
    assert_eq!(h.runs[1].at, "R-041");
    assert_eq!(h.runs[1].sample.as_deref(), Some("S013"));
    assert_eq!(h.runs[1].shared_inputs.as_deref(), Some("RUN-031"));
    assert_eq!(h.relations.len(), 3);
    assert!(!e.evaluation.views["coarse"]
        .ids
        .iter()
        .any(|id| id == "S013"));
    assert_eq!(e.evaluation.views["fine"].ids.len(), 17);
    assert_eq!(e.evaluation.views["fine"].exceedances.len(), 1);
    let receipt = dir.path().join("prior.json");
    workspace.save(&receipt, true).unwrap();
    let original = serde_json::to_value(&e.history).unwrap();
    fs::write(repo.join("history.json"), "[]").unwrap();
    unavailable(&read(SOLUTION, &map), "artifact digest mismatch");
    let reopened = Workspace::reopen(&receipt, &Mapping::new()).unwrap();
    assert_eq!(
        serde_json::to_value(&reopened.view.experiments["seed-grid"].history).unwrap(),
        original
    );
    fs::remove_file(dir.path().join("prior.json.files").join(digest(HISTORY))).unwrap();
    let damaged = Workspace::reopen(&receipt, &map).unwrap();
    assert!(!damaged.view.experiments.contains_key("seed-grid"));
    assert!(damaged.view.unavailable.contains_key("seed-data"));
    let legacy = read(LEGACY, &map);
    assert!(serde_json::to_value(&legacy.view.experiments["seed-grid"])
        .unwrap()
        .get("history")
        .is_none());
}

#[test]
fn exact_declarations_fail_closed_without_preventing_rule_evaluation() {
    let dir = tempfile::tempdir().unwrap();
    let map = copy(dir.path());
    let file = dir.path().join("history.json");
    let baseline: Value = serde_json::from_slice(HISTORY).unwrap();
    for (field, value, reason) in [
        ("/experiment", json!("EXP-99"), "scope"),
        ("/synthetic", json!(false), "synthetic"),
        (
            "/revision_history/1/revision",
            json!(1),
            "duplicate history claim",
        ),
        (
            "/milestones/1/0",
            json!("R-003"),
            "duplicate history milestone",
        ),
        ("/runs/1/at", json!("R-999"), "unknown milestone"),
        ("/runs/1/view", json!("unknown"), "unknown experiment view"),
        ("/runs/1/view", json!("coarse"), "outside its run view"),
        ("/runs/0/shared_inputs", json!("RUN-041"), "prior run"),
        (
            "/runs/1/finding",
            json!("F-042"),
            "duplicate history run or finding",
        ),
        (
            "/runs/1/id",
            json!("F-057"),
            "duplicate history run or finding",
        ),
        (
            "/runs/1/id",
            json!("F-042"),
            "duplicate history run or finding",
        ),
        (
            "/runs/1/finding",
            json!("RUN-031"),
            "duplicate history run or finding",
        ),
        (
            "/runs/1/finding",
            json!("R-003"),
            "duplicate history run or finding",
        ),
        ("/relations/0/2", json!("C-017@999"), "history relation"),
    ] {
        let mut history = baseline.clone();
        if field == "/runs/0/shared_inputs" {
            history["runs"][0]["shared_inputs"] = value;
        } else {
            *history.pointer_mut(field).unwrap() = value;
        }
        let bytes = serde_json::to_vec(&history).unwrap();
        fs::write(&file, &bytes).unwrap();
        let mut solution: Value = serde_json::from_str(SOLUTION).unwrap();
        solution["experiments"][0]["history"]["sha256"] = json!(digest(&bytes));
        unavailable(&read(&solution.to_string(), &map), reason);
    }
    fs::write(&file, vec![b' '; 64 * 1024 + 1]).unwrap();
    unavailable(&read(SOLUTION, &map), "64 KiB");
    fs::remove_file(&file).unwrap();
    unavailable(&read(SOLUTION, &map), "history.json");
}

#[test]
fn both_bundle_byte_digests_are_required_and_binding_format_is_strict() {
    let dir = tempfile::tempdir().unwrap();
    let map = copy(dir.path());
    let baseline: Value = serde_json::from_str(SOLUTION).unwrap();
    for field in ["contract_sha256", "dataset_sha256"] {
        let mut changed = baseline.clone();
        changed["experiments"][0]["history"][field] = json!("f".repeat(64));
        let workspace = read(&changed.to_string(), &map);
        unavailable(&workspace, "bundle digest mismatch");
        assert!(says_synthetic(&workspace), "the intact file still says so");
    }
    let mut changed = baseline.clone();
    changed["experiments"][0]["history"]["sha256"] = json!("f".repeat(64));
    let workspace = read(&changed.to_string(), &map);
    unavailable(&workspace, "artifact digest mismatch");
    assert!(
        !says_synthetic(&workspace),
        "a changed file is not believed"
    );
    for (key, value) in [
        ("format", json!("generic-history")),
        ("path", json!("../history.json")),
        ("path", json!("manifest.json")),
        ("sha256", json!("bad")),
    ] {
        let mut changed = baseline.clone();
        changed["experiments"][0]["history"][key] = value;
        assert!(Manifest::parse(&changed.to_string()).is_err());
    }
    let mut contract: Value = serde_json::from_slice(CONTRACT).unwrap();
    contract["scope"]["project"] = json!("lookalike");
    fs::write(dir.path().join("manifest.json"), contract.to_string()).unwrap();
    unavailable(&read(SOLUTION, &map), "bundle digest mismatch");
}

#[test]
fn shared_history_has_independent_exact_bindings_across_studies() {
    let dir = tempfile::tempdir().unwrap();
    let map = copy(dir.path());
    let mut solution: Value = serde_json::from_str(SOLUTION).unwrap();
    let mut study = solution["nodes"][1].clone();
    study["id"] = json!("replication");
    solution["nodes"].as_array_mut().unwrap().push(study);
    solution["nodes"][0]["children"]
        .as_array_mut()
        .unwrap()
        .push(json!("replication"));
    let mut experiment = solution["experiments"][0].clone();
    experiment["id"] = json!("replicated-grid");
    experiment["node"] = json!("replication");
    solution["experiments"]
        .as_array_mut()
        .unwrap()
        .push(experiment);
    let workspace = read(&solution.to_string(), &map);
    for (id, node) in [("seed-grid", "seed"), ("replicated-grid", "replication")] {
        let e = &workspace.view.experiments[id];
        assert_eq!(e.node, node);
        assert!(matches!(e.history, Some(HistoryProjection::Available(_))));
    }
    let shared = solution["experiments"]
        .as_array_mut()
        .unwrap()
        .last_mut()
        .unwrap();
    shared["history"]["contract_sha256"] = json!("f".repeat(64));
    let workspace = read(&solution.to_string(), &map);
    assert!(matches!(
        workspace.view.experiments["seed-grid"].history,
        Some(HistoryProjection::Available(_))
    ));
    assert!(matches!(
        workspace.view.experiments["replicated-grid"].history,
        Some(HistoryProjection::Unavailable { .. })
    ));
}

#[test]
fn git_history_uses_the_captured_commit_and_refuses_a_missing_blob() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("seed");
    let mut map = copy(&root);
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", root.join("unused-global-config"))
            .env("GIT_ALLOW_PROTOCOL", "")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_OBJECT_DIRECTORY")
            .env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "--quiet"]);
    git(&[
        "-c",
        "core.autocrlf=false",
        "add",
        "history.json",
        "manifest.json",
        "seed.csv",
    ]);
    git(&[
        "-c",
        "user.name=History test",
        "-c",
        "user.email=fixture@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "gc.auto=0",
        "commit",
        "--quiet",
        "-m",
        "exact files",
    ]);
    let blob = git(&["rev-parse", "HEAD:history.json"]);
    map.get_mut("seed-data").unwrap().provider = Provider::Git;
    fs::write(root.join("history.json"), "[]").unwrap();
    let workspace = read(SOLUTION, &map);
    let Some(HistoryProjection::Available(history)) =
        &workspace.view.experiments["seed-grid"].history
    else {
        panic!("committed history must remain available with a dirty working file");
    };
    assert_eq!(history.provenance.history.sha256, digest(HISTORY));
    assert_eq!(
        history.provenance.history.stamp.split_once(':').unwrap().1,
        blob
    );
    let receipt = dir.path().join("git.json");
    workspace.save(&receipt, false).unwrap();
    fs::remove_file(
        root.join(".git")
            .join("objects")
            .join(&blob[..2])
            .join(&blob[2..]),
    )
    .unwrap();
    fs::write(root.join("history.json"), HISTORY).unwrap();
    let reopened = Workspace::reopen(&receipt, &map).unwrap();
    assert!(reopened.view.unavailable.contains_key("seed-data"));
    assert!(!reopened.view.experiments.contains_key("seed-grid"));
}

/// SEED read from a copy whose history records `covers` for its second scope revision.
fn covering(covers: &str) -> Workspace {
    let dir = tempfile::tempdir().unwrap();
    let map = copy(dir.path());
    let mut history: Value = serde_json::from_slice(HISTORY).unwrap();
    history["revision_history"][1]["covers"] = json!(covers);
    let bytes = serde_json::to_vec(&history).unwrap();
    fs::write(dir.path().join("history.json"), &bytes).unwrap();
    let mut solution: Value = serde_json::from_str(SOLUTION).unwrap();
    solution["experiments"][0]["history"]["sha256"] = json!(digest(&bytes));
    read(&solution.to_string(), &map)
}

#[test]
fn a_scope_without_covers_still_loads() {
    let dir = tempfile::tempdir().unwrap();
    let workspace = read(SOLUTION, &copy(dir.path()));
    let history = &workspace.view.experiments["seed-grid"].history;
    let Some(HistoryProjection::Available(record)) = history else {
        panic!("{history:?}");
    };
    assert!(record.revision_history.iter().all(|r| r.covers.is_none()));
    let written = serde_json::to_value(history).unwrap();
    for revision in written["detail"]["revision_history"].as_array().unwrap() {
        assert!(revision.get("covers").is_none(), "{revision}");
    }
}

#[test]
fn a_recorded_cover_loads_and_is_written_back() {
    for (word, cover) in [("points", ScopeCover::Points), ("range", ScopeCover::Range)] {
        let workspace = covering(word);
        let history = &workspace.view.experiments["seed-grid"].history;
        let Some(HistoryProjection::Available(record)) = history else {
            panic!("{history:?}");
        };
        assert_eq!(record.revision_history[1].covers, Some(cover));
        let written = serde_json::to_value(history).unwrap();
        assert_eq!(written["detail"]["revision_history"][1]["covers"], word);
    }
}

#[test]
fn another_word_for_what_is_covered_makes_the_history_unavailable() {
    unavailable(&covering("everything"), "unknown variant `everything`");
}
