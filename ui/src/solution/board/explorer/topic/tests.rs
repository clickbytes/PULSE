use super::*;
use std::{fs, path::Path};

const HISTORY: &str =
    include_str!("../../../../../../docs/examples/experiments/history.solution.json");
const ANNOTATED: &str =
    include_str!("../../../../../../docs/examples/experiments/annotated.solution.json");
const EXPERIMENT_MAP: &str = include_str!("../../../../../../docs/examples/experiments/local.json");

fn mapping(json: &str) -> Mapping {
    let mut mapping: Mapping = serde_json::from_str(json).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for source in mapping.values_mut() {
        source.path = root.join(&source.path);
    }
    mapping
}

fn study<'a>(rows: &'a [Node], id: &str) -> &'a Node {
    rows.iter()
        .find(|row| row.target == TreeTarget::Study(id.into()))
        .unwrap()
}

fn group<'a>(parent: &'a Node, key: &str) -> &'a Node {
    parent
        .children
        .iter()
        .find(|row| matches!(&row.target, TreeTarget::Group(_, group) if *group == key))
        .unwrap()
}

fn titles(parent: &Node) -> Vec<&str> {
    parent
        .children
        .iter()
        .map(|row| row.title.as_str())
        .collect()
}

#[test]
fn history_projects_topics_with_pinned_claims_runs_and_data() {
    let w = Workspace::load(HISTORY.into(), &mapping(EXPERIMENT_MAP)).unwrap();
    let rows = build(&w);
    assert_eq!(
        rows.iter()
            .map(|row| row.title.as_str())
            .collect::<Vec<_>>(),
        ["SEED", "SYNAPSE"]
    );
    let seed = study(&rows, "seed");
    let synapse = study(&rows, "synapse");
    assert_eq!(
        titles(seed),
        [
            "Questions",
            "Claims",
            "Experiments",
            "Data",
            "Findings",
            "Folders and references"
        ]
    );
    assert_eq!(
        titles(synapse),
        [
            "Questions",
            "Claims",
            "Experiments",
            "Data",
            "Folders and references"
        ]
    );

    let seed_claim = &group(seed, "claims").children[0];
    let synapse_claim = &group(synapse, "claims").children[0];
    assert_eq!(seed_claim.title, "C-017@2");
    assert_eq!(synapse_claim.title, "C-017@2");
    assert_ne!(seed_claim.target, synapse_claim.target);
    for (row, id) in [(seed_claim, "seed-grid"), (synapse_claim, "synapse-budget")] {
        let TreeTarget::Claim(key) = &row.target else {
            panic!("expected a contract claim")
        };
        assert_eq!(key.resolve(&w).unwrap().id, id);
    }

    let questions = group(seed, "questions");
    // The history names hypothesis H-03 and no record holds it, so a row says so.
    assert_eq!(titles(questions), ["Q-grid", "H-03"]);
    assert_eq!(
        questions.children[0].target,
        TreeTarget::Question("seed-grid".into())
    );
    let experiments = group(seed, "experiments");
    assert_eq!(titles(experiments), ["seed-grid", "Runs"]);
    let runs = group(experiments, "runs");
    assert_eq!(titles(runs), ["RUN-031", "RUN-041"]);
    let TreeTarget::Run(claim, target) = &runs.children[1].target else {
        panic!("expected pinned run")
    };
    let focus = target.focus(claim.resolve(&w).unwrap()).unwrap();
    assert_eq!(focus.view, "fine");
    assert_eq!(focus.visible_sample(), Some("S013"));
    assert_eq!(titles(group(seed, "findings")), ["F-042", "F-057"]);
    let dataset = &group(seed, "data").children[0];
    assert_eq!(dataset.title, "D-031@1");
    assert_eq!(dataset.target, TreeTarget::Dataset("seed-grid".into()));
    assert_eq!(titles(dataset), ["coarse", "fine"]);
    assert_eq!(
        dataset.children[1].target,
        TreeTarget::View("seed-grid".into(), "fine".into())
    );
    let sources = group(seed, "sources");
    assert_eq!(sources.children.len(), 1);
    assert_eq!(sources.children[0].title, "seed-data");
    assert_eq!(
        sources.children[0].target,
        TreeTarget::Binding("seed".into(), "seed-data".into(), ".".into())
    );
    assert!(sources.children[0].children.is_empty());
}

#[test]
fn annotated_contract_without_history_still_projects_its_claim_and_views() {
    let w = Workspace::load(ANNOTATED.into(), &mapping(EXPERIMENT_MAP)).unwrap();
    let rows = build(&w);
    let seed = study(&rows, "seed");
    assert_eq!(
        titles(seed),
        [
            "Questions",
            "Claims",
            "Experiments",
            "Data",
            "Folders and references"
        ]
    );
    assert_eq!(titles(group(seed, "experiments")), ["seed-grid"]);
    assert_eq!(titles(group(seed, "claims")), ["C-017@2"]);
    assert_eq!(titles(&group(seed, "data").children[0]), ["coarse", "fine"]);
}

#[test]
fn unavailable_sources_keep_declarations_and_never_fill_missing_history() {
    let mut map = mapping(EXPERIMENT_MAP);
    let temp = tempfile::tempdir().unwrap();
    let seed = map.get_mut("seed-data").unwrap();
    for name in ["manifest.json", "seed.csv"] {
        fs::copy(seed.path.join(name), temp.path().join(name)).unwrap();
    }
    seed.path = temp.path().to_owned();
    map.remove("synapse-data");
    let w = Workspace::load(HISTORY.into(), &map).unwrap();
    assert!(matches!(
        w.view.experiments["seed-grid"].history,
        Some(HistoryProjection::Unavailable { .. })
    ));
    let rows = build(&w);
    let seed = study(&rows, "seed");
    assert_eq!(titles(group(seed, "experiments")), ["seed-grid"]);
    assert_eq!(titles(group(seed, "claims")), ["C-017@2"]);
    assert_eq!(titles(group(seed, "data")), ["D-031@1"]);
    assert!(seed
        .children
        .iter()
        .all(|row| !matches!(&row.target, TreeTarget::Group(_, group) if group == "findings")));
    let synapse = study(&rows, "synapse");
    assert_eq!(
        titles(synapse),
        ["Questions", "Experiments", "Data", "Folders and references"]
    );
    // The listed data stay in the tree while they cannot be read.
    assert_eq!(titles(group(synapse, "data")), ["synapse.csv"]);
    assert_eq!(titles(group(synapse, "questions")), ["Q-budget"]);
    let experiment = &group(synapse, "experiments").children[0];
    assert_eq!(experiment.title, "synapse-budget");
    assert_eq!(
        experiment.summary.as_ref(),
        w.view.experiment_problems.get("synapse-budget")
    );
}

#[test]
fn single_project_keeps_distinct_document_keys_and_shared_measurement_data() {
    let raw = include_str!("../../../../../../docs/examples/peers/research.solution.json");
    let map = include_str!("../../../../../../docs/examples/solution/local.json");
    let w = Workspace::load(raw.into(), &mapping(map)).unwrap();
    let rows = build(&w);
    assert_eq!(rows.len(), 1);
    let study = study(&rows, "latency");
    let claims = group(study, "claims");
    assert_eq!(claims.children.len(), 2);
    let keys: BTreeSet<_> = claims
        .children
        .iter()
        .map(|row| {
            let TreeTarget::Document(key) = &row.target else {
                panic!("expected full document key")
            };
            assert_eq!(w.view.documents[key].id, "C-0013");
            key.as_str()
        })
        .collect();
    assert_eq!(
        keys,
        BTreeSet::from([
            "lab-01/latency/model/study/claims/C-0013.md",
            "lab-01/latency/papers/claims/C-0013.md",
        ])
    );
    let data = group(study, "data");
    assert_eq!(data.children.len(), 1);
    assert_eq!(
        data.children[0].target,
        TreeTarget::Dataset("measurements/series/a/latency.samples.json".into())
    );
    assert!(study
        .children
        .iter()
        .all(|row| !matches!(&row.target, TreeTarget::Group(_, group) if group == "experiments")));
}

#[test]
fn document_titles_fall_back_to_pinned_markdown_then_record_id() {
    let raw = include_str!("../../../../../../docs/examples/peers/research.solution.json");
    let map = include_str!("../../../../../../docs/examples/solution/local.json");
    let mut w = Workspace::load(raw.into(), &mapping(map)).unwrap();
    let record = w
        .view
        .documents
        .get_mut("lab-01/latency/papers/claims/C-0013.md")
        .unwrap();
    record.raw =
        "\u{feff}---\r\nid: C-0013\r\n---\r\n# Tytuł Markdown\r\n\r\nObserwacja w źródle.".into();
    assert_eq!(
        document_text(record),
        (
            "Czas odpowiedzi w serii A".into(),
            Some("Obserwacja w źródle.".into())
        )
    );
    record.fields.remove("title");
    assert_eq!(
        document_text(record),
        ("Tytuł Markdown".into(), Some("Obserwacja w źródle.".into()))
    );
    record.raw = "Obserwacja w źródle.".into();
    assert_eq!(document_text(record), ("Obserwacja w źródle.".into(), None));
    record.raw.clear();
    assert_eq!(document_text(record), ("C-0013".into(), None));
}

#[test]
fn multiple_manifest_paths_share_subtrees_and_preserve_entry_order() {
    let mut manifest = Manifest::parse(ANNOTATED).unwrap();
    let bottom = 24;
    let layer = |depth| vec![format!("right-{depth}"), format!("left-{depth}")];
    manifest.nodes[0].children = layer(0);
    for depth in 0..=bottom {
        for id in layer(depth) {
            manifest.nodes.push(ManifestNode {
                name: id.clone(),
                id,
                kind: Kind::Group,
                children: if depth == bottom {
                    vec!["seed".into(), "synapse".into()]
                } else {
                    layer(depth + 1)
                },
                bindings: vec![],
            });
        }
    }
    let w = Workspace::load(
        serde_json::to_string(&manifest).unwrap(),
        &mapping(EXPERIMENT_MAP),
    )
    .unwrap();
    let rows = build(&w);
    assert_eq!(rows[0].title, "right-0");
    assert_eq!(rows[1].title, "left-0");
    assert!(Arc::ptr_eq(&rows[0].children[0], &rows[1].children[0]));
    assert!(Arc::ptr_eq(&rows[0].children[1], &rows[1].children[1]));
    let mut node = &rows[0];
    for depth in 1..=bottom {
        node = &node.children[0];
        assert_eq!(node.title, format!("right-{depth}"));
    }
    assert_eq!(titles(node), ["SEED", "SYNAPSE"]);
    assert!(matches!(&node.children[0].target, TreeTarget::Study(id) if id == "seed"));
}

#[test]
fn an_experiments_described_data_set_has_one_row_and_another_description_keeps_its_own() {
    let mut map = mapping(EXPERIMENT_MAP);
    let temp = tempfile::tempdir().unwrap();
    let seed = map.get_mut("seed-data").unwrap();
    for name in ["manifest.json", "seed.csv"] {
        fs::copy(seed.path.join(name), temp.path().join(name)).unwrap();
    }
    seed.path = temp.path().to_owned();
    let describe = |name: &str, title: &str, fields: &[&str]| {
        let fields: Vec<_> = fields
            .iter()
            .map(|field| serde_json::json!({"name": field, "type": "string"}))
            .collect();
        let text = serde_json::json!({
            "pulse": "data-v1", "name": name, "title": title,
            "path": format!("{name}.csv"), "format": "csv",
            "schema": {"fields": fields}
        });
        fs::write(
            temp.path().join(format!("{name}.data.json")),
            text.to_string(),
        )
        .unwrap();
    };
    describe("seed", "Seed values", &["id", "s", "observed", "grid"]);
    fs::write(temp.path().join("extra.csv"), "id\nA\n").unwrap();
    describe("extra", "Extra readings", &["id"]);
    let w = Workspace::load(ANNOTATED.into(), &map).unwrap();
    assert!(w.view.declared_data["seed-data/seed.csv"].usable);
    assert!(w.view.declared_data["seed-data/extra.csv"].usable);

    let rows = build(&w);
    let data = group(study(&rows, "seed"), "data");
    assert_eq!(titles(data), ["D-031@1", "Extra readings"]);
    assert_eq!(
        data.children[0].target,
        TreeTarget::Dataset("seed-grid".into())
    );
    assert_eq!(
        data.children[1].target,
        TreeTarget::DeclaredData("seed".into(), "seed-data/extra.csv".into())
    );
}
