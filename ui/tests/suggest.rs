//! The suggestions dropdown under the header's filter field.
mod support;
use eframe::egui::{self, Key};
use egui_kittest::kittest::Queryable;
use pulse_ui::DockExt;
use support::{window, Win};

fn type_text(w: &mut Win, text: &str) {
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text(text.to_string()));
    w.settle();
}

fn set_filter(w: &mut Win, text: &str) {
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text(text.to_owned()));
    w.settle();
    w.key(Key::Enter);
}

/// The first record of the outline with a title, and a fragment of that title.
fn titled(w: &Win) -> (String, String) {
    let (_, o) = w.h.state().model.outline.as_ref().expect("outline");
    let item = o
        .as_ref()
        .unwrap()
        .groups
        .iter()
        .flat_map(|g| &g.items)
        .find(|i| i.id == "C-0012")
        .expect("C-0012");
    (item.id.clone(), item.title.clone())
}

#[test]
fn a_title_fragment_lists_the_record_and_down_enter_selects_it() {
    let mut w = window();
    let (id, title) = titled(&w);
    type_text(&mut w, &title);
    assert!(w.has(&format!("Suggestion {id}")));
    w.key(Key::ArrowDown);
    w.key(Key::Enter);
    let selected = w.h.state().model.ui.selected.clone();
    assert_eq!(selected.as_deref(), Some(id.as_str()));
    assert!(!w.has(&format!("Suggestion {id}")));
}

#[test]
fn a_click_on_a_suggestion_selects_it() {
    let mut w = window();
    let (id, title) = titled(&w);
    type_text(&mut w, &title);
    w.h.get_by_label(&format!("Suggestion {id}")).click();
    w.settle();
    let selected = w.h.state().model.ui.selected.clone();
    assert_eq!(selected.as_deref(), Some(id.as_str()));
}

#[test]
fn enter_without_a_chosen_item_is_unchanged() {
    let mut w = window();
    w.select("C-0012");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("C-0012"));
}

#[test]
fn escape_closes_the_popup() {
    let mut w = window();
    type_text(&mut w, "C-0012");
    assert!(w.has("Suggestion C-0012"));
    w.key(Key::Escape);
    assert!(!w.has("Suggestion C-0012"));
}

#[test]
fn escape_restores_the_existing_queue_filter_after_temporary_search() {
    let mut w = window();
    set_filter(&mut w, "Q-0001");
    assert_eq!(w.h.state().model.ui.filter.text, "Q-0001");

    type_text(&mut w, "C-0013");
    assert_eq!(w.h.state().model.filter_text, "C-0013");
    assert_eq!(w.h.state().model.ui.filter.text, "C-0013");
    w.key(Key::Escape);

    assert_eq!(w.h.state().model.filter_text, "Q-0001");
    assert_eq!(w.h.state().model.ui.filter.text, "Q-0001");
}

#[test]
fn blurring_temporary_search_keeps_the_live_filter() {
    let mut w = window();
    set_filter(&mut w, "Q-0001");
    type_text(&mut w, "C-0013");
    w.h.query_all_by_label("History")
        .next()
        .expect("History tab")
        .click();
    w.settle();

    assert_eq!(w.h.state().model.filter_text, "C-0013");
    assert_eq!(w.h.state().model.ui.filter.text, "C-0013");
    assert!(!w.has("Suggestion C-0013"));
}

#[test]
fn reopening_ctrl_k_keeps_the_original_filter_snapshot() {
    let mut w = window();
    set_filter(&mut w, "Q-0001");
    type_text(&mut w, "C-0013");
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text("I-0002".to_owned()));
    w.settle();
    w.key(Key::Escape);

    assert_eq!(w.h.state().model.filter_text, "Q-0001");
    assert_eq!(w.h.state().model.ui.filter.text, "Q-0001");
}

#[test]
fn shift_enter_restores_the_filter_and_keeps_selection() {
    let mut w = window();
    set_filter(&mut w, "Q-0001");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));

    type_text(&mut w, "C-0013");
    w.key(Key::ArrowDown);
    w.h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Enter);
    w.settle();

    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert_eq!(w.h.state().model.filter_text, "Q-0001");
    assert_eq!(w.h.state().model.ui.filter.text, "Q-0001");
    assert!(w.h.state().dock.find_record("C-0013").is_some());
}

#[test]
fn a_command_runs_from_the_list() {
    let mut w = window();
    type_text(&mut w, "toggle ready");
    assert!(w.has("Command toggle ready filter"));
    w.key(Key::ArrowDown);
    w.key(Key::Enter);
    let m = &w.h.state().model;
    assert!(m.ui.filter.only_ready);
    assert_eq!(m.ui.filter.text, "");
}

#[test]
fn command_activation_restores_the_existing_queue_filter() {
    let mut w = window();
    set_filter(&mut w, "Q-0001");
    type_text(&mut w, "toggle ready");
    w.key(Key::ArrowDown);
    w.key(Key::Enter);

    assert!(w.h.state().model.ui.filter.only_ready);
    assert_eq!(w.h.state().model.filter_text, "Q-0001");
    assert_eq!(w.h.state().model.ui.filter.text, "Q-0001");
}

#[test]
fn enter_without_a_highlight_commits_the_normal_record_query() {
    let mut w = window();
    type_text(&mut w, "Q-0001");
    w.key(Key::Enter);

    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert_eq!(w.h.state().model.ui.filter.text, "Q-0001");
}

#[test]
fn clicking_a_suggestion_uses_the_live_query_as_the_normal_filter() {
    let mut w = window();
    set_filter(&mut w, "Q-0002");
    type_text(&mut w, "Q-0001");
    w.h.get_by_label("Suggestion Q-0001").click();
    w.settle();

    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert_eq!(w.h.state().model.ui.filter.text, "Q-0001");
}

#[test]
fn an_empty_filtered_queue_explains_the_zero_rows_without_hiding_navigation() {
    let mut w = window();
    type_text(&mut w, "no-match-for-this-queue");
    w.key(Key::Enter);

    let queue =
        w.h.state()
            .model
            .queue_view()
            .expect("queue answer")
            .as_ref()
            .expect("queue result");
    assert!(queue.rows.is_empty());
    assert!(queue.total > 0);
    assert!(w
        .h
        .query_all_by_label_contains("0 shown of")
        .next()
        .is_some());
    assert!(w
        .h
        .query_all_by_label_contains("No queue items match the current filters")
        .next()
        .is_some());
    assert!(w.has("Queue"));
    assert!(w.has("Explorer"));
}

#[test]
fn a_revision_change_discards_the_highlighted_suggestion() {
    let mut w = window();
    type_text(&mut w, "I-0002");
    w.key(Key::ArrowDown);
    assert!(w.has("Suggestion I-0002"));

    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    assert_eq!(
        w.h.state().model.ui.revision_label.as_deref(),
        Some("9444f6d^")
    );
    w.settle();
    assert!(!w.has("Suggestion I-0002"));

    w.h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Enter);
    w.settle();
    assert_ne!(w.h.state().model.ui.selected.as_deref(), Some("I-0002"));
    assert!(w.h.state().dock.find_record("I-0002").is_none());
}
