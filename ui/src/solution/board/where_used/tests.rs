use super::*;
use pulse::solution::{Document, Mapping, Mention, Workspace};
use std::{collections::BTreeMap, fs, path::Path};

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
            (Group::Attention, 5),
            (Group::Checks, 2),
        ]
    );
    assert_eq!(
        summary(Lang(false), &found),
        "Where C-017 is used in SEED · 11 references in 4 groups"
    );
    // The example records no `covers`, so there is no row about a range (D48).
    assert!(!group(&found, Group::Attention)
        .iter()
        .any(|item| item.name.contains("about a range")));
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

fn counts(found: &Found) -> Vec<(Group, usize)> {
    found
        .groups
        .iter()
        .map(|(group, items)| (*group, items.len()))
        .collect()
}

fn group(found: &Found, wanted: Group) -> &[Item] {
    let held = found.groups.iter().find(|(group, _)| *group == wanted);
    &held.expect("the group").1
}

/// Adds a record of the project `seed`, as if a file had it. Returns its key.
fn write_down(w: &mut Workspace, id: &str, path: &str, links: &[&str]) -> String {
    let key = format!("seed/seed-data/{path}");
    let links = links
        .iter()
        .map(|to| {
            let mention = Mention::Resolved { key: (*to).into() };
            ((*to).to_owned(), mention)
        })
        .collect();
    let document = Document {
        node: "seed".into(),
        repo: "seed-data".into(),
        path: path.into(),
        id: id.into(),
        kind: "note".into(),
        fields: BTreeMap::new(),
        raw: String::new(),
        links,
        measurement: None,
    };
    w.view.documents.insert(key.clone(), document);
    key
}

#[test]
fn a_hypothesis_that_is_not_written_down_lists_the_claim_that_tests_it() {
    let w = example();
    for typed in ["H-03", "h-03"] {
        let found = find(Lang(false), &w, None, None, "seed", typed).unwrap();
        assert_eq!(found.id, "H-03");
        assert_eq!(
            counts(&found),
            [
                (Group::Written, 1),
                (Group::Links, 1),
                (Group::Attention, 1),
            ]
        );
        let written = &group(&found, Group::Written)[0];
        assert_eq!(written.name, "Hypothesis H-03");
        assert_eq!(
            written.second,
            "named in the history file, not written down"
        );
        assert!(written.described);
        let link = &group(&found, Group::Links)[0];
        assert_eq!(link.name, "Claim C-017 tests H-03");
        assert_eq!(link.second, "one observable only");
        assert!(group(&found, Group::Attention)[0]
            .name
            .contains("Hypothesis H-03"));
        assert!(found
            .groups
            .iter()
            .flat_map(|(_, items)| items)
            .all(|item| item.open.is_some()));
        assert!(matches!(written.open, Some(Page::Claim(_))));
        assert!(matches!(link.open, Some(Page::Claim(_))));
    }
}

#[test]
fn a_question_id_lists_its_experiment_and_claim() {
    let w = example();
    let found = find(Lang(false), &w, None, None, "seed", "q-grid").unwrap();
    assert_eq!(counts(&found), [(Group::Written, 1), (Group::Links, 2)]);
    let written = &group(&found, Group::Written)[0];
    assert_eq!(written.name, "Question Q-grid");
    assert!(written.second.starts_with("Does evaluating"));
    let links = group(&found, Group::Links);
    assert_eq!(links[0].name, "Experiment seed-grid");
    assert_eq!(links[1].name, "Claim C-017");
    assert!(matches!(links[1].open, Some(Page::Claim(_))));
    assert!(written.open.is_some() && links.iter().all(|item| item.open.is_some()));
}

#[test]
fn a_written_hypothesis_lists_the_claims_that_test_it() {
    let mut w = example();
    write_down(&mut w, "H-03", "hypotheses/H-03.md", &[]);
    let found = find(Lang(false), &w, None, None, "seed", "H-03").unwrap();
    let written = &group(&found, Group::Written)[0];
    assert_eq!(written.name, "H-03");
    assert_eq!(written.second, "seed-data/hypotheses/H-03.md");
    let links = group(&found, Group::Links);
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].name, "Claim C-017 tests H-03");
    assert!(matches!(links[0].open, Some(Page::Claim(_))));
}

#[test]
fn a_question_written_as_a_record_comes_up_as_the_record_with_its_experiments() {
    let mut w = example();
    let note = write_down(&mut w, "N-1", "notes/N-1.md", &[]);
    write_down(&mut w, "Q-grid", "questions/Q-grid.md", &[&note]);
    let found = find(Lang(false), &w, None, None, "seed", "Q-grid").unwrap();
    let written = &group(&found, Group::Written)[0];
    assert_eq!(written.name, "Q-grid");
    assert_eq!(written.second, "seed-data/questions/Q-grid.md");
    let links: Vec<_> = group(&found, Group::Links)
        .iter()
        .map(|item| (item.name.as_str(), item.second.as_str()))
        .collect();
    assert_eq!(links.len(), 3, "{links:?}");
    assert_eq!(links[0].1, "mentioned in it");
    assert_eq!(links[1], ("Experiment seed-grid", "asks this question"));
    assert_eq!(links[2].0, "Claim C-017");
}
