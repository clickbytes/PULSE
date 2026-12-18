use pulse::{
    command::{Navigate, Navigation},
    solution::*,
};
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

const RAW: &str = include_str!("../docs/examples/solution/research.solution.json");
const SINGLE: &str = include_str!("../docs/examples/solution/single.solution.json");
const MAP: &str = include_str!("../docs/examples/solution/local.json");
const A: &str = "lab-01/latency/papers/claims/C-0013.md";
const B: &str = "lab-01/replication/model/study/claims/C-0013.md";
fn demo() -> Mapping {
    serde_json::from_str(MAP).unwrap()
}

#[test]
fn contracts() {
    Manifest::parse(SINGLE).unwrap();
    let mut v: Value = serde_json::from_str(RAW).unwrap();
    for (path, bad) in [
        ("/formatVersion", json!(2)),
        ("/nodes/0/children", json!([])),
        ("/nodes/0/children", json!(["latency", "missing"])),
        ("/nodes/1/id", json!("program")),
        ("/nodes/1/bindings/0/role", json!("data")),
        ("/nodes/1/bindings/1/role", json!("main")),
        ("/nodes/1/bindings/0/repo", json!("absent")),
        ("/nodes/1/bindings/0/root", json!("../x")),
        ("/nodes/1/bindings/0/root", json!("C:/x")),
        ("/nodes/1/bindings/0/root", json!("\\\\host\\folder")),
        ("/nodes/0/children", json!(["latency"])),
    ] {
        let mut copy = v.clone();
        *copy.pointer_mut(path).unwrap() = bad;
        assert!(Manifest::parse(&copy.to_string()).is_err(), "{copy}");
    }
    v["nodes"][1]["children"] = json!(["replication"]);
    Manifest::parse(&v.to_string()).unwrap();
    v["nodes"][1]["children"] = json!(["program"]);
    assert!(Manifest::parse(&v.to_string())
        .unwrap_err()
        .0
        .contains("program -> latency -> program"));
}
#[test]
fn declarative_widgets_and_partial_sources() {
    let mut m: Value = serde_json::from_str(RAW).unwrap();
    m["widgets"] = json!(["queue", "overview"]);
    m["groupBy"] = json!("status");
    let mut map = demo();
    map.remove("measurements");
    let w = Workspace::load(m.to_string(), &map).unwrap();
    assert_eq!(w.manifest.widgets, [Widget::Queue, Widget::Overview]);
    assert_eq!(w.manifest.group_by.value(&w.view.documents[A]), "proposed");
    assert!(w.view.unavailable.contains_key("measurements"));
    assert!(w.view.documents[A].measurement.is_none());
    m["widgets"] = json!(["queue", "queue"]);
    assert!(Manifest::parse(&m.to_string()).is_err());
    m["widgets"] = json!(["script"]);
    assert!(Manifest::parse(&m.to_string()).is_err());
}

#[test]
fn old_source_must_not_be_replaced_on_reopen() {
    let tmp = tempfile::tempdir().unwrap();
    let saved = tmp.path().join("snapshot.json");
    let w = Workspace::load(RAW.into(), &Mapping::new()).unwrap();
    w.save(&saved, false).unwrap();
    let reopened = Workspace::reopen(&saved, &demo()).unwrap();
    assert_eq!(reopened.view.unavailable.len(), 3);
    assert!(reopened.view.documents.is_empty());
    let mut tampered: Value = serde_json::from_slice(&fs::read(&saved).unwrap()).unwrap();
    tampered["manifest"] = json!(SINGLE);
    fs::write(&saved, tampered.to_string()).unwrap();
    assert!(Workspace::reopen(&saved, &demo()).is_err());
}
#[test]
fn malformed_markdown_and_ambiguous_aliases_do_not_hide_the_original() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("claims");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("C-0013.md"), "---\nid: C-0013\n---\nsecond alias").unwrap();
    fs::write(dir.join("C-0014.md"), "original text").unwrap();
    let mut m: Value = serde_json::from_str(RAW).unwrap();
    m["nodes"][1]["bindings"][1]["role"] = json!("records");
    let mut map = demo();
    map.get_mut("model").unwrap().path = tmp.path().to_path_buf();
    let w = Workspace::load(m.to_string(), &map).unwrap();
    let q = &w.view.documents["lab-01/latency/papers/questions/Q-0001.md"];
    assert!(matches!(
        q.links["C-0013"],
        Mention::Ambiguous { candidates: 2 }
    ));
    assert_eq!(w.view.mention_candidates(&q.node, "C-0013").len(), 2);
    assert!(w.view.problems.iter().any(|e| e.contains("ambiguous")));
    assert_eq!(
        w.view.documents["lab-01/latency/model/claims/C-0014.md"].raw,
        "original text"
    );
}

#[test]
fn scope_history_and_series() {
    let w = Workspace::load(RAW.into(), &demo()).unwrap();
    assert!(w.view.unavailable.is_empty(), "{:?}", w.view.unavailable);
    assert!(w.view.problems.is_empty(), "{:?}", w.view.problems);
    assert_eq!(w.view.series.len(), 1);
    assert_eq!(w.view.consumers.values().next().unwrap(), &[A, B]);
    assert_eq!(
        w.view.documents[A].measurement,
        w.view.documents[B].measurement
    );
    let s = w.view.series.values().next().unwrap();
    assert_eq!(s.median(), Some(18.4));
    assert_eq!(s.samples["A-03"], None);
    assert_eq!(
        w.view.search(&w.manifest.scope("replication"), "C-0013"),
        [B]
    );
    let mut nav = Navigation::default();
    for cmd in [
        Navigate::Node("program".into()),
        Navigate::Document(A.into()),
        Navigate::Sample("A-02".into()),
        Navigate::Document(B.into()),
        Navigate::Back,
    ] {
        nav.apply(&w, cmd).unwrap()
    }
    assert_eq!(nav.current.document.as_deref(), Some(A));
    assert_eq!(nav.current.sample.as_deref(), Some("A-02"));
    assert_eq!(nav.tabs, [A, B]);
    assert!(nav.apply(&w, Navigate::Sample("bad".into())).is_err());
    nav.apply(&w, Navigate::Close(A.into())).unwrap();
    assert_eq!(nav.tabs, [B]);
}

#[test]
fn change_reopen_and_integrity() {
    let tmp = tempfile::tempdir().unwrap();
    let mut map = demo();
    let folder = tmp.path().join("series/a");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("latency.samples.json");
    fs::copy(
        map["measurements"]
            .path
            .join("series/a/latency.samples.json"),
        &path,
    )
    .unwrap();
    map.get_mut("measurements").unwrap().path = tmp.path().to_owned();
    let dest = tempfile::tempdir().unwrap();
    let stored = dest.path().join("saved");
    let plain = dest.path().join("plain");
    let w = Workspace::load(RAW.into(), &map).unwrap();
    w.save_selection(&stored, true, Some(A.into()), Some("A-02".into()))
        .unwrap();
    w.save(&plain, false).unwrap();
    assert!(w.save(&plain, false).is_err());
    fs::write(&path, "changed").unwrap();
    let new = Workspace::load(RAW.into(), &map).unwrap();
    let delta = new.changes(&w.receipt).unwrap();
    assert_eq!(delta.repositories, ["measurements"]);
    assert_eq!(
        delta.files["measurements"],
        ["series/a/latency.samples.json"]
    );
    assert_eq!(delta.affected, ["latency", "replication"]);
    assert!(w.save(&dest.path().join("changed"), true).is_err());
    assert!(!dest.path().join("changed.files").exists());
    assert!(w.save(&tmp.path().join("in-source"), false).is_err());
    let without = Workspace::reopen(&plain, &map).unwrap();
    assert!(without.view.unavailable.contains_key("measurements"));
    assert!(without.view.documents[A].measurement.is_none());
    let replay = Workspace::reopen(&stored, &Mapping::default()).unwrap();
    assert_eq!(replay.receipt.sample.as_deref(), Some("A-02"));
    assert_eq!(replay.view.series.len(), 1);
    let stamp = &w.receipt.versions["measurements"]
        .files
        .values()
        .next()
        .unwrap()
        .hash;
    fs::write(dest.path().join("saved.files").join(stamp), "damaged").unwrap();
    assert!(Workspace::reopen(&stored, &Mapping::default())
        .unwrap()
        .view
        .unavailable
        .contains_key("measurements"));
}

#[test]
fn real_git_bundle_and_missing_binding() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("study");
    assert!(Command::new("git")
        .args([
            "clone",
            "--quiet",
            "--branch",
            "main",
            "fixtures/real/half-life-3.bundle"
        ])
        .arg(&repo)
        .status()
        .unwrap()
        .success());
    let map = Mapping::from([(
        "notebook".to_owned(),
        Local {
            provider: Provider::Git,
            path: repo.clone(),
        },
    )]);
    let w = Workspace::load(SINGLE.into(), &map).unwrap();
    assert!(w.view.unavailable.is_empty(), "{:?}", w.view.unavailable);
    let key = "lab-01/notes/notebook/claims/C-0013.md";
    let text = w.view.documents[key].raw.clone();
    let stored = tmp.path().join("saved");
    w.save(&stored, false).unwrap();
    fs::write(repo.join("claims/C-0013.md"), "uncommitted").unwrap();
    assert_eq!(
        Workspace::reopen(&stored, &map).unwrap().view.documents[key].raw,
        text
    );
    assert!(Workspace::reopen(&stored, &Mapping::default())
        .unwrap()
        .view
        .unavailable
        .contains_key("notebook"));
}

#[test]
fn cli_roundtrip_in_another_process() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("session.json");
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_pulse"))
            .arg("solution")
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    let manifest = "docs/examples/solution/research.solution.json";
    assert_eq!(run(&["check", manifest])["valid"], true);
    let name = file.to_str().unwrap();
    run(&[
        "capture",
        manifest,
        "--state",
        name,
        "--keep",
        "--select",
        A,
        "--map",
        "docs/examples/solution/local.json",
    ]);
    let w = run(&["reopen", name]);
    assert_eq!(w["receipt"]["selected"], A);
    assert_eq!(w["view"]["documents"][A]["id"], "C-0013");
    assert!(Path::new(manifest).exists());
}
