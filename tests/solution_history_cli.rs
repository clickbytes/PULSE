//! Every read is a new process. No working copy or default appeal to a newer file on replay.
use serde_json::{json, Value};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const DESCRIPTION: &str = include_str!("../docs/examples/experiments/history.solution.json");
const LEGACY: &str = include_str!("../docs/examples/experiments/research.solution.json");
const HISTORY: &[u8] = include_bytes!("../fixtures/seed/history.json");

fn command(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pulse"))
        .current_dir(root)
        .arg("solution")
        .args(args)
        .output()
        .unwrap()
}
fn read(root: &Path, args: &[&str]) -> Value {
    let out = command(root, args);
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn setup(root: &Path) {
    fs::write(root.join("history.solution.json"), DESCRIPTION).unwrap();
    fs::write(root.join("legacy.json"), LEGACY).unwrap();
    let mut map = json!({});
    for (name, csv) in [("seed", "seed.csv"), ("synapse", "synapse.csv")] {
        let source = root.join(name);
        fs::create_dir(&source).unwrap();
        for file in ["manifest.json", csv] {
            fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("fixtures")
                    .join(name)
                    .join(file),
                source.join(file),
            )
            .unwrap();
        }
        map[format!("{name}-data")] = json!({"provider":"folder","path":source});
    }
    fs::write(root.join("seed/history.json"), HISTORY).unwrap();
    fs::write(root.join("map.json"), serde_json::to_vec(&map).unwrap()).unwrap();
}

#[test]
fn declared_run_replays_original_observations_and_reports_lost_history() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    setup(root);
    let load = [
        "history",
        "history.solution.json",
        "--map",
        "map.json",
        "--experiment",
        "seed-grid",
    ];
    let result = read(root, &load);
    let history = &result["history"]["detail"];
    assert_eq!(history["synthetic"], true);
    assert_eq!(history["milestones"].as_array().unwrap().len(), 8);
    assert_eq!(history["revision_history"][0]["scope"], "sampled points");
    assert_eq!(history["runs"].as_array().unwrap().len(), 2);
    assert_eq!(history["relations"].as_array().unwrap().len(), 3);
    let mut selected = load.to_vec();
    selected.extend(["--run", "RUN-041"]);
    let run = read(root, &selected);
    assert_eq!(run["authored"]["run"]["shared_inputs"], "RUN-031");
    assert_eq!(run["authored"]["milestone"]["id"], "R-041");
    assert_eq!(run["authored"]["relations"][0]["source"], "F-057");
    assert_eq!(run["authored"]["relations"][0]["role"], "challenges");
    let values = &run["recomputed"];
    assert_eq!(values["sample"]["identity"], "physics/seed/D-031@1#S013");
    assert!((values["sample"]["value"].as_f64().unwrap() - 0.34).abs() < 1e-8);
    assert_eq!(values["sample"]["exceeds"], true);
    assert_eq!(values["overlap"]["shared"], 9);
    assert_eq!(values["overlap"]["right_only"], 8);
    *selected.last_mut().unwrap() = "RUN-031";
    let coarse = read(root, &selected);
    assert_eq!(coarse["recomputed"]["view"]["coverage"]["samples"], 9);
    assert_eq!(coarse["recomputed"]["view"]["exceedance_count"], 0);
    assert!(coarse["recomputed"]["sample"].is_null());
    read(
        root,
        &[
            "capture",
            "history.solution.json",
            "--map",
            "map.json",
            "--state",
            "saved.json",
            "--keep",
            "--experiment",
            "seed-grid",
            "--view",
            "fine",
            "--sample",
            "S013",
        ],
    );
    // Still parseable, same run and claim aliases, different bytes.
    let mut changed = HISTORY.to_vec();
    changed.push(b' ');
    fs::write(root.join("seed/history.json"), changed).unwrap();
    let current = read(root, &load);
    assert_eq!(current["history"]["status"], "unavailable");
    assert_eq!(current["recomputed"], result["recomputed"]);
    assert!(!command(root, &selected).status.success());
    fs::write(root.join("seed/seed.csv"), "new data").unwrap();
    let replay = [
        "history",
        "saved.json",
        "--replay",
        "--experiment",
        "seed-grid",
        "--run",
        "RUN-041",
    ];
    assert_eq!(read(root, &replay), run);
    // Restore the *live* history, remove the archived copy, then offer a live map.
    fs::write(root.join("seed/history.json"), HISTORY).unwrap();
    let blob = root
        .join("saved.json.files")
        .join(pulse::solution::digest(HISTORY));
    fs::remove_file(&blob).unwrap();
    let mut retry = replay.to_vec();
    retry.extend(["--map", "map.json"]);
    let error = command(root, &retry);
    assert!(!error.status.success());
    assert!(String::from_utf8_lossy(&error.stderr).contains("seed-data unavailable"));
    fs::write(blob, HISTORY).unwrap();
    assert_eq!(read(root, &retry), run);
}

#[test]
fn history_is_opt_in_and_run_selection_is_scoped() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    setup(root);
    let unbound = [
        "history",
        "legacy.json",
        "--map",
        "map.json",
        "--experiment",
        "seed-grid",
    ];
    assert_eq!(read(root, &unbound)["history"]["status"], "not_declared");
    let scoped = [
        "history",
        "history.solution.json",
        "--map",
        "map.json",
        "--experiment",
        "synapse-budget",
    ];
    assert_eq!(read(root, &scoped)["history"]["status"], "not_declared");
    let mut other = scoped.to_vec();
    other.extend(["--run", "RUN-041"]);
    assert!(!command(root, &other).status.success());
    let base = [
        "history",
        "history.solution.json",
        "--map",
        "map.json",
        "--experiment",
        "seed-grid",
    ];
    for invalid in [
        vec!["--run", "F-057"],
        vec!["--run", "R-019"],
        vec!["--run", "RUN-041", "--run", "RUN-031"],
        vec!["--view", "fine"],
        vec!["--sample", "S013"],
    ] {
        let mut args = base.to_vec();
        args.extend(invalid);
        assert!(!command(root, &args).status.success());
    }
    let mut lineage = base.to_vec();
    lineage[0] = "lineage";
    lineage.extend(["--run", "RUN-041"]);
    assert!(!command(root, &lineage).status.success());
}

#[test]
fn a_new_digest_does_not_authorize_an_ambiguous_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    setup(root);
    let mut history: Value = serde_json::from_slice(HISTORY).unwrap();
    history["runs"][1]["id"] = json!("RUN-031");
    let bytes = serde_json::to_vec(&history).unwrap();
    let mut description: Value = serde_json::from_str(DESCRIPTION).unwrap();
    description["experiments"][0]["history"]["sha256"] = json!(pulse::solution::digest(&bytes));
    fs::write(root.join("seed/history.json"), bytes).unwrap();
    fs::write(
        root.join("changed.json"),
        serde_json::to_vec(&description).unwrap(),
    )
    .unwrap();
    let mut args = vec![
        "history",
        "changed.json",
        "--map",
        "map.json",
        "--experiment",
        "seed-grid",
    ];
    let result = read(root, &args);
    assert_eq!(result["history"]["status"], "unavailable");
    assert!(result["history"]["detail"]["reason"]
        .as_str()
        .unwrap()
        .contains("duplicate"));
    assert_eq!(result["recomputed"]["views"][1]["exceedance_count"], 1);
    args.extend(["--run", "RUN-031"]);
    assert!(!command(root, &args).status.success());
}
