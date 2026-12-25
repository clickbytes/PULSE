use super::*;
use pulse::{
    rules::Method,
    solution::{
        experiment::lineage::{AuthoredProtocol, AuthoredQuestion},
        Local, Mapping, Provider, Widget, Workspace,
    },
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SINGLE: &str = include_str!("../../../../../docs/examples/solution/single.solution.json");
const ANNOTATED: &str =
    include_str!("../../../../../docs/examples/experiments/annotated.solution.json");
const HISTORY: &str =
    include_str!("../../../../../docs/examples/experiments/history.solution.json");

#[test]
fn dashboard_distinguishes_default_all_from_explicit_all() {
    let mut implicit: Value = serde_json::from_str(SINGLE).unwrap();
    implicit.as_object_mut().unwrap().remove("widgets");
    let mut model = Model::new(Manifest::parse(&implicit.to_string()).unwrap());
    let baseline = state(&model);
    let mut layout = Dashboard::new(model.manifest());
    assert!(layout.is_default());
    assert_eq!(layout.ordered(), Widget::ALL);
    layout.set_visible(Widget::Overview, true).unwrap();
    assert!(layout.move_by(Widget::Overview, -1).is_err());
    assert!(layout.is_default());
    assert!(!model.apply_dashboard(&layout).unwrap());
    assert_eq!(state(&model), baseline);
    layout.move_by(Widget::Overview, 1).unwrap();
    assert!(!layout.is_default());
    assert_eq!(
        layout.ordered()[..2],
        [Widget::Measurements, Widget::Overview]
    );
    layout.reset();
    layout.set_visible(Widget::Overview, false).unwrap();
    layout.set_visible(Widget::Overview, true).unwrap();
    assert!(!layout.is_default());
    assert_eq!(layout.ordered().last(), Some(&Widget::Overview));

    let mut explicit = implicit;
    explicit["widgets"] = serde_json::to_value(Widget::ALL).unwrap();
    let mut model = Model::new(Manifest::parse(&explicit.to_string()).unwrap());
    let mut layout = Dashboard::new(model.manifest());
    assert!(!layout.is_default());
    assert_eq!(layout.ordered(), Widget::ALL);
    assert!(!model.apply_dashboard(&layout).unwrap());
    layout.reset();
    assert!(model.apply_dashboard(&layout).unwrap());
    assert_eq!(state(&model), baseline);
}

#[test]
fn dashboard_stages_order_visibility_and_rejects_empty_or_out_of_range_edits() {
    let mut model = Model::new(Manifest::parse(HISTORY).unwrap());
    let before = state(&model);
    let mut layout = Dashboard::new(model.manifest());
    assert_eq!(
        layout.ordered(),
        [Widget::Measurements, Widget::Changes, Widget::Dependencies]
    );
    layout.move_by(Widget::Changes, -1).unwrap();
    layout.set_visible(Widget::Measurements, false).unwrap();
    layout.set_visible(Widget::Measurements, true).unwrap();
    assert_eq!(
        layout.ordered(),
        [Widget::Changes, Widget::Dependencies, Widget::Measurements]
    );
    for (widget, delta) in [
        (Widget::Overview, 1),
        (Widget::Changes, -1),
        (Widget::Measurements, 1),
        (Widget::Changes, 0),
        (Widget::Changes, isize::MAX),
    ] {
        assert!(layout.move_by(widget, delta).is_err());
    }
    assert_eq!(state(&model), before);
    assert!(model.apply_dashboard(&layout).unwrap());
    let mut expected = before;
    expected["widgets"] = json!(["changes", "dependencies", "measurements"]);
    assert_eq!(state(&model), expected);

    layout.set_visible(Widget::Dependencies, false).unwrap();
    layout.set_visible(Widget::Changes, false).unwrap();
    assert!(layout.set_visible(Widget::Measurements, false).is_err());
    assert!(!layout.is_default());
    assert_eq!(layout.ordered(), [Widget::Measurements]);
    assert!(model.apply_dashboard(&layout).unwrap());
    assert_eq!(model.manifest().widgets, [Widget::Measurements]);
}

fn notes() -> LineageNote {
    LineageNote {
        question: Some(AuthoredQuestion {
            id: "Q-budget".into(),
            text: "Which workload exceeds its assigned budget?".into(),
            name: None,
            summary: None,
        }),
        protocol: Some(AuthoredProtocol {
            id: "P-budget".into(),
            revision: 1,
            description: "Compare signed latency differences.".into(),
        }),
    }
}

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

#[test]
fn nested_budget_declaration_checks_portable_identity_before_reading_sources() {
    let temp = tempfile::tempdir().unwrap();
    let mut model = Model::new(Manifest::parse(SINGLE).unwrap());
    model.add_repository(repository("bundle")).unwrap();
    model.add_repository(repository("code")).unwrap();
    model
        .add_binding("notes", binding("code", Role::Code, "."))
        .unwrap();
    model
        .add_binding("notes", binding("bundle", Role::Data, "cases"))
        .unwrap();
    model
        .add_binding("notes", binding("bundle", Role::Data, "cases/budget"))
        .unwrap();
    model
        .add_binding("notes", binding("bundle", Role::Data, "elsewhere"))
        .unwrap();
    let reference = ExperimentRef {
        id: "latency-check".into(),
        node: "notes".into(),
        repo: "bundle".into(),
        manifest: "cases/budget/manifest.json".into(),
        dataset: "cases/budget/synapse.csv".into(),
        name: None,
        summary: None,
        claim: None,
        runs: Default::default(),
        results: Default::default(),
        data: None,
        lineage: Some(notes()),
        history: None,
    };
    assert_eq!(
        data_repositories(model.manifest(), "notes"),
        BTreeMap::from([("bundle", vec!["cases", "cases/budget", "elsewhere"])])
    );
    assert!(data_repositories(model.manifest(), "missing").is_empty());
    assert_eq!(
        experiment_roots(
            model.manifest(),
            "notes",
            "bundle",
            &reference.manifest,
            &reference.dataset,
            None
        ),
        ["cases", "cases/budget"]
    );
    let before = state(&model);
    for (repo, dataset) in [
        ("notebook", reference.dataset.as_str()),
        ("code", reference.dataset.as_str()),
        ("bundle", "/absolute.csv"),
        ("bundle", "cases/budget/../synapse.csv"),
        ("bundle", "elsewhere/other.csv"),
    ] {
        let invalid = ExperimentRef {
            repo: repo.into(),
            dataset: dataset.into(),
            ..reference.clone()
        };
        assert!(model.add_experiment(invalid).is_err());
        assert_eq!(state(&model), before);
    }
    model.add_experiment(reference.clone()).unwrap();
    model
        .add_study(
            None,
            "second".into(),
            "Second".into(),
            binding("notebook", Role::Main, "."),
        )
        .unwrap();
    model
        .add_binding("second", binding("bundle", Role::Data, "cases"))
        .unwrap();
    let before = state(&model);
    assert!(model
        .add_experiment(ExperimentRef {
            node: "second".into(),
            ..reference.clone()
        })
        .is_err());
    assert!(model
        .add_experiment(ExperimentRef {
            id: "group-owned".into(),
            node: "program".into(),
            ..reference
        })
        .is_err());
    let mut invalid_note = notes();
    invalid_note.protocol.as_mut().unwrap().revision = -1;
    assert!(model
        .edit_experiment_notes("latency-check", Some(invalid_note))
        .is_err());
    assert!(model.edit_experiment_notes("unknown", None).is_err());
    assert_eq!(state(&model), before);
    let raw = before.to_string();
    let mapped = Mapping::from([(
        "bundle".into(),
        Local {
            provider: Provider::Folder,
            path: temp.path().into(),
        },
    )]);
    let live = || Workspace::load(raw.clone(), &mapped).unwrap();
    assert!(live()
        .view
        .experiment_problems
        .contains_key("latency-check"));
    let directory = temp.path().join("cases/budget");
    fs::create_dir_all(&directory).unwrap();
    let contract = include_bytes!("../../../../../fixtures/synapse/manifest.json");
    let data = include_bytes!("../../../../../fixtures/synapse/synapse.csv");
    fs::write(directory.join("manifest.json"), contract).unwrap();
    fs::write(directory.join("synapse.csv"), "incorrect bytes").unwrap();
    assert!(live().view.experiment_problems["latency-check"].contains("SHA-256"));
    fs::write(directory.join("synapse.csv"), data).unwrap();
    assert_eq!(
        live().view.experiments["latency-check"].evaluation.method,
        Method::BudgetV1
    );
    let mut changed: Value = serde_json::from_slice(contract).unwrap();
    changed["dataset"]["file"] = json!("another.csv");
    fs::write(directory.join("manifest.json"), changed.to_string()).unwrap();
    assert!(live().view.experiment_problems["latency-check"]
        .contains("differs from the declared artifact"));
    model.validate().unwrap();
}

#[test]
fn archived_history_and_other_experiment_fields_survive_an_exact_note_edit() {
    let temp = tempfile::tempdir().unwrap();
    let mut model = Model::new(Manifest::parse(HISTORY).unwrap());
    let original = state(&model);
    let history = model.manifest().experiments[0].clone();
    let path = temp.path().join("seed");
    fs::create_dir(&path).unwrap();
    let copy = |name| {
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../fixtures/seed")
                .join(name),
            path.join(name),
        )
        .unwrap()
    };
    for file in ["manifest.json", "seed.csv", "history.json"] {
        copy(file);
    }
    let mapping = Mapping::from([(
        "seed-data".into(),
        Local {
            provider: Provider::Folder,
            path,
        },
    )]);
    let old = Workspace::load(HISTORY.into(), &mapping).unwrap();
    let receipt = temp.path().join("prior.json");
    old.save(&receipt, true).unwrap();

    assert!(model
        .add_experiment(ExperimentRef {
            id: "copy".into(),
            ..history.clone()
        })
        .is_err());
    assert_eq!(state(&model), original);
    model
        .edit_experiment_notes("seed-grid", Some(notes()))
        .unwrap();
    let after = state(&model);
    let mut expected = original.clone();
    expected["experiments"][0]["lineage"] = serde_json::to_value(notes()).unwrap();
    assert_eq!(after, expected);
    let reopened = Workspace::reopen(&receipt, &Mapping::new()).unwrap();
    assert_eq!(serde_json::to_value(&reopened.manifest).unwrap(), original);
    assert!(reopened.view.experiments["seed-grid"].history.is_some());
    model
        .edit_experiment_notes(
            "seed-grid",
            Some(LineageNote {
                question: None,
                protocol: None,
            }),
        )
        .unwrap();
    assert!(state(&model)["experiments"][0].get("lineage").is_none());
    assert_eq!(
        state(&model)["experiments"][0]["history"],
        original["experiments"][0]["history"]
    );
}
