//! Tests for the project list: discovery, pinned health, de-duplication, the add and remove rules, the
//! lenient reader, the round trip and the order of a scan. Plain directories stand in for repositories
//! (a `.git` directory or file is enough). Git is never run.
use pulse::projects::{is_repository, Health, Origin, ProjectList, Scan};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A repository stand-in: a `.git` directory.
fn repo(dir: &Path) {
    fs::create_dir_all(dir.join(".git")).unwrap();
}

/// A repository stand-in: a `.git` file (a gitfile).
fn gitfile_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(".git"), "gitdir: ../elsewhere\n").unwrap();
}

fn plain_dir(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
}

/// The canonical path the crate stores: canonicalize, without the Windows `\\?\` prefix.
fn canon(p: &Path) -> PathBuf {
    let c = fs::canonicalize(p).unwrap();
    let s = c.to_string_lossy().into_owned();
    match s.strip_prefix(r"\\?\") {
        Some(rest) => PathBuf::from(rest),
        None => c,
    }
}

/// The entry names in scan order.
fn names(scan: &Scan) -> Vec<&str> {
    scan.entries.iter().map(|e| e.name.as_str()).collect()
}

/// A directory link: a symlink on Unix, a junction on Windows (junctions need no privilege).
#[cfg(unix)]
fn link_dir(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[cfg(windows)]
fn link_dir(target: &Path, link: &Path) {
    let status = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .status()
        .unwrap();
    assert!(status.success(), "mklink /J failed");
}

/// Every path under `dir` with its kind and modification time, to show that nothing changed on disk.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, (bool, Option<SystemTime>)> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for child in fs::read_dir(&d).unwrap() {
            let p = child.unwrap().path();
            let meta = fs::metadata(&p).unwrap();
            out.insert(p.clone(), (meta.is_dir(), meta.modified().ok()));
            if meta.is_dir() {
                stack.push(p);
            }
        }
    }
    out
}

#[test]
fn discovery_lists_direct_repositories_only() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    repo(&root.join("alpha"));
    gitfile_repo(&root.join("beta"));
    repo(&root.join("alpha").join("nested")); // one level too deep: not listed
    plain_dir(&root.join("gamma")); // a folder that is not a repository
    fs::write(root.join("notes.txt"), "not a folder").unwrap();

    let mut list = ProjectList::default();
    list.add_root(&root).unwrap();
    let scan = list.scan();

    assert!(scan.problems.is_empty());
    assert_eq!(names(&scan), ["alpha", "beta"]);
    assert_eq!(scan.entries[0].path, canon(&root).join("alpha"));
    assert_eq!(scan.entries[0].origin, Origin::Root(canon(&root)));
    assert_eq!(scan.entries[0].health, Health::Repository);
}

#[test]
fn hidden_children_are_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    repo(&root.join(".cache"));
    repo(&root.join("visible"));

    let mut list = ProjectList::default();
    list.add_root(&root).unwrap();
    assert_eq!(names(&list.scan()), ["visible"]);
}

#[test]
fn non_repository_children_are_not_listed() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    plain_dir(&root.join("just-folders").join("deeper"));
    fs::write(root.join("a.txt"), "x").unwrap();

    let mut list = ProjectList::default();
    list.add_root(&root).unwrap();
    let scan = list.scan();
    assert!(scan.problems.is_empty());
    assert!(scan.entries.is_empty());
}

#[test]
fn is_repository_accepts_a_git_directory_or_file() {
    let tmp = tempfile::tempdir().unwrap();
    let dir_repo = tmp.path().join("dir-repo");
    repo(&dir_repo);
    let file_repo = tmp.path().join("file-repo");
    gitfile_repo(&file_repo);
    let plain = tmp.path().join("plain");
    plain_dir(&plain);

    assert!(is_repository(&dir_repo));
    assert!(is_repository(&file_repo));
    assert!(!is_repository(&plain));
    assert!(!is_repository(&tmp.path().join("absent")));
}

#[test]
fn missing_root_is_reported_and_pinned_projects_still_list() {
    let tmp = tempfile::tempdir().unwrap();
    let pinned = tmp.path().join("pinned-repo");
    repo(&pinned);
    let gone = tmp.path().join("gone");

    let scan = ProjectList::from_value(&json!({
        "roots": [gone.to_str().unwrap()],
        "pinned": [pinned.to_str().unwrap()],
    }))
    .scan();

    assert_eq!(scan.problems.len(), 1);
    assert_eq!(scan.problems[0].root, gone);
    assert_eq!(scan.problems[0].message, "missing");
    assert_eq!(names(&scan), ["pinned-repo"]);
    assert_eq!(scan.entries[0].origin, Origin::Pinned);
}

#[test]
fn a_root_that_is_a_file_is_reported_as_unreadable() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("file.txt");
    fs::write(&file, "x").unwrap();

    let scan = ProjectList::from_value(&json!({"roots": [file.to_str().unwrap()]})).scan();
    assert_eq!(scan.problems.len(), 1);
    assert!(
        scan.problems[0].message.starts_with("cannot be read: "),
        "{}",
        scan.problems[0].message
    );
    assert!(scan.entries.is_empty());
}

#[test]
fn pinned_health_is_missing_not_a_repository_or_repository() {
    let tmp = tempfile::tempdir().unwrap();
    let good = tmp.path().join("good");
    repo(&good);
    let bare = tmp.path().join("bare");
    plain_dir(&bare);
    let absent = tmp.path().join("absent");

    // Built directly: `add_pinned` would refuse the absent path.
    let list = ProjectList {
        roots: vec![],
        pinned: vec![absent.clone(), bare.clone(), good.clone(), good.clone()],
    };
    let scan = list.scan();

    let health: Vec<(&str, Health)> = scan
        .entries
        .iter()
        .map(|e| (e.name.as_str(), e.health.clone()))
        .collect();
    assert_eq!(
        health,
        [
            ("absent", Health::Missing),
            ("bare", Health::NotARepository),
            ("good", Health::Repository),
        ]
    );
    // A pinned path is shown as stored.
    assert_eq!(scan.entries[0].path, absent);
}

#[test]
fn a_pinned_project_found_under_a_root_is_listed_once_as_both() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    repo(&root.join("alpha"));

    let mut list = ProjectList::default();
    list.add_root(&root).unwrap();
    // Given with a trailing `.`: the same folder once canonicalized.
    list.add_pinned(&root.join("alpha").join(".")).unwrap();

    let scan = list.scan();
    assert_eq!(scan.entries.len(), 1);
    let e = &scan.entries[0];
    assert_eq!(e.name, "alpha");
    assert_eq!(e.origin, Origin::Both(canon(&root)));
    assert_eq!(e.path, canon(&root.join("alpha")));
    assert_eq!(e.health, Health::Repository);
}

#[cfg(windows)]
#[test]
fn both_and_refusal_match_a_different_case_on_windows() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    repo(&root.join("alpha"));
    let upper = root.join("alpha").to_string_lossy().to_uppercase();

    let mut list = ProjectList::from_value(&json!({
        "roots": [root.to_str().unwrap()],
        "pinned": [upper],
    }));
    let scan = list.scan();
    assert_eq!(scan.entries.len(), 1);
    // The origin names the root as the list holds it; compare by identity, since a temporary
    // folder may be a short 8.3 name (RUNNER~1 on CI) that canonicalize spells out.
    match &scan.entries[0].origin {
        Origin::Both(r) => assert_eq!(canon(r), canon(&root)),
        other => panic!("expected Both, got {other:?}"),
    }

    let err = list.add_pinned(&root.join("alpha")).unwrap_err();
    assert!(err.contains("already in the list"), "{err}");
}

#[test]
fn nested_roots_list_a_repository_once_under_the_first_root() {
    let tmp = tempfile::tempdir().unwrap();
    let outer = tmp.path().join("outer");
    repo(&outer.join("shared-repo"));
    let team = outer.join("team"); // a projects folder nested inside the outer one
    plain_dir(&team);
    link_dir(&outer.join("shared-repo"), &team.join("shared"));

    // Outer first: the repository is listed under the outer root, once.
    let mut list = ProjectList::default();
    list.add_root(&outer).unwrap();
    list.add_root(&team).unwrap();
    let scan = list.scan();
    assert!(scan.problems.is_empty());
    assert_eq!(names(&scan), ["shared-repo"]);
    assert_eq!(scan.entries[0].origin, Origin::Root(canon(&outer)));

    // The same folder spelled twice is read once.
    let twice = ProjectList::from_value(&json!({
        "roots": [outer.to_str().unwrap(), outer.join(".").to_str().unwrap()],
    }))
    .scan();
    assert_eq!(names(&twice), ["shared-repo"]);

    // Team first: the repository is reached through the link, under the team root.
    let mut reversed = ProjectList::default();
    reversed.add_root(&team).unwrap();
    reversed.add_root(&outer).unwrap();
    let scan = reversed.scan();
    assert_eq!(names(&scan), ["shared"]);
    assert_eq!(scan.entries[0].origin, Origin::Root(canon(&team)));
    assert_eq!(scan.entries[0].path, canon(&team).join("shared"));
}

#[test]
fn add_refuses_files_missing_folders_and_duplicates() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("proj");
    plain_dir(&dir);
    let file = tmp.path().join("file.txt");
    fs::write(&file, "x").unwrap();

    let mut list = ProjectList::default();
    assert!(list
        .add_pinned(&file)
        .unwrap_err()
        .contains("is not a directory"));
    assert!(list
        .add_root(&tmp.path().join("absent"))
        .unwrap_err()
        .contains("does not exist"));

    list.add_pinned(&dir).unwrap();
    assert_eq!(
        list.add_pinned(&dir).unwrap_err(),
        format!("{} is already in the list", dir.display())
    );
    assert!(list
        .add_pinned(&dir.join("."))
        .unwrap_err()
        .contains("already in the list"));
    // A folder already in one list cannot be added to the other.
    assert!(list
        .add_root(&dir)
        .unwrap_err()
        .contains("already in the list"));
    assert_eq!(list.pinned.len(), 1);
    assert!(list.roots.is_empty());
    assert!(list.pinned[0].is_absolute());
}

#[test]
fn add_stores_an_absolute_canonical_path() {
    let mut list = ProjectList::default();
    list.add_root(Path::new(".")).unwrap();
    assert!(list.roots[0].is_absolute());
    assert_eq!(list.roots[0], canon(Path::new(".")));
}

#[test]
fn remove_takes_a_pinned_project_or_a_root() {
    let tmp = tempfile::tempdir().unwrap();
    let pinned = tmp.path().join("pinned");
    let root = tmp.path().join("root");
    plain_dir(&pinned);
    plain_dir(&root);

    let mut list = ProjectList::default();
    list.add_pinned(&pinned).unwrap();
    list.add_root(&root).unwrap();

    assert!(!list.remove(&tmp.path().join("never-added")));
    assert!(list.remove(&root.join("."))); // spelled with a trailing `.`
    assert!(list.roots.is_empty());
    assert!(list.remove(&pinned));
    assert!(!list.remove(&pinned));
    assert_eq!(list, ProjectList::default());
}

#[test]
fn from_value_ignores_what_it_cannot_use() {
    let list = ProjectList::from_value(&json!({
        "roots": ["C:/projects", 5, null, {"x": 1}, "", "D:/more"],
        "pinned": "not a list",
        "unknown": [1, 2, 3],
    }));
    assert_eq!(
        list.roots,
        [PathBuf::from("C:/projects"), PathBuf::from("D:/more")]
    );
    assert!(list.pinned.is_empty());

    let pinned_only = ProjectList::from_value(&json!({"pinned": ["P:/one", false]}));
    assert_eq!(
        pinned_only,
        ProjectList {
            roots: vec![],
            pinned: vec![PathBuf::from("P:/one")],
        }
    );

    assert_eq!(
        ProjectList::from_value(&json!([1, 2])),
        ProjectList::default()
    );
    assert_eq!(
        ProjectList::from_value(&json!("text")),
        ProjectList::default()
    );
}

#[test]
fn round_trips_through_serde_json() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a");
    let b = tmp.path().join("b");
    plain_dir(&a);
    plain_dir(&b);
    let mut list = ProjectList::default();
    list.add_root(&a).unwrap();
    list.add_pinned(&b).unwrap();

    let value = serde_json::to_value(&list).unwrap();
    assert_eq!(ProjectList::from_value(&value), list);
    let text = serde_json::to_string(&list).unwrap();
    let back: ProjectList = serde_json::from_str(&text).unwrap();
    assert_eq!(back, list);
    // A saved file with a field missing still reads.
    let partial: ProjectList = serde_json::from_str("{}").unwrap();
    assert_eq!(partial, ProjectList::default());
}

#[test]
fn order_is_pinned_first_then_roots_in_list_order_sorted_by_name() {
    let tmp = tempfile::tempdir().unwrap();
    let first = tmp.path().join("first");
    let second = tmp.path().join("second");
    repo(&first.join("Zeta"));
    repo(&first.join("alpha"));
    repo(&first.join("beta"));
    repo(&second.join("Epsilon"));
    repo(&second.join("delta"));
    let ext_b = tmp.path().join("outside").join("ext-b");
    let ext_a = tmp.path().join("outside").join("ext-a");
    repo(&ext_b);
    repo(&ext_a);

    let mut list = ProjectList::default();
    list.add_root(&first).unwrap();
    list.add_root(&second).unwrap();
    list.add_pinned(&ext_b).unwrap();
    list.add_pinned(&first.join("beta")).unwrap(); // also found under the first root
    list.add_pinned(&ext_a).unwrap();

    let scan = list.scan();
    let got: Vec<(&str, Origin)> = scan
        .entries
        .iter()
        .map(|e| (e.name.as_str(), e.origin.clone()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("ext-b", Origin::Pinned),
            ("beta", Origin::Both(canon(&first))),
            ("ext-a", Origin::Pinned),
            ("alpha", Origin::Root(canon(&first))),
            ("Zeta", Origin::Root(canon(&first))),
            ("delta", Origin::Root(canon(&second))),
            ("Epsilon", Origin::Root(canon(&second))),
        ]
    );
}

#[test]
fn scan_changes_nothing_on_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    repo(&root.join("alpha"));
    plain_dir(&root.join("plain"));
    let pinned = tmp.path().join("pinned");
    repo(&pinned);

    let list = ProjectList::from_value(&json!({
        "roots": [
            root.to_str().unwrap(),
            tmp.path().join("missing-root").to_str().unwrap(),
        ],
        "pinned": [
            pinned.to_str().unwrap(),
            tmp.path().join("missing-pin").to_str().unwrap(),
        ],
    }));
    let before = snapshot(tmp.path());
    let first = list.scan();
    let second = list.scan();
    assert_eq!(first, second);
    assert_eq!(snapshot(tmp.path()), before);
}
