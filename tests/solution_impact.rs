use pulse::solution::{digest, Impact, Mapping, Workspace};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, time::Instant};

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

fn manifest(studies: usize) -> Value {
    let study = |id: String, root: String| {
        json!({
            "id": id, "kind": "research", "name": id,
            "bindings": [{"repo":"papers", "role":"main", "root":"."},
                         {"repo":"measurements", "role":"data", "root":root}]
        })
    };
    let mut nodes: Vec<_> = (0..studies)
        .map(|i| study(format!("study-{i:03}"), format!("series/bucket-{i:03}")))
        .collect();
    nodes[0]["bindings"].as_array_mut().unwrap().push(
        json!({"repo":"measurements", "role":"reference", "root":"series/bucket-000/nested"}),
    );
    nodes.extend([
        study("same-prefix".into(), "series/bucket-0000".into()),
        study("shared".into(), "series".into()),
        study("all".into(), ".".into()),
    ]);
    let children: Vec<_> = nodes.iter().map(|node| node["id"].clone()).collect();
    nodes.push(json!({"id":"program", "name":"Program", "kind":"group", "children":children}));
    json!({
        "formatVersion":1, "framework":"research-boilerplate", "labId":"scale",
        "solutionId":"impact", "entry":"program", "nodes":nodes,
        "repositories":[{"id":"papers", "name":"Papers"},{"id":"measurements", "name":"Measurements"}]
    })
}

fn with_inventory(raw: &Value, studies: usize, per_study: usize, after: bool) -> Workspace {
    let mut workspace = Workspace::load(raw.to_string(), &Mapping::new()).unwrap();
    let files: BTreeMap<_, _> = (0..studies)
        .flat_map(|i| {
            (0..per_study).map(move |j| {
                let hash = if after { "a" } else { "b" }.repeat(64);
                (
                    format!("series/bucket-{i:03}/nested/file-{j:04}.bin"),
                    json!({"hash":hash,"bytes":4096}),
                )
            })
        })
        .collect();
    let revision = format!("sha256:{}", digest(&serde_json::to_vec(&files).unwrap()));
    workspace.receipt.missing.remove("measurements");
    workspace.receipt.versions.insert(
        "measurements".into(),
        serde_json::from_value(json!({"provider":"folder","revision":revision,"files":files}))
            .unwrap(),
    );
    workspace
}

#[test]
fn narrow_nested_shared_and_unavailable_inputs_have_distinct_impact() {
    let raw = manifest(8);
    let old = with_inventory(&raw, 8, 16, false);
    let current = with_inventory(&raw, 8, 16, true);
    let changed = current.changes(&old.receipt).unwrap();
    assert_eq!(changed.files["measurements"].len(), 128);
    assert_eq!(changed.reasons.len(), 10);
    assert_eq!(changed.reasons["study-000"].len(), 16);
    assert_eq!(changed.reasons["shared"].len(), 128);
    assert_eq!(changed.reasons["all"], changed.reasons["shared"]);
    assert!(!changed.reasons.contains_key("same-prefix"));
    let mut moved = raw.clone();
    moved["nodes"][0]["bindings"][1]["root"] = json!("series/bucket-001");
    moved["nodes"][0]["bindings"][2]["root"] = json!("series/bucket-001/nested");
    let moved = with_inventory(&moved, 8, 16, true);
    let diff = moved.changes(&old.receipt).unwrap();
    assert_eq!(diff.reasons["study-000"].len(), 33);
    assert_eq!(diff.reasons["study-000"][0], Impact::BindingsChanged);

    let mut roles = raw.clone();
    roles["nodes"][1]["bindings"][1]["role"] = json!("reference");
    let roles = with_inventory(&roles, 8, 16, false);
    let diff = roles.changes(&old.receipt).unwrap();
    assert_eq!(diff.affected, ["study-001"]);
    assert_eq!(diff.reasons["study-001"], [Impact::BindingsChanged]);

    let missing = Workspace::load(raw.to_string(), &Mapping::new()).unwrap();
    let diff = missing.changes(&old.receipt).unwrap();
    assert_eq!(diff.reasons.len(), 11);
    for reasons in diff.reasons.values() {
        assert_eq!(
            reasons,
            &[Impact::Availability {
                repo: "measurements".into(),
                available: false
            }]
        );
    }
    let restored = current.changes(&missing.receipt).unwrap();
    for reasons in restored.reasons.values() {
        assert_eq!(
            reasons,
            &[Impact::Availability {
                repo: "measurements".into(),
                available: true
            }]
        );
    }
}

#[test]
fn merged_inventory_sorts_mixed_deltas_and_excludes_a_file_named_like_a_root() {
    let raw = manifest(2);
    let old = with_inventory(&raw, 2, 4, false);
    let mut current = with_inventory(&raw, 2, 4, false);
    let version = current.receipt.versions.get_mut("measurements").unwrap();
    let mut moved = version
        .files
        .remove("series/bucket-000/nested/file-0000.bin")
        .unwrap();
    moved.bytes = 8;
    version
        .files
        .insert("series/bucket-000".into(), moved.clone());
    version
        .files
        .insert("series/bucket-0000/added.bin".into(), moved.clone());
    version
        .files
        .insert("series/bucket-999/final.bin".into(), moved);
    version
        .files
        .get_mut("series/bucket-000/nested/file-0001.bin")
        .unwrap()
        .bytes = 9;
    version.revision = format!(
        "sha256:{}",
        digest(&serde_json::to_vec(&version.files).unwrap())
    );
    assert_eq!(
        current.changes(&old.receipt).unwrap().files["measurements"],
        [
            "series/bucket-000",
            "series/bucket-000/nested/file-0000.bin",
            "series/bucket-000/nested/file-0001.bin",
            "series/bucket-0000/added.bin",
            "series/bucket-999/final.bin",
        ]
    );
    let reasons = current.changes(&old.receipt).unwrap().reasons;
    let input = |path: &str| Impact::Input {
        repo: "measurements".into(),
        path: path.into(),
    };
    assert_eq!(
        reasons["study-000"],
        [
            input("series/bucket-000/nested/file-0000.bin"),
            input("series/bucket-000/nested/file-0001.bin")
        ]
    );
    assert_eq!(
        reasons["same-prefix"],
        [input("series/bucket-0000/added.bin")]
    );
    assert!(!reasons.contains_key("study-001"));
}

#[test]
#[ignore = "opt-in synthetic impact scale measurement"]
fn impact_scale() {
    let (studies, per_study) = (256, 48);
    let raw = manifest(studies);
    let old = with_inventory(&raw, studies, per_study, false);
    let current = with_inventory(&raw, studies, per_study, true);
    let paths = studies * per_study;
    let mut samples = Vec::new();
    for _ in 0..11 {
        let start = Instant::now();
        let diff = current.changes(&old.receipt).unwrap();
        samples.push(start.elapsed());
        assert_eq!(diff.files["measurements"].len(), paths);
        assert_eq!(diff.reasons.len(), studies + 2);
        assert_eq!(diff.reasons["study-000"].len(), per_study);
        assert_eq!(diff.reasons["shared"].len(), paths);
        assert_eq!(diff.reasons["all"], diff.reasons["shared"]);
        assert!(!diff.reasons.contains_key("same-prefix"));
    }
    samples.sort_unstable();
    println!(
        "{paths} paths, {} studies, {} bindings, {} reasons: n={} min={:.3} ms p50={:.3} ms p95={:.3} ms",
        studies + 3, 2 * (studies + 3) + 1, 3 * paths, samples.len(),
        samples[0].as_secs_f64()*1000.0, samples[5].as_secs_f64()*1000.0,
        samples[10].as_secs_f64()*1000.0,
    );
    let mut role_only = raw.clone();
    role_only["nodes"][1]["bindings"][1]["role"] = json!("reference");
    let role_only = with_inventory(&role_only, studies, per_study, false);
    let role_diff = role_only.changes(&old.receipt).unwrap();
    assert!(role_diff.files.is_empty());
    assert_eq!(role_diff.affected, ["study-001"]);
    assert_eq!(role_diff.reasons["study-001"], [Impact::BindingsChanged]);

    let unavailable = Workspace::load(raw.to_string(), &Mapping::new()).unwrap();
    for (delta, available) in [
        (unavailable.changes(&old.receipt).unwrap(), false),
        (current.changes(&unavailable.receipt).unwrap(), true),
    ] {
        assert_eq!(delta.files["measurements"].len(), paths);
        assert_eq!(delta.reasons.len(), studies + 3);
        assert!(delta.reasons.values().all(|reasons| reasons
            == &[Impact::Availability {
                repo: "measurements".into(),
                available
            }]));
    }
}
