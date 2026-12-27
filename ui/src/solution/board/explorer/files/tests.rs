use super::*;
use pulse::solution::{Local, Mapping};
use std::{fs, path::Path, process::Command};

const BINDINGS: &str = r#"{
  "formatVersion": 1,
  "framework": "research-boilerplate",
  "labId": "lab",
  "solutionId": "bound-files",
  "entry": "lab",
  "repositories": [{"id":"repo","name":"Shared files"}],
  "nodes": [
    {"id":"lab","kind":"group","name":"Lab","children":["primary","context"]},
    {"id":"context","kind":"group","name":"Context","children":["other","primary"]},
    {"id":"primary","kind":"research","name":"Primary","bindings":[
      {"repo":"repo","role":"main","root":"kept"},
      {"repo":"repo","role":"data","root":"kept"},
      {"repo":"repo","role":"reference","root":"kept/nested"},
      {"repo":"repo","role":"code","root":"empty"}
    ]},
    {"id":"other","kind":"research","name":"Other","bindings":[
      {"repo":"repo","role":"main","root":"kept"},
      {"repo":"repo","role":"code","root":"kept-neighbor"}
    ]}
  ]
}"#;

fn write(root: &Path, path: &str, bytes: &[u8]) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn mapped(root: &Path, provider: Provider) -> Mapping {
    Mapping::from([(
        "repo".into(),
        Local {
            provider,
            path: root.to_owned(),
        },
    )])
}

fn find<'a>(node: &'a Node, target: &TreeTarget) -> Option<&'a Node> {
    if node.target == *target {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, target))
}

fn file(project: &str, path: &str) -> TreeTarget {
    TreeTarget::File(project.into(), "repo".into(), path.into())
}

#[test]
fn only_bound_inventory_is_projected_and_shared_roots_keep_one_identity() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    write(root, "kept/nested/notes.bin", b"inventoried bytes");
    write(
        root,
        "kept/nested/claim.md",
        b"---\nid: C-0001\n---\n\n## Statement\n\nShared document.\n",
    );
    write(root, "kept-neighbor/other.bin", b"only the other project");
    write(root, "unbound/secret.bin", b"outside all declared roots");
    fs::create_dir(root.join("empty")).unwrap();
    let w = SolutionView::load(BINDINGS.into(), &mapped(root, Provider::Folder)).unwrap();
    let rows = build(&w);
    assert_eq!(rows.len(), 2);
    let first = &rows[0];
    assert_eq!(first.target, TreeTarget::Study("primary".into()));
    assert_eq!(rows[1].target, TreeTarget::Study("context".into()));
    let repeated = &rows[1].children[1];
    assert_eq!(first.target, repeated.target);
    assert!(Arc::ptr_eq(&first.children[0], &repeated.children[0]));
    let common = bindings(&w, "primary");
    assert_eq!(common.len(), 3);
    assert!(common.iter().all(|row| row.children.is_empty()));
    let info = binding_info(&w, "primary", "repo", "kept").unwrap();
    assert_eq!(info.roles, BTreeSet::from([Role::Main, Role::Data]));
    assert_eq!(info.same_root_projects, BTreeSet::from(["other"]));
    assert_eq!(info.other_root_projects, BTreeSet::from(["other"]));
    assert_eq!(info.status, SourceStatus::Available);
    assert_eq!(
        binding_info(&w, "primary", "repo", "empty").unwrap().status,
        SourceStatus::UnknownSubroot
    );
    assert!(binding_info(&w, "primary", "repo", "kept-neighbor").is_none());

    let dir = TreeTarget::Directory("primary".into(), "repo".into(), "kept/nested".into());
    assert!(find(first, &dir).is_some());
    assert_eq!(
        directory_status(&w, "primary", "repo", "kept/nested"),
        Some(SourceStatus::Available)
    );
    assert_eq!(
        directory_status(&w, "primary", "repo", "kept-neighbor"),
        None
    );
    let notes = file("primary", "kept/nested/notes.bin");
    let mount = |root: &str| {
        find(
            first,
            &TreeTarget::Binding("primary".into(), "repo".into(), root.into()),
        )
        .unwrap()
    };
    assert!(std::ptr::eq(
        find(mount("kept"), &notes).unwrap(),
        find(mount("kept/nested"), &notes).unwrap()
    ));
    assert!(find(first, &file("primary", "kept-neighbor/other.bin")).is_none());
    assert!(find(&rows[1], &file("other", "kept-neighbor/other.bin")).is_some());
    assert!(find(&rows[1], &file("other", "kept/nested/notes.bin")).is_some());
    assert!(!w.receipt.versions["repo"]
        .files
        .contains_key("unbound/secret.bin"));
    assert!(file_info(&w, "primary", "repo", "kept-neighbor/other.bin").is_none());
    assert!(file_info(&w, "primary", "repo", "kept/nested/notes.bin")
        .unwrap()
        .uses
        .is_empty());
    for (project, key) in [
        ("primary", "lab/primary/repo/kept/nested/claim.md"),
        ("other", "lab/other/repo/kept/nested/claim.md"),
    ] {
        assert_eq!(
            file_info(&w, project, "repo", "kept/nested/claim.md")
                .unwrap()
                .uses,
            [FileUse::Document(key)],
        );
    }
}

fn demo(name: &str, manifest: &str) -> SolutionView {
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let example = project.join("docs/examples").join(name);
    let mut map: Mapping =
        serde_json::from_slice(&fs::read(example.join("local.json")).unwrap()).unwrap();
    for local in map.values_mut() {
        local.path = project.join(&local.path);
    }
    SolutionView::load(fs::read_to_string(example.join(manifest)).unwrap(), &map).unwrap()
}

#[test]
fn a_research_entry_is_still_a_study_row_beneath_the_lab_header() {
    let w = demo("solution", "single.solution.json");
    let rows = build(&w);
    let [study] = rows.as_slice() else {
        panic!("expected one study at the root of Files");
    };
    assert_eq!(study.target, TreeTarget::Study("notes".into()));
    assert_eq!(
        study.children[0].target,
        TreeTarget::Binding("notes".into(), "notebook".into(), ".".into())
    );
}

#[test]
fn exact_keys_and_declared_experiment_input_roles_identify_known_uses() {
    let w = demo("solution", "research.solution.json");
    let record = file_info(&w, "latency", "papers", "claims/C-0013.md").unwrap();
    assert_eq!(
        record.uses,
        [FileUse::Document("lab-01/latency/papers/claims/C-0013.md")]
    );
    let series = file_info(
        &w,
        "latency",
        "measurements",
        "series/a/latency.samples.json",
    )
    .unwrap();
    assert!(series.uses.contains(&FileUse::DocumentData(
        "lab-01/latency/papers/claims/C-0013.md"
    )));
    assert!(series.uses.iter().all(
        |usage| matches!(usage, FileUse::DocumentData(key) if key.starts_with("lab-01/latency/"))
    ));
    let same_alias = file_info(&w, "replication", "model", "study/claims/C-0013.md").unwrap();
    assert_eq!(
        same_alias.uses,
        [FileUse::Document(
            "lab-01/replication/model/study/claims/C-0013.md"
        )]
    );

    let w = demo("experiments", "history.solution.json");
    for (path, usage) in [
        ("manifest.json", FileUse::ExperimentManifest("seed-grid")),
        ("seed.csv", FileUse::ExperimentDataset("seed-grid")),
        ("history.json", FileUse::ExperimentHistory("seed-grid")),
    ] {
        assert_eq!(
            file_info(&w, "seed", "seed-data", path).unwrap().uses,
            [usage]
        );
        assert!(file_info(&w, "synapse", "seed-data", path).is_none());
    }
}

#[test]
fn projection_loss_reports_mapping_and_keeps_captured_file_metadata() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("source");
    write(&root, "kept/subject.bin", b"original bytes");
    let map = mapped(&root, Provider::Folder);
    let w = SolutionView::load(BINDINGS.into(), &map).unwrap();
    let stamp = file_info(&w, "primary", "repo", "kept/subject.bin").unwrap();
    let receipt = temp.path().join("capture.json");
    w.save(&receipt, false).unwrap();
    let retained = temp.path().join("archive.json");
    w.save(&retained, true).unwrap();

    let unmounted = SolutionView::load(BINDINGS.into(), &Mapping::new()).unwrap();
    assert_eq!(
        binding_info(&unmounted, "primary", "repo", "kept")
            .unwrap()
            .status,
        SourceStatus::Unmapped
    );
    assert!(find(&build(&unmounted)[0], &file("primary", "kept/subject.bin")).is_none());
    let unmounted_replay = SolutionView::reopen(&receipt, &Mapping::new()).unwrap();
    let unmounted_pin =
        file_info(&unmounted_replay, "primary", "repo", "kept/subject.bin").unwrap();
    assert_eq!(unmounted_pin.status, SourceStatus::Unmapped);
    assert_eq!(unmounted_pin.hash, stamp.hash);
    let archived = SolutionView::reopen(&retained, &Mapping::new()).unwrap();
    assert_eq!(
        binding_info(&archived, "primary", "repo", "kept")
            .unwrap()
            .status,
        SourceStatus::Available
    );
    assert_eq!(
        file_info(&archived, "primary", "repo", "kept/subject.bin")
            .unwrap()
            .hash,
        stamp.hash
    );

    fs::remove_dir_all(&root).unwrap();
    let replay = SolutionView::reopen(&receipt, &map).unwrap();
    let pinned = file_info(&replay, "primary", "repo", "kept/subject.bin").unwrap();
    assert_eq!(
        pinned.status,
        SourceStatus::Unavailable(replay.view.unavailable.get("repo").map(String::as_str))
    );
    assert!(matches!(pinned.status, SourceStatus::Unavailable(Some(_))));
    assert_eq!(
        (pinned.revision, pinned.hash, pinned.bytes),
        (stamp.revision, stamp.hash, stamp.bytes)
    );
    assert!(find(&build(&replay)[0], &file("primary", "kept/subject.bin")).is_some());
}

fn git(path: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(path)
        .args([
            "-c",
            "core.hooksPath=.git/workbench-disabled-hooks",
            "-c",
            "user.name=Workbench Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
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
}

#[test]
fn replay_keeps_git_file_stamp_when_head_moves() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("source");
    write(&root, "kept/subject.bin", b"original");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "--", "kept"]);
    git(&root, &["commit", "-qm", "original fixture"]);
    let map = mapped(&root, Provider::Git);
    let captured = SolutionView::load(BINDINGS.into(), &map).unwrap();
    let receipt = temp.path().join("git-capture.json");
    captured.save(&receipt, false).unwrap();

    write(&root, "kept/subject.bin", b"new and different content");
    write(&root, "kept/head-only.bin", b"new file");
    git(&root, &["add", "--", "kept"]);
    git(&root, &["commit", "-qm", "updated fixture"]);
    let head = SolutionView::load(BINDINGS.into(), &map).unwrap();
    let replay = SolutionView::reopen(&receipt, &map).unwrap();
    let metadata = |w: &SolutionView| {
        let info = file_info(w, "primary", "repo", "kept/subject.bin").unwrap();
        assert_eq!(info.provider, Provider::Git);
        assert_eq!(info.status, SourceStatus::Available);
        (info.revision.to_owned(), info.hash.to_owned(), info.bytes)
    };
    assert_eq!(metadata(&replay), metadata(&captured));
    assert_ne!(metadata(&replay), metadata(&head));
    assert!(file_info(&replay, "primary", "repo", "kept/head-only.bin").is_none());
}

#[test]
fn large_pinned_inventory_builds_only_bound_paths_and_preserves_directory_order() {
    let temp = tempfile::tempdir().unwrap();
    write(temp.path(), "kept/example.bin", b"reference stamp");
    let mut w =
        SolutionView::load(BINDINGS.into(), &mapped(temp.path(), Provider::Folder)).unwrap();
    let inventory = &mut w.receipt.versions.get_mut("repo").unwrap().files;
    let stamp = inventory.remove("kept/example.bin").unwrap();
    for folder in (0..100).rev() {
        for file in (0..100).rev() {
            inventory.insert(
                format!("kept/part-{folder:02}/row-{file:02}.bin"),
                stamp.clone(),
            );
        }
    }
    inventory.insert("kept-other/stray.bin".into(), stamp);

    let rows = build(&w);
    let target = TreeTarget::Binding("primary".into(), "repo".into(), "kept".into());
    let binding = find(&rows[0], &target).unwrap();
    assert_eq!(binding.children.len(), 100);
    assert_eq!(binding.children[0].title, "part-00");
    assert_eq!(binding.children[99].title, "part-99");
    assert_eq!(
        binding
            .children
            .iter()
            .map(|directory| directory.children.len())
            .sum::<usize>(),
        10_000,
    );
    assert_eq!(binding.children[0].children[0].title, "row-00.bin");
    assert_eq!(binding.children[99].children[99].title, "row-99.bin");
    assert!(find(&rows[0], &file("primary", "kept-other/stray.bin")).is_none());
}

#[test]
fn files_of_a_folder_stand_in_the_order_of_their_use() {
    let w = demo("experiments", "history.solution.json");
    let rows = build(&w);
    let folder = &rows[0].children[0];
    let names: Vec<_> = folder
        .children
        .iter()
        .map(|row| row.title.as_str())
        .collect();
    assert_eq!(
        names,
        ["manifest.json", "seed.csv", "history.json", "expected.json"]
    );
    assert!(unused(&w, "seed", "seed-data", "expected.json"));
    assert!(!unused(&w, "seed", "seed-data", "seed.csv"));
}

#[test]
fn a_folder_keeps_its_written_name_unless_it_repeats_the_project() {
    let w = demo("experiments", "history.solution.json");
    assert_eq!(bindings(&w, "seed")[0].title, "seed-data");
    let w = demo("solution", "research.solution.json");
    assert_eq!(folder_name(&w, "papers"), "Publikacje");
}
