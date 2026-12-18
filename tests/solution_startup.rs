use pulse::solution::{
    startup::{Registration, StartupStatus},
    Impact, Mapping, Provider, Workspace,
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const RAW: &str = r#"{
    "formatVersion":1,"framework":"research-boilerplate",
    "labId":"lab","solutionId":"notes","entry":"group",
    "repositories":[{"id":"a","name":"First"},{"id":"b","name":"Second"}],
    "nodes":[
        {"id":"group","name":"Group","kind":"group","children":["first","second"]},
        {"id":"first","name":"First","kind":"research","bindings":[{"repo":"a","role":"main","root":"."}]},
        {"id":"second","name":"Second","kind":"research","bindings":[{"repo":"b","role":"main","root":"."}]}
    ]
}"#;

fn fixture(root: &Path) -> (PathBuf, Mapping, Workspace) {
    for subdir in ["a", "b"] {
        let path = root.join(subdir);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("note.md"), format!("{subdir} original")).unwrap();
    }
    let path = root.join("research.solution.json");
    fs::write(&path, RAW).unwrap();
    let mapping: Mapping = serde_json::from_value(json!({
        "a":{"provider":"folder","path":root.join("a")},
        "b":{"provider":"folder","path":root.join("b")}
    }))
    .unwrap();
    let w = Workspace::load(RAW.into(), &mapping).unwrap();
    (path, mapping, w)
}

#[test]
fn identical_manifests_at_two_locations_keep_separate_check_open_and_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let first = tmp.path().join("first");
    let second = tmp.path().join("second");
    let (a, map, wa) = fixture(&first);
    let (b, _, wb) = fixture(&second);
    let approved = Registration::approve(&a, &wa, None).unwrap();
    assert_eq!(approved.locator(), a);
    assert_eq!(approved.path(), a.canonicalize().unwrap());
    assert_eq!(approved.check().unwrap().status, StartupStatus::First);
    let receipt_a = first.join("confirmed.json");
    let receipt_b = second.join("confirmed.json");
    wa.save(&receipt_a, true).unwrap();
    wb.save(&receipt_b, true).unwrap();
    assert!(approved.with_baseline(&wb, &receipt_b).is_err());
    let left = approved.with_baseline(&wa, &receipt_a).unwrap();
    let right = Registration::approve(&b, &wb, Some(&receipt_b)).unwrap();
    assert!(!left.matches(&b, &wb));
    assert!(left.matches(&a, &wa));
    assert_eq!(left.manifest_hash(), right.manifest_hash());
    assert_eq!(left.lab(), right.lab());
    assert_eq!(left.solution(), right.solution());
    assert_ne!(left, right);
    assert_eq!(
        left.baseline_path(),
        Some(receipt_a.canonicalize().unwrap().as_path())
    );
    assert!(left.baseline_hash().is_some());
    let restored: Registration =
        serde_json::from_slice(&serde_json::to_vec(&left).unwrap()).unwrap();
    assert_eq!(restored, left);
    assert_eq!(right.check().unwrap().status, StartupStatus::Unchanged);

    fs::write(first.join("a/note.md"), "edited after confirmed visit").unwrap();
    for _ in 0..2 {
        let current = restored.check().unwrap();
        assert_eq!(current.status, StartupStatus::Changed);
        assert_eq!(current.changes.unwrap().affected, ["first"]);
        assert_eq!(right.check().unwrap().status, StartupStatus::Unchanged);
    }
    let opened = left.open().unwrap();
    assert!(left.matches(&a, &opened));
    assert_eq!(
        opened.view.documents["lab/first/a/note.md"].raw,
        "edited after confirmed visit"
    );
    assert_eq!(
        left.compare(&opened).unwrap().unwrap().files["a"],
        ["note.md"]
    );
    assert_eq!(
        left.open_baseline().unwrap().view.documents["lab/first/a/note.md"].raw,
        "a original"
    );
    assert!(approved.compare(&opened).unwrap().is_none());
    let displayed = Workspace::load(RAW.into(), &map).unwrap();
    let new_baseline = first.join("confirmed-again.json");
    displayed.save(&new_baseline, false).unwrap();
    let again = left.with_baseline(&displayed, &new_baseline).unwrap();
    assert_eq!(again.check().unwrap().status, StartupStatus::Unchanged);
    assert_eq!(left.check().unwrap().status, StartupStatus::Changed);
}

#[test]
fn unavailable_inventory_never_reports_all_old_paths_as_deleted() {
    let tmp = tempfile::tempdir().unwrap();
    let (manifest, _, w) = fixture(tmp.path());
    let receipt = tmp.path().join("baseline.json");
    w.save(&receipt, true).unwrap();
    let entry = Registration::approve(&manifest, &w, Some(&receipt)).unwrap();
    fs::rename(tmp.path().join("a"), tmp.path().join("offline")).unwrap();
    fs::remove_file(tmp.path().join("b/note.md")).unwrap();
    let current = entry.check().unwrap();
    assert_eq!(current.status, StartupStatus::Partial);
    assert!(current.unavailable.contains_key("a"));
    let changes = current.changes.unwrap();
    assert_eq!(
        changes.reasons["first"],
        [Impact::Availability {
            repo: "a".into(),
            available: false
        }]
    );
    assert!(changes.files["a"].is_empty());
    assert_eq!(changes.files["b"], ["note.md"]);
    assert_eq!(current.revisions["a"].current, None);
    assert!(entry.open().is_err());
    assert!(entry.open_baseline().unwrap().view.unavailable.is_empty());
    fs::rename(tmp.path().join("b"), tmp.path().join("offline-too")).unwrap();
    assert_eq!(entry.check().unwrap().status, StartupStatus::Unavailable);
}

#[test]
fn changed_manifest_and_replaced_baseline_are_independent_failures() {
    let tmp = tempfile::tempdir().unwrap();
    let (manifest, _, w) = fixture(tmp.path());
    let receipt = tmp.path().join("baseline.json");
    w.save(&receipt, true).unwrap();
    let entry = Registration::approve(&manifest, &w, Some(&receipt)).unwrap();
    fs::write(&manifest, format!("{RAW}\n")).unwrap();
    assert!(entry.check().unwrap_err().0.contains("manifest changed"));
    assert!(entry.open().unwrap_err().0.contains("manifest changed"));
    assert!(entry
        .with_baseline(&w, &receipt)
        .unwrap_err()
        .0
        .contains("manifest changed"));
    assert!(entry.open_baseline().is_ok());

    fs::write(&manifest, RAW).unwrap();
    let bytes = fs::read(&receipt).unwrap();
    let mut modified = bytes.clone();
    modified.push(b'\n');
    fs::write(&receipt, modified).unwrap();
    assert!(entry
        .check()
        .unwrap_err()
        .0
        .contains("receipt bytes changed"));
    assert!(entry
        .compare(&w)
        .unwrap_err()
        .0
        .contains("receipt bytes changed"));
    assert!(entry
        .open_baseline()
        .unwrap_err()
        .0
        .contains("receipt bytes changed"));
    assert!(entry.open().is_ok());
    fs::remove_file(&receipt).unwrap();
    assert!(entry
        .check()
        .unwrap_err()
        .0
        .contains("confirmed visit unavailable"));
}

#[test]
fn retargeted_or_mismatched_registered_roots_are_never_read() {
    let tmp = tempfile::tempdir().unwrap();
    let (manifest, _, w) = fixture(tmp.path());
    let entry = Registration::approve(&manifest, &w, None).unwrap();
    let other = tmp.path().join("not-approved");
    fs::create_dir(&other).unwrap();
    fs::write(
        other.join("private.md"),
        "This location must never enter the inventory",
    )
    .unwrap();
    let mut serialized: Value = serde_json::to_value(entry).unwrap();
    serialized["mapping"]["a"]["path"] = serde_json::to_value(&other).unwrap();
    let drifted: Registration = serde_json::from_value(serialized).unwrap();
    let checked = drifted.check().unwrap();
    assert_eq!(checked.status, StartupStatus::Partial);
    assert!(checked.unavailable["a"].contains("redirected"));
    assert!(checked.revisions["a"].current.is_none());
    assert!(!format!("{checked:?}").contains("private.md"));
    assert!(drifted.open().is_err());
    let mut matching_text = drifted.mapping().clone();
    matching_text.get_mut("a").unwrap().path = other;
    let retargeted = Workspace::load(RAW.into(), &matching_text).unwrap();
    assert!(!drifted.matches(&manifest, &retargeted));
}

#[test]
fn local_git_is_approved_but_external_administrative_storage_requires_manual_open() {
    let tmp = tempfile::tempdir().unwrap();
    let (manifest, mut map, _) = fixture(tmp.path());
    let root = tmp.path().join("a");
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    git(&["init", "--quiet"]);
    git(&["add", "note.md"]);
    git(&[
        "-c",
        "user.name=Startup fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "--quiet",
        "-m",
        "fixture",
    ]);
    map.get_mut("a").unwrap().provider = Provider::Git;
    let workspace = Workspace::load(RAW.into(), &map).unwrap();
    let entry = Registration::approve(&manifest, &workspace, None).unwrap();
    assert_eq!(entry.check().unwrap().status, StartupStatus::First);

    let alternates = root.join(".git/objects/info/alternates");
    fs::create_dir_all(alternates.parent().unwrap()).unwrap();
    fs::write(
        &alternates,
        tmp.path()
            .join("objects-outside-approved-root")
            .display()
            .to_string(),
    )
    .unwrap();
    let checked = entry.check().unwrap();
    assert_eq!(checked.status, StartupStatus::Partial);
    assert!(checked.unavailable["a"].contains("alternate"));
    assert!(checked.revisions["a"].current.is_none());
    fs::remove_file(alternates).unwrap();

    let external = tmp.path().join("external-git");
    fs::rename(root.join(".git"), &external).unwrap();
    fs::write(
        root.join(".git"),
        format!("gitdir: {}\n", external.display()),
    )
    .unwrap();
    let checked = entry.check().unwrap();
    assert_eq!(checked.status, StartupStatus::Partial);
    assert!(checked.unavailable["a"].contains("administrative directory"));
    assert!(entry.open().is_err());
}
