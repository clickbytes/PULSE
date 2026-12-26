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

#[test]
fn the_head_counts_what_it_was_given_and_names_the_described_runs() {
    let w = example();
    let summary = Summary::read(Lang(false), &w, None, None, (4, 0), None);
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(850., 700.))
        .build_ui_state(
            move |ui, wanted: &mut bool| *wanted |= show(ui, Lang(false), &summary, &mut |_| {}),
            false,
        );
    h.get_by_label("Your lab: SEED + SYNAPSE · projects: 2");
    h.get_by_label("4 things are missing");
    h.get_by_label("0 need your decision");
    h.get_by_label("Checks out of date: not known, no check database is open");
    h.get_by_label_contains("waiting for your judgement");
    h.get_by_label("These runs are only described; PULSE did not run them: RUN-031, RUN-041.");
    assert!(!*h.state());
    h.get_by_label("Show what needs attention").click();
    h.run();
    assert!(*h.state());
}
