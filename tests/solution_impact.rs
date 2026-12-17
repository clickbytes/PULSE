use pulse::solution::{Impact, Mapping, Workspace};
use serde_json::{json, Value};
use std::fs;

fn input() -> (Value, Mapping) {
    (
        serde_json::from_str(include_str!(
            "../docs/examples/solution/research.solution.json"
        ))
        .unwrap(),
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap(),
    )
}

#[test]
fn shared_repository_does_not_imply_shared_roots() {
    let (mut m, mut map) = input();
    let tmp = tempfile::tempdir().unwrap();
    map.get_mut("measurements").unwrap().path = tmp.path().into();
    m["nodes"][2]["bindings"][1]["root"] = json!("series/ab");
    for dir in ["series/a", "series/ab"] {
        fs::create_dir_all(tmp.path().join(dir)).unwrap();
        fs::write(tmp.path().join(dir).join("input"), "before").unwrap();
    }
    let load = || Workspace::load(m.to_string(), &map).unwrap();
    let old = load().receipt;
    fs::write(tmp.path().join("series/ab/input"), "after").unwrap();
    let changed = load().changes(&old).unwrap();
    assert_eq!(changed.affected, ["replication"]);
    assert_eq!(
        changed.reasons["replication"],
        [Impact::Input {
            repo: "measurements".into(),
            path: "series/ab/input".into()
        }]
    );
    fs::remove_file(tmp.path().join("series/ab/input")).unwrap();
    assert_eq!(load().changes(&old).unwrap().affected, ["replication"]);
    map.remove("measurements");
    let lost = Workspace::load(m.to_string(), &map)
        .unwrap()
        .changes(&old)
        .unwrap();
    assert_eq!(
        lost.reasons["latency"],
        [Impact::Availability {
            repo: "measurements".into(),
            available: false
        }]
    );
    assert_eq!(
        Workspace::load(m.to_string(), &map)
            .unwrap()
            .changes(&old)
            .unwrap()
            .affected,
        ["latency", "replication"]
    );
}

#[test]
fn binding_change_matters_but_renaming_and_reordering_do_not() {
    let (mut m, map) = input();
    let old = Workspace::load(m.to_string(), &map).unwrap().receipt;
    m["nodes"][1]["name"] = json!("Other title");
    m["nodes"][1]["bindings"].as_array_mut().unwrap().reverse();
    assert!(Workspace::load(m.to_string(), &map)
        .unwrap()
        .changes(&old)
        .unwrap()
        .affected
        .is_empty());
    m["nodes"][1]["bindings"][1]["role"] = json!("reference");
    let changed = Workspace::load(m.to_string(), &map)
        .unwrap()
        .changes(&old)
        .unwrap();
    assert!(changed.repositories.is_empty());
    assert_eq!(changed.affected, ["latency"]);
    assert_eq!(changed.reasons["latency"], [Impact::BindingsChanged]);
}
