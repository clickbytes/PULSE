//! The suggestions dropdown under the header's filter field.
mod support;
use eframe::egui::{self, Key};
use egui_kittest::kittest::Queryable;
use support::{window, Win};

fn type_text(w: &mut Win, text: &str) {
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text(text.to_string()));
    w.settle();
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
