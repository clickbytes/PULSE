use pulse::solution::{
    startup::{Registration, StartupStatus},
    Local, Mapping, Provider, Workspace,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const RAW: &str = r#"{
    "formatVersion":1,"framework":"research-boilerplate",
    "labId":"review","solutionId":"same","entry":"study",
    "repositories":[{"id":"notes","name":"Notes"}],
    "nodes":[{"id":"study","kind":"research","name":"Study","bindings":[
        {"repo":"notes","role":"main","root":"."}
    ]}]
}"#;
const KEY: &str = "review/study/notes/note.md";

fn fixture(root: &Path, text: &str) -> PathBuf {
    let source = root.join("notes");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("note.md"), text).unwrap();
    let manifest = root.join("solution.json");
    fs::write(&manifest, RAW).unwrap();
    manifest
}

fn workspace(root: &Path) -> Workspace {
    let map = Mapping::from([(
        "notes".into(),
        Local {
            provider: Provider::Folder,
            path: root.to_owned(),
        },
    )]);
    Workspace::load(RAW.into(), &map).unwrap()
}

#[path = "support/startup_alias.rs"]
mod startup_alias;
use startup_alias::Alias;

#[test]
fn approved_open_rechecks_manifest_alias_even_with_identical_manifest_bytes() {
    let temp = tempfile::tempdir().unwrap();
    let left = temp.path().join("left");
    let right = temp.path().join("right");
    let left_file = fixture(&left, "left data");
    let right_file = fixture(&right, "right data");
    let alias = Alias::new(temp.path().join("origin"), &left);
    let locator = alias.0.join("solution.json");
    let shown = workspace(&alias.0.join("notes"));
    let approved = Registration::approve(&locator, &shown, None).unwrap();
    assert_eq!(approved.path(), left_file.canonicalize().unwrap());
    assert_eq!(
        approved.open().unwrap().view.documents[KEY].raw,
        "left data"
    );
    alias.retarget(&right);
    assert_eq!(fs::read(&locator).unwrap(), fs::read(&right_file).unwrap());
    assert_eq!(
        fs::read(&left_file).unwrap(),
        fs::read(&right_file).unwrap()
    );
    assert!(!approved.matches(&locator, &shown));
    for error in [approved.check().unwrap_err(), approved.open().unwrap_err()] {
        assert!(error
            .to_string()
            .contains("manifest locator was redirected"));
    }
    assert_eq!(
        workspace(&alias.0.join("notes")).view.documents[KEY].raw,
        "right data"
    );
}

#[test]
fn retargeted_source_alias_reports_no_new_paths_and_retained_baseline_still_opens() {
    let temp = tempfile::tempdir().unwrap();
    let left = temp.path().join("left");
    let right = temp.path().join("right");
    let manifest = fixture(&left, "old revision");
    fixture(&right, "different source");
    fs::write(right.join("notes/only-right.md"), "other scoped input").unwrap();
    let alias = Alias::new(temp.path().join("source"), &left.join("notes"));
    let shown = workspace(&alias.0);
    let baseline = temp.path().join("baseline.json");
    shown.save(&baseline, true).unwrap();
    let approved = Registration::approve(&manifest, &shown, Some(&baseline)).unwrap();
    assert_eq!(approved.check().unwrap().status, StartupStatus::Unchanged);
    alias.retarget(&right.join("notes"));
    let summary = approved.check().unwrap();
    assert_eq!(summary.status, StartupStatus::Unavailable);
    assert!(summary.unavailable["notes"].contains("redirected"));
    assert!(summary.revisions["notes"].current.is_none());
    assert!(summary.changes.unwrap().files["notes"].is_empty());
    assert!(approved
        .open()
        .unwrap_err()
        .to_string()
        .contains("redirected"));
    assert!(!approved.matches(&manifest, &shown));
    let baseline_view = approved.open_baseline().unwrap();
    assert_eq!(baseline_view.view.documents[KEY].raw, "old revision");
    assert_eq!(baseline_view.view.documents.len(), 1);
}

#[test]
fn baseline_alias_keeps_confirmed_target_and_open_ignores_stale_summary() {
    let temp = tempfile::tempdir().unwrap();
    let left = temp.path().join("left");
    let right = temp.path().join("right");
    let manifest = fixture(&left, "first visit");
    fixture(&right, "external revision");
    let original = workspace(&left.join("notes"));
    let external = workspace(&right.join("notes"));
    original.save(&left.join("baseline.json"), true).unwrap();
    external.save(&right.join("baseline.json"), true).unwrap();
    let alias = Alias::new(temp.path().join("visits"), &left);
    let approved =
        Registration::approve(&manifest, &original, Some(&alias.0.join("baseline.json"))).unwrap();
    let at_check = approved.check().unwrap();
    assert_eq!(at_check.status, StartupStatus::Unchanged);

    alias.retarget(&right);
    assert_eq!(
        approved.open_baseline().unwrap().view.documents[KEY].raw,
        "first visit"
    );
    fs::write(left.join("notes/note.md"), "later revision").unwrap();
    let live = approved.open().unwrap();
    assert_eq!(live.view.documents[KEY].raw, "later revision");
    let current = approved.compare(&live).unwrap().unwrap();
    assert_eq!(current.files["notes"], ["note.md"]);
    assert_eq!(at_check.status, StartupStatus::Unchanged);
    assert_ne!(
        at_check.revisions["notes"].current.as_deref(),
        Some(live.receipt.versions["notes"].revision.as_str()),
    );
    assert_eq!(approved.check().unwrap().status, StartupStatus::Changed);
}
