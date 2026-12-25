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
