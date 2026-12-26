use super::*;
use egui_kittest::{kittest::Queryable, Harness};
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

fn page(project: &'static str) -> Harness<'static, Option<Page>> {
    let w = example();
    let rows = problems::collect(&w, None, None, Lang(false));
    Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(850., 1000.))
        .build_ui_state(
            move |ui, opened: &mut Option<Page>| {
                if let Some(Choice::Open(page, _)) = show(ui, Lang(false), &w, &rows, project) {
                    *opened = Some(page);
                }
            },
            None,
        )
}

#[test]
fn the_point_over_its_budget_is_said_in_milliseconds_and_opens_there() {
    let mut h = page("synapse");
    h.get_by_label("What the data says");
    h.get_by_label("Other points within the limit: 2");
    h.get_by_label("synapse.csv · points: 3");
    assert!(h.query_by_label_contains("seed.csv").is_none());
    h.get_by_label("S002: took 16 ms, allowed 12 ms").click();
    h.run();
    let Some(Page::Workspace(PageKind::Data, location)) = h.state() else {
        panic!("the point did not open");
    };
    let focus = location.experiment.as_ref().unwrap();
    assert_eq!(focus.id, "synapse-budget");
    assert_eq!(focus.visible_sample(), Some("S002"));
}

#[test]
fn the_seed_project_shows_its_own_data_and_what_waits() {
    let h = page("seed");
    h.get_by_label("seed.csv · points: 17");
    h.get_by_label("Needs your decision");
    // The claim's state is a pill by the page title, not a second one under the claim.
    assert!(h
        .query_by_label("C-017, version 2: a result disagrees")
        .is_none());
    h.get_by_label("Show its files: seed-data");
    assert!(h.query_by_label_contains("synapse.csv").is_none());
}
