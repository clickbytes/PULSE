use super::*;
use crate::{solution::testkit, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};
use pulse::solution::{
    experiment::history::{AuthoredHistory, HistoryProjection},
    Mapping, Workspace,
};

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

/// How many things between the left panel and Details have exactly these words.
fn said_on_page(h: &Harness<'static, PulseApp>, words: &str) -> usize {
    h.query_all_by_label(words)
        .map(|node| node.rect())
        .filter(|rect| rect.left() > 364.0 && rect.right() < 1440.0 - 315.0)
        .count()
}

#[test]
fn every_line_of_a_recorded_path_says_its_relation() {
    let h = map_window(demo(), "seed-grid");
    h.get_by_label("D-031 → RUN-031 · read by");
    h.get_by_label("D-031 → RUN-041 · read by");
    h.get_by_label("RUN-031 → F-042 · gave");
    h.get_by_label("RUN-041 → F-057 · gave");
    h.get_by_label("F-042 → C-017 · supports");
    h.get_by_label("F-057 → C-017 · disagrees");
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
fn a_result_without_its_run_gets_no_line_in_what_affects_what() {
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
    let mut h = map_window(w, "seed-grid");
    testkit::click(&mut h, "What affects what");
    assert!(h.query_by_label_contains("D-031 → F-042").is_none());
    h.get_by_label("D-031 → F-057 · through RUN-041");
    // The result stays on the map, joined to the claim.
    h.get_by_label("F-042 → C-017 · supports");
}

#[test]
fn the_legend_lists_the_kinds_on_the_map() {
    let h = map_window(demo(), "seed-grid");
    for words in [
        "Experiment",
        "Run",
        "Result",
        "Result that disagrees",
        "Claim",
        "Hypothesis",
    ] {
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
fn the_legend_drops_the_kinds_that_the_switch_hides() {
    let mut h = map_window(demo(), "seed-grid");
    let hidden = ["Experiment", "Run", "Data set"];
    for words in hidden.into_iter().chain(["Claim", "Hypothesis"]) {
        assert!(in_legend(&h, words), "{words}");
    }

    testkit::click(&mut h, "Direct neighbours only");
    // Nowhere on the page, so an entry wrapped onto a second line is not missed.
    for words in hidden {
        assert_eq!(said_on_page(&h, words), 0, "{words}");
    }
    for words in ["Result", "Claim", "Hypothesis"] {
        assert_ne!(said_on_page(&h, words), 0, "{words}");
    }

    testkit::click(&mut h, "Show all");
    for words in hidden.into_iter().chain(["Hypothesis"]) {
        assert!(in_legend(&h, words), "{words}");
    }
}

#[test]
fn the_legend_has_no_hypothesis_when_none_is_tested() {
    let w = with_history(|record| {
        record.relations.retain(|relation| relation.role != "tests");
    });
    let h = map_window(w, "seed-grid");
    assert!(h.query_by_label("C-017 → H-03 · tests").is_none());
    assert!(in_legend(&h, "Experiment"));
    assert_eq!(said_on_page(&h, "Hypothesis"), 0);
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

/// The history of `seed-grid` changed in memory.
fn with_history(change: impl FnOnce(&mut AuthoredHistory)) -> Workspace {
    let mut w = demo();
    let experiment = w.view.experiments.get_mut("seed-grid").unwrap();
    let Some(HistoryProjection::Available(record)) = &mut experiment.history else {
        panic!("missing history");
    };
    change(record);
    w
}

fn front(h: &Harness<'static, PulseApp>) -> Option<Page> {
    h.state().model.solution.workbench.segment.page().cloned()
}

/// The one text with these words. The tree on the left names an unwritten hypothesis too, on a
/// row that is a button.
fn in_summary(h: &Harness<'static, PulseApp>, words: &str) {
    h.get_by_role_and_label(egui::Role::Label, words);
}

#[test]
fn the_experiment_is_joined_to_its_runs() {
    let mut h = map_window(demo(), "seed-grid");
    h.get_by_label("EXP-03 → RUN-031 · describes");
    h.get_by_label("EXP-03 → RUN-041 · describes");
    h.get_by_label("Experiment EXP-03");
    h.get_by_role_and_label(egui::Role::Button, "EXP-03");
    point_at(&mut h, "EXP-03");
    assert_eq!(cursor(&h), egui::CursorIcon::PointingHand);
    assert!(h.query_by_label_contains("no page to open").is_none());
    testkit::click(&mut h, "EXP-03");
    assert!(matches!(
        front(&h),
        Some(Page::Explorer(TreeTarget::Experiment(id), _)) if id == "seed-grid"
    ));
}

#[test]
fn the_tested_hypothesis_is_on_the_map() {
    let mut h = map_window(demo(), "seed-grid");
    h.get_by_label("C-017 → H-03 · tests");
    in_summary(&h, "Hypothesis H-03");
    let before = front(&h);
    // H-03 is not written down, so it opens nothing.
    testkit::click(&mut h, "H-03 not written down");
    assert_eq!(front(&h), before);
}

#[test]
fn an_experiment_without_history_has_no_hypothesis() {
    let h = map_window(demo(), "synapse-budget");
    h.get_by_label("No declared findings for this revision.");
    assert!(h.query_by_label_contains("· tests").is_none());
    assert!(h.query_by_label_contains("· describes").is_none());
    assert!(h.query_by_label("tests").is_none());
}

#[test]
fn a_claim_with_no_result_still_lists_what_it_tests() {
    let w = with_history(|record| record.runs.clear());
    assert!(paths(&w.view.experiments["seed-grid"]).is_empty());
    let h = map_window(w, "seed-grid");
    h.get_by_label("No declared findings for this revision.");
    h.get_by_label("tests");
    in_summary(&h, "Hypothesis H-03");
}

#[test]
fn neighbours_only_hides_data_runs_and_experiment() {
    const HIDDEN: [&str; 6] = [
        "D-031 → RUN-031 · read by",
        "RUN-031 → F-042 · gave",
        "EXP-03 → RUN-031 · describes",
        "EXP-03 → RUN-041 · describes",
        "D-031 seed.csv",
        "EXP-03",
    ];
    const KEPT: [&str; 3] = [
        "F-042 → C-017 · supports",
        "F-057 → C-017 · disagrees",
        "C-017 → H-03 · tests",
    ];
    let mut h = map_window(demo(), "seed-grid");
    for words in HIDDEN.into_iter().chain(KEPT) {
        assert!(h.query_by_label(words).is_some(), "{words}");
    }

    testkit::click(&mut h, "Direct neighbours only");
    for words in HIDDEN {
        assert!(h.query_by_label(words).is_none(), "{words}");
    }
    for words in KEPT {
        assert!(h.query_by_label(words).is_some(), "{words}");
    }

    testkit::click(&mut h, "Show all");
    for words in HIDDEN.into_iter().chain(KEPT) {
        assert!(h.query_by_label(words).is_some(), "{words}");
    }
}

const UNWRITTEN: &str = "Not written down: the history only names it, so there is no page to open.";

/// Rests the pointer on a thing for a second, long enough for its hover text.
fn point_at(h: &mut Harness<'static, PulseApp>, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run();
    h.get_by_label(label).hover();
    h.run_steps(60);
}

fn cursor(h: &Harness<'static, PulseApp>) -> egui::CursorIcon {
    h.output().platform_output.cursor_icon
}

#[test]
fn a_hypothesis_with_no_page_says_why_and_takes_no_click() {
    let mut h = map_window(demo(), "seed-grid");
    h.get_by_role_and_label(egui::Role::Label, "H-03 not written down");
    assert!(h.query_by_label(UNWRITTEN).is_none());
    point_at(&mut h, "H-03 not written down");
    h.get_by_label(UNWRITTEN);
    assert_ne!(cursor(&h), egui::CursorIcon::PointingHand);

    let before = front(&h);
    let tabs = h.state().model.solution.workbench.tabs.clone();
    testkit::click(&mut h, "H-03 not written down");
    assert_eq!(front(&h), before);
    assert_eq!(h.state().model.solution.workbench.tabs, tabs);
}

#[test]
fn the_line_to_an_unwritten_hypothesis_takes_no_click() {
    let mut h = map_window(demo(), "seed-grid");
    h.get_by_role_and_label(egui::Role::Label, "C-017 → H-03 · tests");
    point_at(&mut h, "C-017 → H-03 · tests");
    h.get_by_label(UNWRITTEN);
    let before = front(&h);
    let tabs = h.state().model.solution.workbench.tabs.clone();
    testkit::click(&mut h, "C-017 → H-03 · tests");
    assert_eq!(front(&h), before);
    assert_eq!(h.state().model.solution.workbench.tabs, tabs);

    h.get_by_role_and_label(egui::Role::Button, "F-042 → C-017 · supports");
    testkit::click(&mut h, "F-042 → C-017 · supports");
    assert!(matches!(
        front(&h),
        Some(Page::Finding(_, id)) if id == "F-042"
    ));
}
