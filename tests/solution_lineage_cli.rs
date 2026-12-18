use serde_json::Value;
use std::process::Command;

const FILE: &str = "docs/examples/experiments/annotated.solution.json";
const MAP: &str = "docs/examples/experiments/local.json";
fn run(args: &[&str], ok: bool) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .arg("solution")
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        output.status.success(),
        ok,
        "{args:?} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    if ok {
        serde_json::from_slice(&output.stdout).unwrap()
    } else {
        Value::Null
    }
}

#[test]
fn lineage_recomputes_frozen_views_in_a_fresh_process_without_maps() {
    let tmp = tempfile::tempdir().unwrap();
    let receipt = tmp.path().join("record.json");
    let file = receipt.to_str().unwrap();
    run(
        &[
            "capture",
            FILE,
            "--map",
            MAP,
            "--state",
            file,
            "--keep",
            "--experiment",
            "seed-grid",
            "--view",
            "fine",
            "--sample",
            "S013",
        ],
        true,
    );
    let live = run(
        &["lineage", FILE, "--map", MAP, "--experiment", "seed-grid"],
        true,
    );
    let prior = run(
        &["lineage", file, "--replay", "--experiment", "seed-grid"],
        true,
    );
    assert_eq!(live, prior);
    assert_eq!(prior["authored"]["question"]["id"], "Q-grid");
    assert_eq!(prior["views"][0]["exceedance_count"], 0);
    assert_eq!(prior["views"][1]["exceedance_preview"][0], "S013");
    let overlap = run(
        &[
            "lineage",
            file,
            "--replay",
            "--experiment",
            "seed-grid",
            "--view",
            "coarse",
            "--against",
            "fine",
        ],
        true,
    );
    assert_eq!(overlap["shared"], 9);
    assert_eq!(overlap["right_only"], 8);
    assert_eq!(overlap["pin"], live["pin"]);
    let budget = run(
        &[
            "lineage",
            file,
            "--replay",
            "--experiment",
            "synapse-budget",
            "--view",
            "all",
        ],
        true,
    );
    assert_eq!(budget["view"]["exceedance_preview"][0], "S002");
    assert_ne!(budget["pin"]["repo"], live["pin"]["repo"]);
}

#[test]
fn lineage_never_guesses_a_mode_or_missing_view() {
    for extras in [
        vec!["--against", "fine"],
        vec!["--view", "all"],
        vec!["--sample", "S013"],
        vec!["--keep"],
        vec!["--replay"],
        vec!["--view", "fine", "--against", "absent"],
    ] {
        let mut args = vec!["lineage", FILE, "--map", MAP, "--experiment", "seed-grid"];
        args.extend(extras);
        run(&args, false);
    }
}
