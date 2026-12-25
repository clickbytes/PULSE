use pulse::{
    git::Git,
    solution::{inventory::Inventory, Impact, Local, Mapping, Provider, Receipt, Workspace},
};
use serde_json::json;
use std::{fs, path::Path, process::Command};

fn manifest(solution: &str, role: &str) -> String {
    json!({
        "formatVersion": 1, "framework": "research-boilerplate", "labId": "inventory",
        "solutionId": solution, "entry": "study", "repositories": [
            {"id":"source", "name":"Source"}, {"id":"extra", "name":"Extra"},
        ],
        "nodes": [{"id":"study", "name":"Study", "kind":"research", "bindings":[
            {"repo":"source", "role":"main", "root":"kept"},
            {"repo":"extra", "role":role, "root":"."},
        ]}],
    })
    .to_string()
}

fn mapping(root: &Path, provider: Provider) -> Mapping {
    Mapping::from([
        (
            "source".into(),
            Local {
                provider,
                path: root.join("source"),
            },
        ),
        (
            "extra".into(),
            Local {
                provider: Provider::Folder,
                path: root.join("extra"),
            },
        ),
    ])
}

fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn receipt(workspace: &Workspace, root: &Path) -> Receipt {
    let path = root.join("prior.json");
    workspace.save(&path, false).unwrap();
    Receipt::read(&path).unwrap()
}

#[test]
fn source_declarations_distinguish_addition_and_removal_from_availability() {
    let temp = tempfile::tempdir().unwrap();
    let mut map = mapping(temp.path(), Provider::Folder);
    write(&map["source"].path.join("kept/file.txt"), b"unchanged");
    write(&map["extra"].path.join("data.txt"), b"shared");
    let raw = manifest("same", "data");
    let old = Workspace::load(raw.clone(), &map).unwrap();
    let prior = receipt(&old, temp.path());
    let extra = map.remove("extra").unwrap();
    map.insert("new-source".into(), extra);
    let latest = Inventory::load(raw.replace("\"extra\"", "\"new-source\""), &map).unwrap();
    let changes = latest.changes(&prior).unwrap();
    assert_eq!(
        changes.added_sources.into_iter().collect::<Vec<_>>(),
        ["new-source"]
    );
    assert_eq!(
        changes.removed_sources.into_iter().collect::<Vec<_>>(),
        ["extra"]
    );
    assert!(changes.manifest_changed);
}

#[test]
fn folder_inventory_matches_exact_live_state_and_discloses_changed_and_missing_sources() {
    let temp = tempfile::tempdir().unwrap();
    let map = mapping(temp.path(), Provider::Folder);
    let source = &map["source"].path;
    write(&source.join("kept/invalid.md"), &[255]); // Hashable, unavailable as text.
    write(&source.join("kept/same-size.txt"), b"old");
    write(&source.join("kept/renamed.txt"), b"rename");
    write(&source.join("excluded.txt"), b"outside");
    write(&map["extra"].path.join("data.txt"), b"extra");
    let raw = manifest("same", "data");
    let old = Workspace::load(raw.clone(), &map).unwrap();
    let prior = receipt(&old, temp.path());
    assert!(old
        .view
        .problems
        .iter()
        .any(|problem| problem.contains("invalid UTF-8")));
    let initial = Inventory::load(raw.clone(), &map).unwrap();
    assert!(initial.problems.is_empty());
    assert!(initial.matches(&old));
    assert!(initial.matches(&Workspace::load(raw.clone(), &map).unwrap()));
    assert!(initial.changes(&prior).unwrap().files.is_empty());

    write(&source.join("kept/same-size.txt"), b"new");
    fs::rename(
        source.join("kept/renamed.txt"),
        source.join("kept/added.txt"),
    )
    .unwrap();
    write(&source.join("excluded.txt"), b"outside changed");
    fs::rename(&map["extra"].path, temp.path().join("extra-moved")).unwrap();
    let latest = Inventory::load(raw.clone(), &map).unwrap();
    let live = Workspace::load(raw.clone(), &map).unwrap();
    assert!(!latest.matches(&old));
    assert!(latest.matches(&live));
    assert!(latest.missing.contains_key("extra"));
    assert!(latest
        .problems
        .iter()
        .any(|problem| problem.starts_with("extra: ")));
    let changes = latest.changes(&prior).unwrap();
    assert_eq!(
        changes.files["source"],
        ["kept/added.txt", "kept/renamed.txt", "kept/same-size.txt"]
    );
    assert_eq!(
        serde_json::to_value(&changes).unwrap(),
        serde_json::to_value(live.changes(&prior).unwrap()).unwrap(),
    );
    assert!(changes.reasons["study"].contains(&Impact::Availability {
        repo: "extra".into(),
        available: false,
    }));
    let same_identity_new_bytes = Inventory::load(format!("{raw}\n"), &map).unwrap();
    assert!(!same_identity_new_bytes.matches(&live));
    assert!(
        same_identity_new_bytes
            .changes(&prior)
            .unwrap()
            .manifest_changed
    );
    let other = Inventory::load(manifest("other", "data"), &map).unwrap();
    assert!(other
        .changes(&prior)
        .unwrap_err()
        .to_string()
        .contains("different solution identity"));
}

#[test]
fn binding_only_delta_keeps_sources_and_file_sets_exact() {
    let temp = tempfile::tempdir().unwrap();
    let map = mapping(temp.path(), Provider::Folder);
    write(&map["source"].path.join("kept/file.txt"), b"source");
    write(&map["extra"].path.join("data.txt"), b"extra");
    let original = Workspace::load(manifest("same", "data"), &map).unwrap();
    let prior = receipt(&original, temp.path());
    let next = Inventory::load(manifest("same", "code"), &map).unwrap();
    let changes = next.changes(&prior).unwrap();
    assert!(changes.manifest_changed);
    assert!(changes.files.is_empty());
    assert_eq!(changes.reasons["study"], [Impact::BindingsChanged]);

    let mut invalid = prior;
    invalid.manifest_hash = "0".repeat(64);
    assert!(next
        .changes(&invalid)
        .unwrap_err()
        .to_string()
        .contains("changed manifest"));
}

#[test]
fn matching_receipt_pins_do_not_hide_missing_replay_content() {
    let temp = tempfile::tempdir().unwrap();
    let map = mapping(temp.path(), Provider::Folder);
    write(&map["source"].path.join("kept/file.txt"), b"retained");
    fs::create_dir(&map["extra"].path).unwrap();
    let raw = manifest("same", "data");
    let live = Workspace::load(raw.clone(), &map).unwrap();
    let inventory = Inventory::load(raw, &map).unwrap();
    let saved = temp.path().join("retained.json");
    live.save(&saved, true).unwrap();
    assert!(inventory.matches(&Workspace::reopen(&saved, &Mapping::new()).unwrap()));
    let stamp = &live.receipt.versions["source"].files["kept/file.txt"];
    fs::remove_file(temp.path().join("retained.json.files").join(&stamp.hash)).unwrap();
    let replay = Workspace::reopen(&saved, &Mapping::new()).unwrap();
    assert_eq!(inventory.versions, replay.receipt.versions);
    assert!(replay.view.unavailable.contains_key("source"));
    assert!(!inventory.matches(&replay));
}

fn git(path: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(path)
        .args([
            "-c",
            "core.autocrlf=false",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=.git/inventory-disabled-hooks",
            "-c",
            "user.name=Inventory Fixture",
            "-c",
            "user.email=inventory@example.invalid",
        ])
        .args(args)
        .env("GIT_ALLOW_PROTOCOL", "file")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().into()
}

#[test]
fn git_inventory_uses_current_commit_and_keeps_transports_disabled() {
    let temp = tempfile::tempdir().unwrap();
    let map = mapping(temp.path(), Provider::Git);
    let source = &map["source"].path;
    write(
        &source.join("kept/claim.md"),
        b"---\nid: C-0001\n---\n\n## Statement\n\nOriginal.\n",
    );
    write(&source.join("kept/old.txt"), b"rename");
    write(&map["extra"].path.join("data.txt"), b"extra");
    git(source, &["init", "-q"]);
    git(source, &["add", "--", "kept"]);
    git(source, &["commit", "-q", "-m", "original fixture"]);
    let raw = manifest("same", "data");
    let original = Workspace::load(raw.clone(), &map).unwrap();
    let prior = receipt(&original, temp.path());
    let initial = Inventory::load(raw.clone(), &map).unwrap();
    assert!(initial.matches(&original));
    assert_eq!(initial.versions["source"].provider, Provider::Git);

    write(&source.join("kept/claim.md"), b"changed working tree");
    assert!(Inventory::load(raw.clone(), &map)
        .unwrap()
        .matches(&original));
    git(source, &["mv", "kept/old.txt", "kept/new.txt"]);
    git(source, &["add", "--", "kept/claim.md"]);
    git(source, &["commit", "-q", "-m", "update fixture"]);
    let latest = Inventory::load(raw.clone(), &map).unwrap();
    let changes = latest.changes(&prior).unwrap();
    assert_eq!(
        changes.files["source"],
        ["kept/claim.md", "kept/new.txt", "kept/old.txt"]
    );
    assert!(latest.matches(&Workspace::load(raw.clone(), &map).unwrap()));
    let mut folder_map = map.clone();
    folder_map.get_mut("source").unwrap().provider = Provider::Folder;
    let folder = Inventory::load(raw.clone(), &folder_map).unwrap();
    assert!(folder
        .changes(&prior)
        .unwrap()
        .repositories
        .contains(&"source".into()));
    assert!(!folder.matches(&original));

    // Local file transport creates an object-metadata fixture without any network.
    git(
        source,
        &["config", "--local", "uploadpack.allowFilter", "true"],
    );
    let clone = temp.path().join("partial");
    git(
        temp.path(),
        &[
            "clone",
            "-q",
            "--no-local",
            "--no-checkout",
            "--filter=blob:none",
            source.to_str().unwrap(),
            clone.to_str().unwrap(),
        ],
    );
    let object = git(&clone, &["rev-parse", "HEAD:kept/claim.md"]);
    let mut partial = map;
    partial.get_mut("source").unwrap().path = clone.clone();
    let reader = Git::open(&clone).unwrap();
    assert!(reader.batch().unwrap().read_blob(&object).is_err());
    let observation = Inventory::load(raw.clone(), &partial).unwrap();
    assert!(!observation.versions.contains_key("source"));
    assert!(observation.missing.contains_key("source"));
    assert!(observation
        .problems
        .iter()
        .any(|problem| problem.starts_with("source: ")));
    assert!(reader.batch().unwrap().read_blob(&object).is_err());
    assert!(Workspace::load(raw, &partial)
        .unwrap()
        .view
        .unavailable
        .contains_key("source"));
}

#[test]
fn git_symlink_stamp_is_skipped_without_affecting_regular_inventory() {
    let temp = tempfile::tempdir().unwrap();
    let map = mapping(temp.path(), Provider::Git);
    let source = &map["source"].path;
    write(&source.join("kept/regular.txt"), b"payload");
    fs::create_dir(&map["extra"].path).unwrap();
    git(source, &["init", "-q"]);
    git(source, &["add", "--", "kept/regular.txt"]);
    let blob = git(source, &["hash-object", "kept/regular.txt"]);
    git(
        source,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("120000,{blob},kept/link.md"),
        ],
    );
    git(source, &["commit", "-q", "-m", "link fixture"]);
    let raw = manifest("same", "data");
    let inventory = Inventory::load(raw.clone(), &map).unwrap();
    assert_eq!(inventory.versions["source"].files.len(), 1);
    assert!(inventory
        .problems
        .iter()
        .any(|problem| problem.contains("unsafe path or link")));
    assert!(inventory.matches(&Workspace::load(raw, &map).unwrap()));
}
