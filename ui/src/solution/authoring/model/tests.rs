use super::*;
use pulse::solution::Role;
use serde_json::{json, Value};

const SINGLE: &str = include_str!("../../../../../docs/examples/solution/single.solution.json");
const ANNOTATED: &str =
    include_str!("../../../../../docs/examples/experiments/annotated.solution.json");

fn binding(repo: &str, role: Role, root: &str) -> Binding {
    Binding {
        repo: repo.into(),
        role,
        root: root.into(),
    }
}

fn repository(id: &str) -> Repository {
    Repository {
        id: id.into(),
        name: id.into(),
    }
}

fn state(model: &Model) -> Value {
    serde_json::to_value(model.manifest()).unwrap()
}

fn node<'a>(model: &'a Model, id: &str) -> &'a Node {
    model
        .manifest()
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap()
}

#[test]
fn second_study_wraps_the_original_entry_and_shares_an_existing_repository() {
    let mut model = Model::new(Manifest::parse(SINGLE).unwrap());
    let original = state(&model);
    model.add_repository(repository("measurements")).unwrap();
    model
        .rename_repository("measurements", "Measurement series".into())
        .unwrap();
    model
        .add_binding("notes", binding("measurements", Role::Data, "run/a"))
        .unwrap();
    model
        .add_study(
            None,
            "replication".into(),
            "Replication".into(),
            binding("notebook", Role::Main, "."),
        )
        .unwrap();
    model
        .add_binding("replication", binding("measurements", Role::Data, "run/a"))
        .unwrap();
    model
        .rename_node("replication", "Independent replication".into())
        .unwrap();
    model.validate().unwrap();

    assert_eq!(model.manifest().lab_id, original["labId"]);
    assert_eq!(model.manifest().solution_id, original["solutionId"]);
    assert_eq!(model.manifest().entry, "program");
    assert_eq!(node(&model, "program").children, ["notes", "replication"]);
    assert_eq!(node(&model, "notes").bindings[0].repo, "notebook");
    assert_eq!(node(&model, "replication").name, "Independent replication");
    assert_eq!(model.manifest().repositories[1].name, "Measurement series");
    assert_eq!(
        model
            .manifest()
            .uses("measurements")
            .map(|(study, binding)| (study.id.as_str(), binding.root.as_str()))
            .collect::<Vec<_>>(),
        [("notes", "run/a"), ("replication", "run/a")]
    );
    assert!(state(&model).get("mapping").is_none());
}

#[test]
fn invalid_bindings_and_unsafe_deletions_leave_the_valid_draft_intact() {
    let mut model = Model::new(Manifest::parse(SINGLE).unwrap());
    model.add_repository(repository("data")).unwrap();
    model
        .add_binding("notes", binding("data", Role::Data, "Series"))
        .unwrap();
    let before = state(&model);

    assert!(model.add_repository(repository("data")).is_err());
    assert!(model.add_repository(repository("..")).is_err());
    let duplicate = model
        .add_binding("notes", binding("data", Role::Data, "series"))
        .unwrap_err();
    assert!(duplicate.to_string().contains("overlapping bindings"));
    let overlap = model
        .add_binding("notes", binding("notebook", Role::Records, "claims"))
        .unwrap_err();
    assert!(overlap.to_string().contains("overlapping bindings"));
    assert!(model
        .add_binding("notes", binding("data", Role::Code, "../borrowed"))
        .is_err());
    assert!(model
        .add_binding("notes", binding("missing", Role::Code, "."))
        .is_err());
    assert!(model
        .replace_binding("notes", 1, binding("data", Role::Main, "Series"))
        .is_err());
    assert!(model
        .replace_binding("notes", 20, binding("data", Role::Code, "."))
        .is_err());
    assert!(model.remove_binding("notes", 0).is_err());
    assert!(model.remove_binding("notes", 20).is_err());
    assert!(model.remove_repository("data").is_err());
    assert_eq!(state(&model), before);

    model
        .replace_binding("notes", 1, binding("data", Role::Data, "Series/one"))
        .unwrap();
    assert_eq!(node(&model, "notes").bindings[1].root, "Series/one");
    model.remove_binding("notes", 1).unwrap();
    assert_eq!(node(&model, "notes").bindings.len(), 1);
    assert!(model
        .manifest()
        .repositories
        .iter()
        .any(|repo| repo.id == "data"));
    model.remove_repository("data").unwrap();
    assert!(model
        .manifest()
        .repositories
        .iter()
        .all(|repo| repo.id != "data"));
    assert!(model.remove_repository("data").is_err());
    model.add_repository(repository("data")).unwrap();
    assert!(model.manifest().uses("data").next().is_none());
    model.validate().unwrap();
}

#[test]
fn grouping_one_parent_edge_preserves_other_edges_and_graph_validation() {
    let mut raw: Value = serde_json::from_str(SINGLE).unwrap();
    raw["entry"] = json!("root");
    let nodes = raw["nodes"].as_array_mut().unwrap();
    nodes.extend([
        json!({"id":"root", "name":"Root", "kind":"group", "children":["a","b"]}),
        json!({"id":"a", "name":"First parent", "kind":"group", "children":["notes"]}),
        json!({"id":"b", "name":"Second parent", "kind":"group", "children":["notes"]}),
    ]);
    let mut model = Model::new(Manifest::parse(&raw.to_string()).unwrap());
    model
        .group_child(Some("a"), "notes", "nested".into(), "Nested".into())
        .unwrap();
    assert_eq!(node(&model, "a").children, ["nested"]);
    assert_eq!(node(&model, "nested").children, ["notes"]);
    assert_eq!(node(&model, "b").children, ["notes"]);
    model
        .group_child(None, "root", "outer".into(), "Outer".into())
        .unwrap();
    assert_eq!(model.manifest().entry, "outer");
    let before = state(&model);
    assert!(model
        .group_child(Some("root"), "a", "outer".into(), "Duplicate".into())
        .is_err());
    assert!(model
        .group_child(Some("a"), "notes", "other".into(), "Other".into())
        .is_err());
    assert!(model
        .group_child(None, "notes", "other".into(), "Other".into())
        .is_err());
    assert_eq!(state(&model), before);
}

#[test]
fn declared_experiments_and_lineage_are_preserved_and_protect_data_bindings() {
    let mut model = Model::new(Manifest::parse(ANNOTATED).unwrap());
    let before = state(&model);
    let bad = model
        .replace_binding("seed", 1, binding("seed-data", Role::Data, "elsewhere"))
        .unwrap_err();
    assert!(bad.to_string().contains("one Data binding"));
    assert!(model.remove_binding("seed", 1).is_err());
    assert_eq!(state(&model), before);

    model.add_repository(repository("extra")).unwrap();
    model
        .add_binding("seed", binding("extra", Role::Reference, "."))
        .unwrap();
    model
        .add_study(
            Some("lab"),
            "copy".into(),
            "Another study".into(),
            binding("seed-data", Role::Main, "."),
        )
        .unwrap();
    model
        .add_binding("copy", binding("seed-data", Role::Data, "."))
        .unwrap();
    let after = state(&model);
    assert_eq!(after["experiments"], before["experiments"]);
    assert_eq!(after["widgets"], before["widgets"]);
    assert_eq!(after["groupBy"], before["groupBy"]);
    assert_eq!(node(&model, "lab").children, ["seed", "synapse", "copy"]);
}
