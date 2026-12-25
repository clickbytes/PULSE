use super::*;
use pulse::solution::{Mapping, Workspace};
use std::{fs, path::Path};

fn example() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

#[test]
fn a_claim_id_lists_its_places_in_the_open_project_and_names_the_other() {
    let w = example();
    let found = find(Lang(false), &w, None, None, "seed", "c-017").unwrap();
    let counts: Vec<_> = found
        .groups
        .iter()
        .map(|(group, items)| (*group, items.len()))
        .collect();
    assert_eq!(
        counts,
        [
            (Group::Written, 1),
            (Group::Links, 3),
            (Group::Attention, 6),
            (Group::Checks, 2),
        ]
    );
    assert_eq!(
        summary(Lang(false), &found),
        "Where C-017 is used in SEED · 12 references in 4 groups"
    );
    assert_eq!(found.others.len(), 1);
    assert_eq!(found.others[0].0, "SYNAPSE");
    assert!(found
        .groups
        .iter()
        .flat_map(|(_, i)| i)
        .all(|i| i.open.is_some()));
    assert!(find(Lang(false), &w, None, None, "seed", "nothing").is_none());
}
