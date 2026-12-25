use super::*;
use pulse::solution::{Mapping, Workspace};
use serde_json::Value;
use std::path::Path;

fn load(change: impl FnOnce(&mut Value)) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let example = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(example.join("local.json")).unwrap()).unwrap();
    for mount in mapping.values_mut() {
        mount.path = root.join(&mount.path);
    }
    let mut manifest: Value =
        serde_json::from_slice(&std::fs::read(example.join("named.solution.json")).unwrap())
            .unwrap();
    change(&mut manifest);
    Workspace::load(manifest.to_string(), &mapping).unwrap()
}

fn claim(w: &Workspace) -> TreeTarget {
    TreeTarget::Claim(ClaimKey::new(&w.view.experiments["seed-grid"]))
}

fn find<'a>(nodes: impl IntoIterator<Item = &'a Node>, target: &TreeTarget) -> Option<&'a Node> {
    for node in nodes {
        if &node.target == target {
            return Some(node);
        }
        if let Some(found) = find(node.children.iter().map(Arc::as_ref), target) {
            return Some(found);
        }
    }
    None
}

#[test]
fn a_written_name_titles_the_row_and_the_id_stays_beside_it() {
    let w = load(|_| {});
    let roots = topic::build(&w);
    let row = find(&roots, &claim(&w)).unwrap();
    assert_eq!(row.title, "Follows exp(s) within 0.2%");
    assert_eq!(row.code.as_deref(), Some("C-017@2"));
    assert!(row.summary.as_deref().unwrap().contains("0.2% away"));
    let unnamed = find(&roots, &TreeTarget::Experiment("synapse-budget".into())).unwrap();
    assert_eq!(unnamed.title, "synapse-budget");
    assert_eq!(unnamed.code, None);
}

#[test]
fn claim_words_written_for_another_version_are_not_shown() {
    let w = load(|manifest| manifest["experiments"][0]["claim"]["revision"] = 1.into());
    let naming = naming(&w, &claim(&w));
    assert_eq!((naming.name, naming.summary), (None, None));
    assert_eq!(naming.written_for, Some(1));
}

#[test]
fn a_named_run_result_and_data_set_title_their_rows() {
    let w = load(|_| {});
    let roots = topic::build(&w);
    let experiment = &w.view.experiments["seed-grid"];
    let key = ClaimKey::new(experiment);
    let mut rows = vec![(
        TreeTarget::Dataset("seed-grid".into()),
        "Made-up values compared with exp(s)",
        "D-031@1",
    )];
    for (run, target) in lineage::experiment_runs(experiment) {
        let (check, result) = match run.id.as_str() {
            "RUN-031" => (
                "Coarse check, every second point",
                "Coarse points stay within the limit",
            ),
            "RUN-041" => (
                "Fine check, every point",
                "Fine points: S013 is over the limit",
            ),
            other => panic!("unexpected run {other}"),
        };
        rows.push((TreeTarget::Run(key.clone(), target), check, &run.id));
        let finding = TreeTarget::Finding(key.clone(), run.finding.clone());
        rows.push((finding, result, &run.finding));
    }
    assert_eq!(rows.len(), 5);
    for (target, name, code) in rows {
        let row = find(&roots, &target).unwrap();
        assert_eq!(row.title, name);
        assert_eq!(row.code.as_deref(), Some(code));
    }
}

#[test]
fn an_unnamed_run_result_and_data_set_keep_their_codes_as_titles() {
    let w = load(|manifest| {
        let experiment = manifest["experiments"][0].as_object_mut().unwrap();
        for field in ["runs", "results", "data"] {
            experiment.remove(field);
        }
    });
    let roots = topic::build(&w);
    let experiment = &w.view.experiments["seed-grid"];
    let key = ClaimKey::new(experiment);
    let data = find(&roots, &TreeTarget::Dataset("seed-grid".into())).unwrap();
    assert_eq!((data.title.as_str(), &data.code), ("D-031@1", &None));
    for (run, target) in lineage::experiment_runs(experiment) {
        let row = find(&roots, &TreeTarget::Run(key.clone(), target)).unwrap();
        assert_eq!((&row.title, &row.code), (&run.id, &None));
        let finding = TreeTarget::Finding(key.clone(), run.finding.clone());
        let row = find(&roots, &finding).unwrap();
        assert_eq!((&row.title, &row.code), (&run.finding, &None));
    }
}

#[test]
fn the_question_and_the_experiment_are_titled_by_their_names() {
    let w = load(|_| {});
    let roots = topic::build(&w);
    for (target, name, code) in [
        (
            TreeTarget::Question("seed-grid".into()),
            "Do the points in between change the answer?",
            "Q-grid",
        ),
        (
            TreeTarget::Experiment("seed-grid".into()),
            "Coarse and fine grid compared",
            "seed-grid",
        ),
    ] {
        let row = find(&roots, &target).unwrap();
        assert_eq!(row.title, name);
        assert_eq!(row.code.as_deref(), Some(code));
    }
}
