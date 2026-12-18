use pulse::solution::digest;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const SOLUTION: &str = include_str!("../docs/examples/experiments/research.solution.json");
const SEED: &[u8] = include_bytes!("../fixtures/seed/seed.csv");
const SEED_CONTRACT: &[u8] = include_bytes!("../fixtures/seed/manifest.json");

struct Demo {
    manifest: PathBuf,
    map: PathBuf,
    seed: PathBuf,
}

fn demo(root: &Path) -> Demo {
    let seed = root.join("seed");
    let synapse = root.join("synapse");
    for source in [&seed, &synapse] {
        fs::create_dir(source).unwrap();
    }
    fs::write(seed.join("seed.csv"), SEED).unwrap();
    fs::write(seed.join("manifest.json"), SEED_CONTRACT).unwrap();
    fs::write(
        synapse.join("synapse.csv"),
        include_bytes!("../fixtures/synapse/synapse.csv"),
    )
    .unwrap();
    fs::write(
        synapse.join("manifest.json"),
        include_bytes!("../fixtures/synapse/manifest.json"),
    )
    .unwrap();
    let manifest = root.join("solution.json");
    fs::write(&manifest, SOLUTION).unwrap();
    let map = root.join("local.json");
    fs::write(
        &map,
        json!({
            "seed-data":{"provider":"folder","path":seed},
            "synapse-data":{"provider":"folder","path":synapse}
        })
        .to_string(),
    )
    .unwrap();
    Demo {
        manifest,
        map,
        seed,
    }
}

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pulse"))
        .arg("solution")
        .args(args)
        .output()
        .unwrap()
}

fn success(args: &[&str]) -> Value {
    let output = cli(args);
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn failure(args: &[&str], message: &str) {
    let output = cli(args);
    assert!(!output.status.success(), "{args:?} unexpectedly passed");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains(message), "expected {message:?}: {error}");
}

impl Demo {
    fn capture(&self, out: &Path, experiment: &str, view: &str, keep: bool) -> Value {
        let mut args = vec![
            "capture",
            self.manifest.to_str().unwrap(),
            "--map",
            self.map.to_str().unwrap(),
            "--experiment",
            experiment,
            "--view",
            view,
            "--sample",
            "S013",
            "--state",
            out.to_str().unwrap(),
        ];
        if keep {
            args.push("--keep");
        }
        success(&args)
    }

    fn move_anomaly(&self) {
        let csv = std::str::from_utf8(SEED)
            .unwrap()
            .lines()
            .map(|line| {
                let columns: Vec<_> = line.split(',').collect();
                let observed = match columns[0] {
                    "S013" => 0.0125_f64.exp(),
                    "S003" => (-0.0125_f64).exp() * 1.0034,
                    _ => return line.to_owned(),
                };
                format!("{},{},{observed},{}", columns[0], columns[1], columns[3])
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let mut contract: Value = serde_json::from_slice(SEED_CONTRACT).unwrap();
        contract["dataset"]["sha256"] = json!(digest(csv.as_bytes()));
        contract["dataset"]["revision"] = json!(2);
        fs::write(self.seed.join("seed.csv"), csv).unwrap();
        fs::write(self.seed.join("manifest.json"), contract.to_string()).unwrap();
    }
}

#[test]
fn selected_seed_anomaly_reopens_exactly_after_the_latest_anomaly_moves() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let kept = tmp.path().join("seed-kept");
    let plain = tmp.path().join("seed-plain");
    let synapse = tmp.path().join("synapse-kept");
    let captured = demo.capture(&kept, "seed-grid", "fine", true);
    let without_copy = demo.capture(&plain, "seed-grid", "fine", false);
    let other = demo.capture(&synapse, "synapse-budget", "all", true);
    let selected = &captured["experiment_selection"];
    assert_eq!(selected, &without_copy["experiment_selection"]);
    assert_eq!(selected["identity"], "physics/seed/D-031@1#S013");
    assert_eq!(selected["experiment"], "seed-grid");
    assert_eq!(selected["node"], "seed");
    assert_eq!(selected["view"], "fine");
    assert_eq!(selected["sample"], "S013");
    assert_eq!(selected["claim"], json!({"alias":"C-017","revision":2}));
    assert_eq!(selected["dataset"], json!({"alias":"D-031","revision":1}));
    assert_eq!(selected["manifest_hash"], digest(SEED_CONTRACT));
    assert_eq!(selected["dataset_hash"], digest(SEED));
    assert_eq!(selected["dataset_sha256"], digest(SEED));
    assert_eq!(selected["method"], "exp-v1");
    assert_eq!(
        selected["source_revision"],
        captured["versions"]["seed-data"]["revision"]
    );
    assert!(captured["selected"].is_null() && captured["sample"].is_null());
    assert_eq!(
        other["experiment_selection"]["identity"],
        "systems/synapse/D-031@1#S013"
    );

    demo.move_anomaly();
    let latest = success(&[
        "inspect",
        demo.manifest.to_str().unwrap(),
        "--map",
        demo.map.to_str().unwrap(),
    ]);
    let evaluation = &latest["view"]["experiments"]["seed-grid"]["evaluation"];
    assert_eq!(evaluation["dataset"]["revision"], 2);
    assert_eq!(evaluation["views"]["fine"]["exceedances"], json!([3]));
    assert!(!evaluation["samples"]["S013"]["exceeds"].as_bool().unwrap());
    assert!(evaluation["samples"]["S003"]["exceeds"].as_bool().unwrap());
    assert_ne!(
        selected["source_revision"],
        latest["receipt"]["versions"]["seed-data"]["revision"]
    );

    let replayed = success(&["reopen", kept.to_str().unwrap()]);
    assert_eq!(replayed["receipt"], captured);
    assert_eq!(
        replayed["view"]["experiments"]["seed-grid"]["evaluation"]["views"]["fine"]["exceedances"],
        json!([13])
    );
    let observation = &replayed["experiment_selection"];
    assert_eq!(observation["status"], "available");
    assert_eq!(observation["input"]["s"], 0.0125);
    assert!((observation["value"].as_f64().unwrap() - 0.34).abs() < 1e-10);
    assert_eq!(observation["exceeds"], true);
    let other = success(&["reopen", synapse.to_str().unwrap()]);
    assert_eq!(other["experiment_selection"]["value"], -1.0);
    assert_eq!(other["experiment_selection"]["exceeds"], false);

    let no_copy = success(&[
        "reopen",
        plain.to_str().unwrap(),
        "--map",
        demo.map.to_str().unwrap(),
    ]);
    assert_eq!(no_copy["receipt"], without_copy);
    assert_eq!(no_copy["experiment_selection"]["status"], "unavailable");
    assert_eq!(
        no_copy["experiment_selection"]["reason"],
        "version mismatch"
    );

    fs::write(demo.seed.join("seed.csv"), SEED).unwrap();
    fs::write(demo.seed.join("manifest.json"), SEED_CONTRACT).unwrap();
    let blob = tmp.path().join("seed-kept.files").join(digest(SEED));
    fs::remove_file(blob).unwrap();
    let missing = success(&[
        "reopen",
        kept.to_str().unwrap(),
        "--map",
        demo.map.to_str().unwrap(),
    ]);
    assert_eq!(missing["receipt"], captured);
    assert_eq!(missing["experiment_selection"]["status"], "unavailable");
    assert!(missing["experiment_selection"].get("value").is_none());
}

#[test]
fn invalid_sample_and_conflicting_selection_flags_fail_before_publication() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let manifest = demo.manifest.to_str().unwrap();
    let map = demo.map.to_str().unwrap();
    let out = tmp.path().join("invalid");
    for (flags, reason) in [
        (
            vec![
                "--experiment",
                "seed-grid",
                "--view",
                "coarse",
                "--sample",
                "S013",
            ],
            "absent from view",
        ),
        (
            vec![
                "--experiment",
                "seed-grid",
                "--view",
                "unknown",
                "--sample",
                "S013",
            ],
            "unknown experiment view",
        ),
        (
            vec![
                "--experiment",
                "seed-grid",
                "--view",
                "fine",
                "--sample",
                "S999",
            ],
            "unknown experiment sample",
        ),
        (
            vec!["--experiment", "seed-grid", "--sample", "S013"],
            "requires --experiment, --view and --sample",
        ),
        (
            vec!["--view", "fine", "--sample", "S013"],
            "requires --experiment, --view and --sample",
        ),
        (
            vec![
                "--experiment",
                "seed-grid",
                "--view",
                "fine",
                "--sample",
                "S013",
                "--select",
                "other",
            ],
            "without --select",
        ),
    ] {
        let mut command = vec![
            "capture",
            manifest,
            "--map",
            map,
            "--state",
            out.to_str().unwrap(),
            "--keep",
        ];
        command.extend(flags);
        failure(&command, reason);
        assert!(!out.exists());
        assert!(!tmp.path().join("invalid.files").exists());
    }
    failure(
        &["inspect", manifest, "--map", map, "--view", "fine"],
        "capture options",
    );
    failure(
        &["inspect", manifest, "--map", map, "--sample", "S013"],
        "capture options",
    );
}

#[test]
fn receipt_rejects_mismatched_metadata_and_keeps_unmapped_git_pins_explicit() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let path = tmp.path().join("pin");
    let mut captured = demo.capture(&path, "seed-grid", "fine", false);
    let modified = tmp.path().join("modified");
    let name = modified.to_str().unwrap();
    for (field, value, reason) in [
        (
            "claim",
            json!({"alias":"C-017","revision":99}),
            "metadata differs",
        ),
        ("node", json!("synapse"), "invalid pinned"),
        ("view", json!("coarse"), "absent from view"),
        ("dataset_hash", json!("bad"), "invalid pinned"),
    ] {
        let mut broken = captured.clone();
        broken["experiment_selection"][field] = value;
        fs::write(&modified, broken.to_string()).unwrap();
        failure(
            &["reopen", name, "--map", demo.map.to_str().unwrap()],
            reason,
        );
    }
    let mut mixed = captured.clone();
    mixed["selected"] = json!("legacy/document");
    fs::write(&modified, mixed.to_string()).unwrap();
    failure(&["reopen", name], "mutually exclusive");

    // Turn the portable inventory into a structurally valid but unavailable Git pin.
    // Git blob stamps and CSV content hashes occupy different identity domains.
    let revision = format!("sha1:{}", "a".repeat(40));
    let bundle_blob = format!("sha1:{}", "b".repeat(40));
    let csv_blob = format!("sha1:{}", "c".repeat(40));
    let version = &mut captured["versions"]["seed-data"];
    version["provider"] = json!("git");
    version["revision"] = json!(revision);
    version["files"]["manifest.json"]["hash"] = json!(bundle_blob);
    version["files"]["seed.csv"]["hash"] = json!(csv_blob);
    let selection = &mut captured["experiment_selection"];
    selection["source_revision"] = json!(revision);
    selection["manifest_hash"] = json!(bundle_blob);
    selection["dataset_hash"] = json!(csv_blob);
    assert_eq!(selection["dataset_sha256"], digest(SEED));
    fs::write(&modified, captured.to_string()).unwrap();
    let replay = success(&["reopen", name]);
    assert_eq!(replay["receipt"], captured);
    assert_eq!(replay["experiment_selection"]["status"], "unavailable");
    assert_eq!(replay["experiment_selection"]["reason"], "unmapped");
}
