use pulse::{
    solution::{
        relations::{Direction, EntityKind, RelationKind},
        Impact, Mapping, Mention, Workspace,
    },
    verification::FrozenSample,
};
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::Path};

const RAW: &str = include_str!("../docs/examples/peers/research.solution.json");
const PAPER: &str = "lab-01/latency/papers/claims/C-0013.md";
const MODEL: &str = "lab-01/latency/model/study/claims/C-0013.md";
const QUESTION: &str = "lab-01/latency/papers/questions/Q-0001.md";
const SERIES: &str = "measurements/series/a/latency.samples.json";

fn swapped_roles() -> Value {
    let mut swapped: Value = serde_json::from_str(RAW).unwrap();
    for binding in swapped["nodes"][0]["bindings"].as_array_mut().unwrap() {
        match binding["repo"].as_str().unwrap() {
            "papers" => binding["role"] = json!("records"),
            "model" => binding["role"] = json!("main"),
            _ => {}
        }
    }
    swapped
}

#[test]
fn peer_publications_remain_distinct_across_roles_and_retained_sample_replay() {
    let temp = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples/solution");
    for path in [
        "papers/claims/C-0013.md",
        "papers/questions/Q-0001.md",
        "model/study/claims/C-0013.md",
        SERIES,
    ] {
        let destination = temp.path().join(path);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(source.join(path), destination).unwrap();
    }
    let mut map: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    for (repository, local) in &mut map {
        local.path = temp.path().join(repository);
    }
    let original = Workspace::load(RAW.into(), &map).unwrap();
    let original_sample = FrozenSample::from_workspace(&original, MODEL, "A-02").unwrap();
    let receipt = temp.path().join("model-sample.json");
    original
        .save_selection(&receipt, true, Some(MODEL.into()), Some("A-02".into()))
        .unwrap();

    let swapped = swapped_roles();
    let swapped = Workspace::load(swapped.to_string(), &map).unwrap();
    assert_eq!(swapped.receipt.versions, original.receipt.versions);
    let impact = swapped.changes(&original.receipt).unwrap();
    assert!(impact.manifest_changed && impact.files.is_empty() && impact.repositories.is_empty());
    assert_eq!(impact.affected, ["latency"]);
    assert_eq!(impact.reasons["latency"], [Impact::BindingsChanged]);

    for workspace in [&original, &swapped] {
        assert_eq!(
            workspace.view.documents[PAPER].id,
            workspace.view.documents[MODEL].id
        );
        assert_ne!(
            workspace.view.documents[PAPER].raw,
            workspace.view.documents[MODEL].raw
        );
        assert_eq!(
            workspace.view.documents[PAPER].raw,
            original.view.documents[PAPER].raw
        );
        assert_eq!(
            workspace.view.documents[MODEL].raw,
            original.view.documents[MODEL].raw
        );
        assert!(matches!(
            workspace.view.documents[QUESTION].links["C-0013"],
            Mention::Ambiguous { candidates: 2 }
        ));
        let question = workspace
            .relationships
            .endpoints(EntityKind::Document, QUESTION)
            .next()
            .unwrap();
        let neighbors = workspace
            .relationships
            .neighbors(question, None, 0, 10)
            .unwrap();
        assert!(!neighbors.categories.iter().any(|c| {
            c.category.direction == Direction::Outgoing && c.category.kind == RelationKind::Mention
        }));
        let candidates = neighbors
            .categories
            .iter()
            .find(|c| {
                c.category.direction == Direction::Outgoing
                    && c.category.kind == RelationKind::AmbiguousMention
            })
            .unwrap();
        assert_eq!(candidates.total, 2);
        assert_eq!(
            candidates
                .rows
                .iter()
                .map(|edge| edge.target.key.as_str())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from([PAPER, MODEL])
        );
    }

    let data = temp.path().join(SERIES);
    fs::write(
        &data,
        fs::read_to_string(&data).unwrap().replace("18.4", "23.5"),
    )
    .unwrap();
    let live = Workspace::load(swapped.receipt.manifest.clone(), &map).unwrap();
    assert_eq!(
        FrozenSample::from_workspace(&live, MODEL, "A-02")
            .unwrap()
            .value(),
        Some(23.5)
    );
    let replayed = Workspace::reopen(&receipt, &Mapping::default()).unwrap();
    assert_eq!(replayed.receipt.selected.as_deref(), Some(MODEL));
    let sample = FrozenSample::from_receipt(&replayed).unwrap();
    assert_eq!(sample, original_sample);
    assert_eq!(sample.value(), Some(18.4));
}

#[test]
fn the_main_role_sets_the_draft_destination_without_replacing_the_consulted_publication() {
    let dir = tempfile::tempdir().unwrap();
    let swapped = swapped_roles();
    let swapped_path = dir.path().join("swapped.json");
    fs::write(&swapped_path, swapped.to_string()).unwrap();

    let preview = |manifest: &Path| {
        let result = std::process::Command::new(env!("CARGO_BIN_EXE_pulse"))
            .args(["solution", "draft"])
            .arg(manifest)
            .args([
                "--map",
                "docs/examples/solution/local.json",
                "--input",
                "docs/examples/peers/claim-draft.json",
                "--select",
                MODEL,
                "--sample",
                "A-02",
            ])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let result: Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(result["exported"], false);
        result["preview"].clone()
    };
    let original = preview(Path::new("docs/examples/peers/research.solution.json"));
    let changed = preview(&swapped_path);
    assert_eq!(original["target"]["repository"], "papers");
    assert_eq!(original["target"]["path"], "claims/C-0042.md");
    assert_eq!(changed["target"]["repository"], "model");
    assert_eq!(changed["target"]["path"], "study/claims/C-0042.md");
    let source = &original["context"]["source"];
    assert_eq!(source["key"], MODEL);
    assert_eq!(source["sample"], "A-02");
    assert_eq!(source, &changed["context"]["source"]);
    assert_ne!(original["confirmation"], changed["confirmation"]);
}
