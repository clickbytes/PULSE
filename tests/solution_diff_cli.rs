use pulse::solution::{cli, Mapping, Workspace};
use std::fs;

const FILE: &str = "docs/examples/solution/research.solution.json";
const MAP: &str = "docs/examples/solution/local.json";
const KEY: &str = "lab-01/latency/papers/claims/C-0013.md";
#[test]
fn diff_uses_only_authorized_prior_mappings_and_reports_both_sources() {
    let dir = tempfile::tempdir().unwrap();
    let raw = fs::read_to_string(FILE).unwrap();
    let map: Mapping = serde_json::from_slice(&fs::read(MAP).unwrap()).unwrap();
    let old = Workspace::load(raw.clone(), &map).unwrap();
    let prior = dir.path().join("before.json");
    old.save(&prior, false).unwrap();
    let changed = dir.path().join("new.json");
    fs::write(&changed, raw.replace("Opóźnienia", "Latency")).unwrap();
    let mut args = [
        "diff",
        changed.to_str().unwrap(),
        "--map",
        MAP,
        "--state",
        prior.to_str().unwrap(),
        "--select",
        KEY,
        "--sample",
        "A-02",
    ]
    .map(str::to_owned)
    .to_vec();
    let incomplete = cli(&args).unwrap();
    assert_eq!(incomplete["before"]["state"]["status"], "unavailable");
    assert!(incomplete["markdown"].is_null());
    args.extend(["--prior-map".into(), MAP.into()]);
    let result = cli(&args).unwrap();
    assert_eq!(result["markdown"]["changed"], false);
    assert_eq!(result["sample_comparison"], "comparable");
    assert_eq!(result["before"]["manifest_hash"], old.receipt.manifest_hash);
    assert_ne!(result["after"]["manifest_hash"], old.receipt.manifest_hash);
    assert_eq!(
        result["before"]["state"]["measurement"]["sample"]["value"],
        18.4
    );
}
#[test]
fn ambiguous_or_unrelated_options_never_publish_an_accidental_capture() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("unexpected");
    for extra in [
        vec!["--state", path.to_str().unwrap()],
        vec!["--map", MAP],
        vec!["--offset", "1"],
        vec!["--keep", "--keep"],
        vec!["--journal", "unused"],
    ] {
        let mut args = vec![
            "capture",
            FILE,
            "--map",
            MAP,
            "--state",
            path.to_str().unwrap(),
        ];
        args.extend(extra);
        assert!(cli(&args.into_iter().map(str::to_owned).collect::<Vec<_>>()).is_err());
        assert!(!path.exists());
        assert!(!temp.path().join("unexpected.files").exists());
    }
}
