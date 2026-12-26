use super::*;
use pulse::solution::{Mapping, Workspace};
use std::path::Path;

const EN: Lang = Lang(false);

fn demo() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

#[test]
fn a_declared_result_names_its_sources_its_rule_and_its_limits() {
    let w = demo();
    let key = ClaimKey::new(&w.view.experiments["seed-grid"]);
    let facts = facts(&w, EN, &key, "F-057").unwrap();
    let names: Vec<_> = facts.sources.iter().map(|source| source.name).collect();
    assert_eq!(names, ["Method", "Rule", "Data", "Run", "Result"]);
    assert!(facts.sources[..4]
        .iter()
        .all(|source| source.page.is_some()));
    // The last row names the result whose page this is, so it leads nowhere.
    assert_eq!(facts.sources[4].label, "F-057");
    assert!(facts.sources[4].page.is_none());
    assert_eq!(facts.sources[3].label, "Run RUN-041 · only described");
    assert!(
        facts
            .repeat
            .starts_with("Take the 17 points of the view fine."),
        "{}",
        facts.repeat
    );
    assert!(facts
        .limits
        .iter()
        .any(|line| line == "The points are made-up test data."));
    let Page::Workspace(PageKind::Data, location) = &facts.data else {
        panic!("not the measurements page: {:?}", facts.data);
    };
    let focus = location.experiment.as_ref().unwrap();
    assert_eq!(
        (focus.view.as_str(), focus.sample.as_deref()),
        ("fine", Some("S013"))
    );
}

#[test]
fn a_result_no_run_gave_has_no_section() {
    let w = demo();
    let key = ClaimKey::new(&w.view.experiments["seed-grid"]);
    assert!(facts(&w, EN, &key, "F-999").is_none());
}
