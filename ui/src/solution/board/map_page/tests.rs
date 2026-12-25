use super::*;
use crate::{solution::testkit, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};
use pulse::solution::{experiment::history::HistoryProjection, Mapping, Workspace};

fn demo() -> Workspace {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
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
fn every_declared_result_is_a_path_from_its_run_to_the_claim() {
    let w = demo();
    let found = paths(&w.view.experiments["seed-grid"]);
    let told: Vec<_> = found
        .iter()
        .map(|path| {
            let run = path
                .run
                .as_ref()
                .map(|(id, points, _)| (id.as_str(), *points));
            (path.finding.as_str(), path.role.as_str(), run)
        })
        .collect();
    assert_eq!(
        told,
        [
            ("F-042", "supports", Some(("RUN-031", 9))),
            ("F-057", "challenges", Some(("RUN-041", 17))),
        ]
    );
}

/// The window on the map of one experiment.
fn map_window(w: Workspace, experiment: &str) -> Harness<'static, PulseApp> {
    let location = claim_compare::location(&w.view.experiments[experiment]);
    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(w), false);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(20)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    testkit::settle(&mut h);
    let workbench = &mut h.state_mut().model.solution.workbench;
    workbench.open(Page::Workspace(PageKind::Graph, location), None);
    h.run();
    h
}

/// Whether the legend says this: its entries stand on the line of its first one.
fn in_legend(h: &Harness<'static, PulseApp>, words: &str) -> bool {
    // The Details panel on the right is not part of the page.
    let on_page = |rect: &egui::Rect| rect.right() < 1440.0 - 315.0;
    let line = h
        .query_all_by_label("Data set")
        .map(|node| node.rect())
        .find(|rect| on_page(rect))
        .expect("the legend")
        .center()
        .y;
    h.query_all_by_label(words)
        .map(|node| node.rect())
        .any(|rect| on_page(&rect) && (rect.center().y - line).abs() < 1.0)
}

#[test]
fn every_line_of_a_recorded_path_says_its_relation() {
    let h = map_window(demo(), "seed-grid");
    h.get_by_label("D-031 → RUN-031 · read by");
    h.get_by_label("D-031 → RUN-041 · read by");
    h.get_by_label("RUN-031 → F-042 · gave");
    h.get_by_label("RUN-041 → F-057 · gave");
    h.get_by_label("F-042 → C-017 · supports");
    h.get_by_label("F-057 → C-017 · challenges");
}

#[test]
fn a_result_without_its_run_is_joined_to_the_data_by_a_line_with_no_word() {
    let mut w = demo();
    let experiment = w.view.experiments.get_mut("seed-grid").unwrap();
    let Some(HistoryProjection::Available(record)) = &mut experiment.history else {
        panic!("missing history");
    };
    let run = record
        .runs
        .iter_mut()
        .find(|run| run.finding == "F-042")
        .unwrap();
    run.view = "not in the data set".into();
    let h = map_window(w, "seed-grid");
    assert!(h.query_by_label_contains("D-031 → F-042").is_none());
    assert!(h.query_by_label_contains("→ F-042 · gave").is_none());
    h.get_by_label("F-042 → C-017 · supports");
    h.get_by_label("RUN-041 → F-057 · gave");
}

#[test]
fn the_legend_lists_the_kinds_on_the_map() {
    let h = map_window(demo(), "seed-grid");
    for words in ["Run", "Result", "Result that disagrees", "Claim"] {
        assert!(in_legend(&h, words), "{words}");
    }

    let mut w = demo();
    let experiment = w.view.experiments.get_mut("seed-grid").unwrap();
    let Some(HistoryProjection::Available(record)) = &mut experiment.history else {
        panic!("missing history");
    };
    let against = record
        .relations
        .iter_mut()
        .find(|relation| relation.source == "F-057")
        .unwrap();
    against.role = "supports".into();
    let h = map_window(w, "seed-grid");
    assert!(in_legend(&h, "Result"));
    assert!(h.query_by_label("Result that disagrees").is_none());
}

#[test]
fn the_history_button_opens_the_history_of_the_claim() {
    let h = map_window(demo(), "synapse-budget");
    assert!(h.query_by_label("History of this claim").is_none());

    let mut h = map_window(demo(), "seed-grid");
    testkit::click(&mut h, "History of this claim");
    let page = h.state().model.solution.workbench.segment.page();
    assert!(matches!(
        page,
        Some(Page::Workspace(PageKind::History, location))
            if location.experiment.as_ref().is_some_and(|focus| focus.id == "seed-grid")
    ));
}
