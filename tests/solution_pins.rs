use pulse::solution::{
    pins::{PinError, PinMapping, PinSelector, SavedPin},
    Mapping, Workspace,
};
use std::{fs, path::Path, process::Command};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const FILE: &str = "claims/C-0013.md";
const MEASUREMENT: &str = "series/a/latency.samples.json";
const SOLUTION: &str = include_str!("../docs/examples/solution/research.solution.json");

fn measurement_mapping(root: &Path) -> Mapping {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples/solution");
    let mut map: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    for file in [
        "papers/claims/C-0013.md",
        "model/study/claims/C-0013.md",
        "measurements/series/a/latency.samples.json",
    ] {
        let destination = root.join(file);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(source.join(file), destination).unwrap();
    }
    for (repo, local) in &mut map {
        local.path = root.join(repo);
    }
    map
}

fn doc(sample: Option<&str>) -> PinSelector {
    PinSelector::Document {
        key: CLAIM.into(),
        sample: sample.map(str::to_owned),
    }
}

#[test]
fn two_document_revisions_reopen_in_separate_process_and_keep_missing_locator() {
    let directory = tempfile::tempdir().unwrap();
    let map = measurement_mapping(directory.path());
    let original = Workspace::load(SOLUTION.into(), &map).unwrap();
    let first = directory.path().join("first.json");
    original
        .save_selection(&first, true, Some(CLAIM.into()), Some("A-02".into()))
        .unwrap();
    let old = SavedPin::capture_displayed(&first, doc(Some("A-02")), &original).unwrap();
    let path = map["papers"].path.join(FILE);
    let before = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{before}\nLater synthetic body.")).unwrap();
    let later = Workspace::load(SOLUTION.into(), &map).unwrap();
    let second = directory.path().join("second.json");
    later.save(&second, true).unwrap();
    assert_eq!(
        SavedPin::capture_displayed(&first, doc(Some("A-02")), &later).unwrap_err(),
        PinError::SelectionChanged
    );
    let new = SavedPin::capture(&second, doc(Some("A-02")), None).unwrap();
    assert_eq!(old.selector(), new.selector());
    assert_eq!(old.manifest_hash(), new.manifest_hash());
    assert_ne!(old.revision(), new.revision());
    assert_eq!(
        old.reopen(None).unwrap().receipt.sample.as_deref(),
        Some("A-02")
    );
    assert!(new.reopen(None).unwrap().receipt.sample.is_none());

    fs::rename(&second, directory.path().join("moved.json")).unwrap();
    let pin_file = directory.path().join("bookmarks.json");
    fs::write(&pin_file, serde_json::to_vec(&[old, new]).unwrap()).unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "pin_restart_worker", "--ignored", "--nocapture"])
        .env("PULSE_TEST_SAVED_PINS", &pin_file)
        .current_dir(directory.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("read saved bookmarks"));
}

#[test]
#[ignore = "spawned by the restart test"]
fn pin_restart_worker() {
    let path = std::env::var_os("PULSE_TEST_SAVED_PINS").unwrap();
    let [old, new]: [SavedPin; 2] = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert!(!old.reopen(None).unwrap().view.documents[CLAIM]
        .raw
        .contains("Later synthetic body."));
    assert_eq!(new.reopen(None).unwrap_err(), PinError::ReceiptMissing);
    assert_eq!(new.path().file_name().unwrap(), "second.json");
    assert_ne!(old.revision(), new.revision());
    println!("read saved bookmarks");
}

#[test]
fn study_and_sample_report_unavailable_sources_and_reject_receipt_replacement() {
    let directory = tempfile::tempdir().unwrap();
    let map = measurement_mapping(directory.path());
    let workspace = Workspace::load(SOLUTION.into(), &map).unwrap();
    let receipt = directory.path().join("saved.json");
    workspace.save(&receipt, true).unwrap();
    let study = SavedPin::capture(
        &receipt,
        PinSelector::Study {
            study: "latency".into(),
        },
        None,
    )
    .unwrap();
    let sample = SavedPin::capture(&receipt, doc(Some("A-02")), None).unwrap();
    let claim = SavedPin::capture(&receipt, doc(None), None).unwrap();
    assert!(study.reopen(None).is_ok());
    assert_eq!(sample.lab(), "lab-01");
    assert_eq!(
        sample
            .reopen(Some(PinMapping {
                manifest_hash: &"0".repeat(64),
                mapping: &map
            }))
            .unwrap_err(),
        PinError::WrongMapping
    );
    assert!(SavedPin::capture(
        &receipt,
        PinSelector::Study {
            study: "program".into()
        },
        None,
    )
    .is_err());
    let hash = &workspace.receipt.versions["measurements"].files[MEASUREMENT].hash;
    fs::write(
        directory.path().join("saved.json.files").join(hash),
        b"changed",
    )
    .unwrap();
    assert!(
        matches!(sample.reopen(None), Err(PinError::Unavailable { source, .. }) if source == "measurements")
    );
    assert!(
        matches!(study.reopen(None), Err(PinError::Unavailable { source, .. }) if source == "measurements")
    );
    assert!(claim.reopen(None).is_ok());

    let bytes = fs::read(&receipt).unwrap();
    let mut equivalent = bytes.clone();
    equivalent.push(b'\n');
    fs::write(&receipt, equivalent).unwrap();
    assert_eq!(claim.reopen(None).unwrap_err(), PinError::ReceiptChanged);
    fs::write(&receipt, bytes).unwrap();

    let unretained = directory.path().join("unretained.json");
    workspace.save(&unretained, false).unwrap();
    let pin = SavedPin::capture_displayed(&unretained, doc(Some("A-02")), &workspace).unwrap();
    assert!(matches!(
        pin.reopen(None),
        Err(PinError::Unavailable { .. })
    ));
    assert!(pin
        .reopen(Some(PinMapping {
            manifest_hash: pin.manifest_hash(),
            mapping: &map
        }))
        .is_ok());
    fs::write(map["papers"].path.join(FILE), b"replacement").unwrap();
    assert!(matches!(
        pin.reopen(Some(PinMapping { manifest_hash: pin.manifest_hash(), mapping: &map })),
        Err(PinError::Unavailable { source, .. }) if source == "papers"
    ));
}

#[test]
fn experiment_pin_serializes_only_locator_and_identity() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut map: Mapping =
        serde_json::from_str(include_str!("../docs/examples/experiments/local.json")).unwrap();
    for local in map.values_mut() {
        local.path = root.join(&local.path);
    }
    let workspace = Workspace::load(
        include_str!("../docs/examples/experiments/research.solution.json").into(),
        &map,
    )
    .unwrap();
    let directory = tempfile::tempdir().unwrap();
    let receipt = directory.path().join("experiment.json");
    workspace
        .save_experiment_selection(&receipt, true, "seed-grid", "fine", "S013")
        .unwrap();
    let selector = |view: &str| PinSelector::Experiment {
        experiment: "seed-grid".into(),
        view: view.into(),
        sample: "S013".into(),
    };
    assert!(SavedPin::capture(&receipt, selector("coarse"), None).is_err());
    let pin = SavedPin::capture(&receipt, selector("fine"), None).unwrap();
    let serialized = serde_json::to_value(&pin).unwrap();
    let fields = serialized.as_object().unwrap();
    assert_eq!(fields.len(), 8);
    assert!(!fields.contains_key("mapping"));
    assert!(!fields.contains_key("receipt"));
    assert!(!fields.contains_key("input"));
    let restored: SavedPin = serde_json::from_value(serialized.clone()).unwrap();
    assert_eq!(restored, pin);
    let reopened = restored.reopen(None).unwrap();
    assert_eq!(
        reopened.receipt.experiment_selection.unwrap().sample,
        "S013"
    );
    let mut forged = serialized.clone();
    forged["revision"] = "0".repeat(64).into();
    let forged: SavedPin = serde_json::from_value(forged).unwrap();
    assert_eq!(forged.reopen(None).unwrap_err(), PinError::SelectionChanged);
    let mut oversized = serialized;
    oversized["selector"]["sample"] = "s".repeat(9_000).into();
    assert!(serde_json::from_value::<SavedPin>(oversized).is_err());
}
