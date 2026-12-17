//! The Explorer tab (the prototype's left column): its sections, the add row and the badges.
mod support;
use eframe::egui::vec2;
use egui_kittest::kittest::Queryable;
use support::{window, window_stable};

#[test]
fn the_explorer_shows_its_sections() {
    let w = window_stable("explorer_sections", vec2(1280.0, 800.0));
    for label in [
        "PROJECTS \u{b7} 1",
        "HALF-LIFE-3 \u{b7} RECORDS \u{b7} 98",
        "questions (10)",
        "KNOWLEDGE",
        "Needs author",
        "Ready",
        "Add project",
    ] {
        assert!(w.has(label), "no label {label:?}");
    }
    assert!(w
        .h
        .query_all_by_label_contains("RECORDS \u{b7} 98")
        .next()
        .is_some());
}

/// The window's repository is not in the project list, yet the Projects section shows it first,
/// under its folder name, the count includes that row, and the list's text no longer says there
/// are no projects.
#[test]
fn the_open_project_heads_the_projects_when_not_listed() {
    let w = window();
    assert!(w.h.state().model.project_scan.entries.is_empty());
    assert!(w.has("half-life-3"));
    assert!(w.has("PROJECTS \u{b7} 1"));
    assert!(!w.has("No projects in the list. Ctrl+O adds them."));
    assert!(w.has("Ctrl+O adds more projects."));
}

#[test]
fn add_project_asks_for_the_projects_dialog() {
    let mut w = window_stable("explorer_add_project", vec2(1280.0, 800.0));
    assert!(!w.h.state().model.open_dialog);
    w.h.get_by_label("Add project").click();
    w.h.run();
    assert!(w.h.state().model.open_dialog);
}

/// The badges show the counts of the unfiltered queue, the numbers the Queue's chips show.
#[test]
fn the_knowledge_badges_count_the_unfiltered_queue() {
    let mut w = window_stable("explorer_badges", vec2(1280.0, 800.0));
    w.settle();
    let base = w.h.state().model.base.as_ref().map(|(_, a)| a.clone());
    let Some(Ok(view)) = base else {
        panic!("the base queue has not answered");
    };
    let author = view
        .rows
        .iter()
        .filter(|r| r.needs.iter().any(|n| n == "author"))
        .count();
    let ready = view.rows.iter().filter(|r| r.ready).count();
    assert!(w.h.query_all_by_label(&author.to_string()).next().is_some());
    assert!(w.h.query_all_by_label(&ready.to_string()).next().is_some());
}

/// With no repository open and no saved project, no row is shown, so the list says so.
#[test]
fn an_empty_list_with_no_open_project_says_so() {
    let mut w = window();
    w.h.state_mut().model.repo = None;
    w.h.run();
    assert!(w.h.state().model.project_scan.entries.is_empty());
    assert!(w.has("PROJECTS \u{b7} 0"));
    assert!(w.has("No projects in the list. Ctrl+O adds them."));
}
