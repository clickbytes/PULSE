use pulse::solution::{Local, Mapping, Provider, Workspace};
use std::{fs, path::Path};

const RAW: &str = include_str!("../docs/examples/solution/research.solution.json");
const SERIES: &str = "series/a/latency.samples.json";
const ORIGINAL: &[u8] =
    include_bytes!("../docs/examples/solution/measurements/series/a/latency.samples.json");

fn measurement(root: &Path) -> (Mapping, std::path::PathBuf) {
    let base = root.join("source");
    let series = base.join(SERIES);
    fs::create_dir_all(series.parent().unwrap()).unwrap();
    fs::write(&series, ORIGINAL).unwrap();
    let mapping = Mapping::from([(
        "measurements".into(),
        Local {
            provider: Provider::Folder,
            path: base,
        },
    )]);
    (mapping, series)
}

#[test]
fn failed_copy_leaves_no_publication_and_retry_copies_only_captured_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let (mapping, series) = measurement(root);
    let workspace = Workspace::load(RAW.into(), &mapping).unwrap();
    let hash = &workspace.receipt.versions["measurements"].files[SERIES].hash;
    let receipt = root.join("saved");
    let archive = root.join("saved.files");

    let mut changed = ORIGINAL.to_vec();
    changed[0] = b'[';
    fs::write(&series, changed).unwrap();
    assert!(workspace
        .save(&receipt, true)
        .unwrap_err()
        .0
        .contains("digest mismatch"));
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);

    fs::write(&series, ORIGINAL).unwrap();
    fs::write(series.with_file_name("new.md"), "appeared after capture").unwrap();
    workspace.save(&receipt, true).unwrap();
    assert_eq!(fs::read_dir(&archive).unwrap().count(), 1);
    assert_eq!(fs::read(archive.join(hash)).unwrap(), ORIGINAL);
    let receipt_bytes = fs::read(&receipt).unwrap();
    assert!(workspace.save(&receipt, true).is_err());
    assert_eq!(fs::read(&receipt).unwrap(), receipt_bytes);
}

#[test]
fn interrupted_or_incomplete_restore_preserves_identity_and_reports_unavailable() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let (mapping, series) = measurement(root);
    let workspace = Workspace::load(RAW.into(), &mapping).unwrap();
    let version = &workspace.receipt.versions["measurements"];
    let hash = &version.files[SERIES].hash;
    let backup = root.join("backup");
    workspace.save(&backup, true).unwrap();

    let restore = root.join("restored");
    let partial = root.join("restored.files");
    fs::create_dir(&partial).unwrap();
    fs::write(partial.join(hash), "interrupted copy").unwrap();
    assert!(Workspace::reopen(&restore, &mapping).is_err());
    assert!(workspace.save(&restore, true).is_err());
    assert_eq!(fs::read(partial.join(hash)).unwrap(), b"interrupted copy");
    assert!(!restore.exists());

    let retry = root.join("retry");
    workspace.save(&retry, true).unwrap();
    assert!(!Workspace::reopen(&retry, &Mapping::new())
        .unwrap()
        .view
        .unavailable
        .contains_key("measurements"));

    fs::copy(&backup, &restore).unwrap();
    fs::write(&series, b"newer bytes").unwrap();
    for file_missing in [false, true] {
        if file_missing {
            fs::remove_file(partial.join(hash)).unwrap();
        }
        let reopened = Workspace::reopen(&restore, &mapping).unwrap();
        assert_eq!(&reopened.receipt.versions["measurements"], version);
        assert!(reopened.view.unavailable.contains_key("measurements"));
        assert!(reopened.view.series.is_empty());
    }

    fs::copy(root.join("backup.files").join(hash), partial.join(hash)).unwrap();
    let reopened = Workspace::reopen(&restore, &mapping).unwrap();
    assert_eq!(&reopened.receipt.versions["measurements"], version);
    assert!(!reopened.view.unavailable.contains_key("measurements"));
    assert_eq!(
        reopened.view.series.values().next().unwrap().samples["A-02"],
        Some(18.4)
    );
}

#[test]
fn concurrent_captures_publish_one_complete_receipt() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let (mapping, _) = measurement(root);
    let workspace = Workspace::load(RAW.into(), &mapping).unwrap();
    let destination = root.join("shared");
    let gate = std::sync::Barrier::new(2);
    let save = || {
        gate.wait();
        workspace.save(&destination, true)
    };
    let (first, second) = std::thread::scope(|scope| {
        let first = scope.spawn(save);
        let second = save();
        (first.join().unwrap(), second)
    });
    assert_ne!(first.is_ok(), second.is_ok());
    let reopened = Workspace::reopen(&destination, &Mapping::new()).unwrap();
    assert!(!reopened.view.unavailable.contains_key("measurements"));
    assert_eq!(fs::read_dir(root).unwrap().count(), 3);
}

#[test]
fn retained_capture_reopens_on_default_temp_and_workspace_volumes() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = workspace.join("target");
    let workspace_volume = if target.is_dir() { &target } else { workspace };
    for temp in [
        tempfile::tempdir().unwrap(),
        tempfile::tempdir_in(workspace_volume).unwrap(),
    ] {
        let root = temp.path();
        let (mapping, series) = measurement(root);
        let workspace = Workspace::load(RAW.into(), &mapping).unwrap();
        let saved = root.join("snapshot");
        workspace.save(&saved, true).unwrap();
        fs::remove_file(series).unwrap();
        let reopened = Workspace::reopen(&saved, &Mapping::new()).unwrap();
        assert_eq!(
            reopened.view.series.values().next().unwrap().samples["A-02"],
            Some(18.4)
        );
    }
}
