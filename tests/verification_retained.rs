use pulse::{
    solution::{digest, Local, Mapping, Provider, Workspace},
    verification::{
        retained::{inspect, InputStatus as Status, Target},
        CheckResult, FrozenSample,
    },
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SOLUTION: &str = include_str!("../docs/examples/solution/research.solution.json");
const EXPERIMENTS: &str = include_str!("../docs/examples/experiments/research.solution.json");
const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const OTHER: &str = "lab-01/replication/model/study/claims/C-0013.md";
const PAPER: &str = "papers/claims/C-0013.md";
const DATA: &str = "measurements/series/a/latency.samples.json";

fn copy(root: &Path, base: &str, paths: &[&str], repositories: &[(&str, &str)]) -> Mapping {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join(base);
    for path in paths {
        let destination = root.join(path);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(fixture.join(path), destination).unwrap();
    }
    repositories
        .iter()
        .map(|(id, path)| {
            (
                (*id).into(),
                Local {
                    provider: Provider::Folder,
                    path: root.join(path),
                },
            )
        })
        .collect()
}

fn load(raw: &str, map: &Mapping) -> Workspace {
    Workspace::load(raw.into(), map).unwrap()
}

#[test]
fn reconstructed_document_uses_finding_target_across_changes_to_both_source_repositories() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let map = copy(
        root,
        "docs/examples/solution",
        &[PAPER, DATA, "model/study/claims/C-0013.md"],
        &[
            ("papers", "papers"),
            ("measurements", "measurements"),
            ("model", "model"),
        ],
    );
    let original = load(SOLUTION, &map);
    let frozen = FrozenSample::from_workspace(&original, CLAIM, "A-04").unwrap();
    let previous = root.join("original.json");
    original
        .save_selection(&previous, true, Some(OTHER.into()), None)
        .unwrap();
    let bytes = fs::read(&previous).unwrap();
    let original_report = inspect(&frozen, &previous).unwrap();
    assert!(
        matches!(original_report.target, Target::Document { ref key, ref sample } if key == CLAIM && sample == "A-04")
    );
    assert_eq!(original_report.primary.status, Status::AvailableExact);
    assert_eq!(original_report.data.status, Status::AvailableExact);
    assert_eq!(original_report.comparison, "upper");
    let observation = original_report.observation.unwrap();
    assert_eq!(observation.value, Some(21.5));
    assert_eq!(observation.threshold, 20.0);
    assert_eq!(observation.unit, "ms");
    assert_eq!(observation.result, CheckResult::AboveThreshold);

    let paper = fs::read(root.join(PAPER)).unwrap();
    let data = fs::read(root.join(DATA)).unwrap();
    fs::write(
        root.join(PAPER),
        [paper.as_slice(), b"\nChanged wording.\n"].concat(),
    )
    .unwrap();
    let later_paper = root.join("paper-edit.json");
    load(SOLUTION, &map).save(&later_paper, true).unwrap();
    let report = inspect(&frozen, &later_paper).unwrap();
    assert_eq!(report.primary.status, Status::Changed);
    assert_eq!(report.data.status, Status::AvailableExact);
    assert!(report.observation.is_none());

    fs::write(root.join(PAPER), &paper).unwrap();
    let mut changed: Value = serde_json::from_slice(&data).unwrap();
    changed["samples"]["A-04"] = json!(2.5);
    fs::write(root.join(DATA), changed.to_string()).unwrap();
    let later_data = root.join("data-edit.json");
    load(SOLUTION, &map).save(&later_data, true).unwrap();
    let report = inspect(&frozen, &later_data).unwrap();
    assert_eq!(report.primary.status, Status::AvailableExact);
    assert_eq!(report.data.status, Status::Changed);
    assert!(report.observation.is_none());
    assert_eq!(
        inspect(&frozen, &previous).unwrap().observation.unwrap(),
        observation
    );

    fs::write(root.join(DATA), &data).unwrap();
    fs::remove_file(root.join("original.json.files").join(digest(&data))).unwrap();
    let missing = inspect(&frozen, &previous).unwrap();
    assert_eq!(missing.primary.status, Status::AvailableExact);
    assert_eq!(missing.data.status, Status::Missing);
    assert!(missing.data.reason.is_some());
    assert!(missing.observation.is_none());
    assert_eq!(fs::read(previous).unwrap(), bytes);
}

#[test]
fn exact_signed_experiment_values_preserve_bundle_view_and_threshold_policy() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let map = copy(
        root,
        "fixtures",
        &[
            "seed/manifest.json",
            "seed/seed.csv",
            "synapse/manifest.json",
            "synapse/synapse.csv",
        ],
        &[("seed-data", "seed"), ("synapse-data", "synapse")],
    );
    let workspace = load(EXPERIMENTS, &map);
    let seed = FrozenSample::from_experiment(&workspace, "seed-grid", "fine", "S013").unwrap();
    let synapse =
        FrozenSample::from_experiment(&workspace, "synapse-budget", "all", "S013").unwrap();
    let receipt = root.join("experiment.json");
    workspace
        .save_experiment_selection(&receipt, true, "seed-grid", "fine", "S013")
        .unwrap();
    let result = inspect(&synapse, &receipt).unwrap();
    assert!(
        matches!(result.target, Target::Experiment { ref id, ref view, ref sample, ref identity, .. }
        if id == "synapse-budget" && view == "all" && sample == "S013" && identity.contains("/synapse/"))
    );
    assert_eq!(result.comparison, "upper");
    assert_eq!(result.observation.as_ref().unwrap().unit, "ms");
    assert_eq!(result.observation.as_ref().unwrap().value, Some(-1.0));
    assert_eq!(
        result.observation.as_ref().unwrap().result,
        CheckResult::AtOrBelowThreshold
    );
    let seed_report = inspect(&seed, &receipt).unwrap();
    assert_eq!(seed_report.comparison, "absolute");
    assert!((seed_report.observation.unwrap().value.unwrap() - 0.34).abs() < 1e-8);

    let bytes = fs::read(root.join("seed/seed.csv")).unwrap();
    fs::remove_file(root.join("experiment.json.files").join(digest(&bytes))).unwrap();
    assert!(inspect(&synapse, &receipt).unwrap().observation.is_some());
    let missing = inspect(&seed, &receipt).unwrap();
    assert_eq!(missing.data.status, Status::Missing);
    assert_eq!(missing.primary.status, Status::Missing);
    assert!(missing.observation.is_none());

    let manifest = root.join("not-retained.json");
    workspace.save(&manifest, false).unwrap();
    assert!(inspect(&synapse, &manifest)
        .unwrap_err()
        .0
        .contains("requires a retained receipt"));
    let different = root.join("different.json");
    load(&format!("{EXPERIMENTS}\n"), &map)
        .save(&different, true)
        .unwrap();
    assert!(inspect(&synapse, &different)
        .unwrap_err()
        .0
        .contains("different solution manifest revision"));
    let mut raw: Value = serde_json::from_str(EXPERIMENTS).unwrap();
    raw["solutionId"] = json!("another-solution");
    let other = root.join("other-solution.json");
    load(&raw.to_string(), &map).save(&other, true).unwrap();
    assert!(inspect(&synapse, &other)
        .unwrap_err()
        .0
        .contains("different solution scope"));
}
