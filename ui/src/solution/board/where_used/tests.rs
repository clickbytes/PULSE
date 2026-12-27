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

#[test]
fn each_role_reads_the_right_way_round_from_the_claim_and_from_the_result() {
    let w = example();
    let exp = &w.view.experiments["seed-grid"];
    let said = |l: Lang, thing: Thing<'_>| {
        links(l, &w, None, &thing)
            .into_iter()
            .map(|item| item.name)
            .collect::<Vec<_>>()
    };
    let has = |names: &[String], name: &str| {
        assert!(names.iter().any(|held| held == name), "{name}: {names:?}");
    };
    for (l, supports, disagrees, tests) in [
        (
            Lang(false),
            "Result F-042 supports claim C-017",
            "Result F-057 disagrees with claim C-017",
            "Claim C-017 tests H-03",
        ),
        (
            Lang(true),
            "Wynik F-042 wspiera teza C-017",
            "Wynik F-057 nie zgadza się z teza C-017",
            "Teza C-017 sprawdza H-03",
        ),
    ] {
        let claim = said(l, Thing::Claim(exp));
        for name in [supports, disagrees, tests] {
            has(&claim, name);
        }
        has(&said(l, Thing::Finding(exp, "F-042")), supports);
        has(&said(l, Thing::Finding(exp, "F-057")), disagrees);
    }
}
