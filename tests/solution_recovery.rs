use pulse::solution::{digest, Local, Mapping, Provider, Receipt, Workspace};
use std::{fs, path::Path};

const RAW: &str = include_str!("../docs/examples/solution/research.solution.json");
const SERIES: &str = "series/a/latency.samples.json";
const ORIGINAL: &[u8] =
    include_bytes!("../docs/examples/solution/measurements/series/a/latency.samples.json");
const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const QUESTION: &str = "lab-01/latency/papers/questions/Q-0001.md";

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

fn captured(root: &Path) -> (Mapping, std::path::PathBuf) {
    let (mut mapping, _) = measurement(root);
    let papers = root.join("papers");
    for (path, data) in [
        (
            "claims/C-0013.md",
            include_bytes!("../docs/examples/solution/papers/claims/C-0013.md").as_slice(),
        ),
        (
            "questions/Q-0001.md",
            include_bytes!("../docs/examples/solution/papers/questions/Q-0001.md").as_slice(),
        ),
    ] {
        let destination = papers.join(path);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::write(destination, data).unwrap();
    }
    mapping.insert(
        "papers".into(),
        Local {
            provider: Provider::Folder,
            path: papers,
        },
    );
    let receipt = root.join("snapshot");
    Workspace::load(RAW.into(), &mapping)
        .unwrap()
        .save_selection(&receipt, true, Some(CLAIM.into()), Some("A-02".into()))
        .unwrap();
    (mapping, receipt)
}

#[test]
fn receipt_rejects_foreign_or_unbound_keys_and_invalid_samples() {
    let tmp = tempfile::tempdir().unwrap();
    let (mapping, path) = captured(tmp.path());
    let loaded = fs::read(&path).unwrap();
    for key in [
        "foreign/latency/papers/claims/C-0013.md",
        "lab-01/replication/papers/claims/C-0013.md",
        "lab-01/latency/papers/claims/absent.md",
    ] {
        let mut receipt: Receipt = serde_json::from_slice(&loaded).unwrap();
        receipt.selected = Some(key.into());
        fs::write(&path, serde_json::to_vec(&receipt).unwrap()).unwrap();
        assert!(Receipt::read(&path).is_err(), "{key}");
    }
    let mut receipt: Receipt = serde_json::from_slice(&loaded).unwrap();
    receipt.selected = None;
    fs::write(&path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(Receipt::read(&path).is_err());

    receipt.selected = Some(CLAIM.into());
    receipt.sample = Some("uncaptured-sample".into());
    fs::write(&path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(Workspace::reopen(&path, &mapping).is_err());

    receipt.sample = Some("A-02".into());
    receipt.selected = Some(QUESTION.into());
    fs::write(&path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(Workspace::reopen(&path, &mapping).is_err());

    let mut receipt: Receipt = serde_json::from_slice(&loaded).unwrap();
    let version = receipt.versions.get_mut("measurements").unwrap();
    let stamp = version.files.remove(SERIES).unwrap();
    version
        .files
        .insert("series/outside/forged.samples.json".into(), stamp);
    version.revision = format!(
        "sha256:{}",
        digest(&serde_json::to_vec(&version.files).unwrap())
    );
    fs::write(&path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(Receipt::read(&path).is_err());

    let mut receipt: Receipt = serde_json::from_slice(&loaded).unwrap();
    let version = receipt.versions.get_mut("measurements").unwrap();
    version.provider = Provider::Git;
    version.revision = format!("sha1:{}", "a".repeat(40));
    fs::write(&path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(
        Receipt::read(&path).is_err(),
        "Git inventory blob has a folder digest"
    );
}

#[test]
fn retained_damage_stays_visible_when_current_mapping_still_matches() {
    let tmp = tempfile::tempdir().unwrap();
    let (mapping, path) = captured(tmp.path());
    let pinned = Receipt::read(&path).unwrap();
    let hash = &pinned.versions["measurements"].files[SERIES].hash;
    let blob = tmp.path().join("snapshot.files").join(hash);
    let mut damaged = ORIGINAL.to_vec();
    damaged[0] ^= 1;
    fs::write(&blob, damaged).unwrap();
    for absent in [false, true] {
        if absent {
            fs::remove_file(&blob).unwrap();
        }
        let view = Workspace::reopen(&path, &mapping).unwrap();
        assert!(view.view.unavailable.contains_key("measurements"));
        assert!(view.view.documents.contains_key(CLAIM));
        assert!(view.view.series.is_empty());
        assert_eq!(view.receipt.sample.as_deref(), Some("A-02"));
        assert!(view
            .view
            .problems
            .iter()
            .any(|message| message.starts_with("sample unavailable: A-02")));
    }
    fs::write(&blob, ORIGINAL).unwrap();
    let document = &pinned.versions["papers"].files["claims/C-0013.md"];
    let document_blob = tmp.path().join("snapshot.files").join(&document.hash);
    let document_bytes = fs::read(&document_blob).unwrap();
    fs::remove_file(&document_blob).unwrap();
    let partial = Workspace::reopen(&path, &mapping).unwrap();
    assert!(partial.view.unavailable.contains_key("papers"));
    assert!(partial
        .view
        .series
        .contains_key(&format!("measurements/{SERIES}")));
    assert_eq!(partial.receipt.selected.as_deref(), Some(CLAIM));
    assert!(partial
        .view
        .problems
        .iter()
        .any(|message| message == &format!("selection unavailable: {CLAIM}")));
    fs::write(&document_blob, document_bytes).unwrap();
    let mut view = Workspace::reopen(&path, &mapping).unwrap();
    assert_eq!(view.receipt.sample.as_deref(), Some("A-02"));
    view.select(Some(CLAIM.into())).unwrap();
    assert_eq!(view.receipt.sample.as_deref(), Some("A-02"));
    assert!(view.select(Some("unavailable".into())).is_err());
    assert_eq!(view.receipt.sample.as_deref(), Some("A-02"));
    view.select(Some(QUESTION.into())).unwrap();
    assert!(view.receipt.sample.is_none());

    let missing_value = tmp.path().join("missing-value");
    view.save_selection(
        &missing_value,
        true,
        Some(CLAIM.into()),
        Some("A-03".into()),
    )
    .unwrap();
    let restored = Workspace::reopen(&missing_value, &Mapping::new()).unwrap();
    assert_eq!(restored.receipt.sample.as_deref(), Some("A-03"));
    assert_eq!(
        restored.view.series.values().next().unwrap().samples["A-03"],
        None
    );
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
