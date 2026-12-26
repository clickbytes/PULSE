//! The top bar, the search dialog and the revision picker of the repository face (issue #54). The
//! first half repeats the checks of `suggest.rs`, which the old window keeps.
mod repo_support;
mod support;

use eframe::egui::{self, accesskit::Toggled, pos2, Key, Modifiers, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use repo_support::{click, open, restart_in_polish, shows, WIDE};
use support::Win;

const SEARCH: &str = "Search records or run a command";
/// The height of the bar across the top.
const BAR: f32 = 36.0;

fn type_text(w: &mut Win, text: &str) {
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text(text.to_string()));
    w.settle();
}

fn set_filter(w: &mut Win, text: &str) {
    type_text(w, text);
    w.key(Key::Enter);
}

/// The first record of the outline with a title, and that title.
fn titled(w: &Win) -> (String, String) {
    let (_, o) = w.h.state().model.outline.as_ref().expect("outline");
    let item = o
        .as_ref()
        .unwrap()
        .groups
        .iter()
        .flat_map(|g| g.items.iter())
        .find(|i| !i.title.is_empty())
        .expect("a record with a title");
    (item.id.clone(), item.title.clone())
}

fn selected(w: &Win) -> Option<&str> {
    w.h.state().model.ui.selected.as_deref()
}

/// The filter the box holds and the one the Queue is narrowed by.
fn filters(w: &Win) -> (&str, &str) {
    let m = &w.h.state().model;
    (&m.filter_text, &m.ui.filter.text)
}

fn searching(w: &Win) -> bool {
    w.h.state().model.search_open
}

fn has_tab(w: &Win, id: &str) -> bool {
    w.h.state()
        .repo_tabs()
        .iter()
        .any(|tab| tab.record.as_deref() == Some(id))
}

/// A press on the backdrop, outside the dialog.
fn press_outside(w: &mut Win) {
    let pos: Pos2 = pos2(8.0, WIDE.y - 8.0);
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    for pressed in [true, false] {
        w.h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        w.h.step();
    }
    w.settle();
    w.h.run();
}

/// What the revision button of the bar reads with the revision called `label` in view.
fn revision_button(w: &Win, label: &str) -> String {
    format!("{label} \u{b7} {}", w.h.state().model.short_commit())
}

fn in_view(w: &Win, row: &str) -> bool {
    w.h.get_by_label(row).accesskit_node().toggled() == Some(Toggled::True)
}

#[test]
fn a_title_fragment_lists_the_record_and_down_enter_selects_it() {
    let mut w = open(WIDE);
    let (id, title) = titled(&w);
    type_text(&mut w, &title);
    assert!(w.has(&format!("Suggestion {id}")));
    w.key(Key::ArrowDown);
    w.key(Key::Enter);
    assert_eq!(selected(&w), Some(id.as_str()));
    assert!(!w.has(&format!("Suggestion {id}")));
    assert!(!searching(&w));
}

#[test]
fn a_click_on_a_suggestion_selects_it() {
    let mut w = open(WIDE);
    let (id, title) = titled(&w);
    type_text(&mut w, &title);
    click(&mut w, &format!("Suggestion {id}"));
    assert_eq!(selected(&w), Some(id.as_str()));
    assert!(!searching(&w));
}

#[test]
fn enter_without_a_chosen_item_is_unchanged() {
    let mut w = open(WIDE);
    w.select("C-0012");
    assert_eq!(selected(&w), Some("C-0012"));
}

#[test]
fn escape_closes_the_popup() {
    let mut w = open(WIDE);
    type_text(&mut w, "C-0012");
    assert!(w.has("Suggestion C-0012"));
    w.key(Key::Escape);
    assert!(!w.has("Suggestion C-0012"));
    assert!(!searching(&w));
}

#[test]
fn escape_restores_the_existing_queue_filter_after_temporary_search() {
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0001");
    assert_eq!(filters(&w).1, "Q-0001");

    type_text(&mut w, "C-0013");
    assert_eq!(filters(&w), ("C-0013", "C-0013"));
    w.key(Key::Escape);

    assert_eq!(filters(&w), ("Q-0001", "Q-0001"));
}

#[test]
fn blurring_temporary_search_keeps_the_live_filter() {
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0001");
    type_text(&mut w, "C-0013");
    press_outside(&mut w);

    assert!(!searching(&w));
    assert_eq!(filters(&w), ("C-0013", "C-0013"));
    assert!(!w.has("Suggestion C-0013"));
}

#[test]
fn reopening_ctrl_k_keeps_the_original_filter_snapshot() {
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0001");
    type_text(&mut w, "C-0013");
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text("I-0002".to_owned()));
    w.settle();
    w.key(Key::Escape);

    assert_eq!(filters(&w), ("Q-0001", "Q-0001"));
}

#[test]
fn shift_enter_restores_the_filter_and_keeps_selection() {
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0001");
    assert_eq!(selected(&w), Some("Q-0001"));

    type_text(&mut w, "C-0013");
    w.key(Key::ArrowDown);
    w.h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    w.settle();
    w.h.run();

    assert_eq!(selected(&w), Some("Q-0001"));
    assert_eq!(filters(&w), ("Q-0001", "Q-0001"));
    assert!(has_tab(&w, "C-0013"));
}

#[test]
fn a_command_runs_from_the_list() {
    let mut w = open(WIDE);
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
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0001");
    type_text(&mut w, "toggle ready");
    w.key(Key::ArrowDown);
    w.key(Key::Enter);

    assert!(w.h.state().model.ui.filter.only_ready);
    assert_eq!(filters(&w), ("Q-0001", "Q-0001"));
}

#[test]
fn enter_without_a_highlight_commits_the_normal_record_query() {
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0001");

    assert_eq!(selected(&w), Some("Q-0001"));
    assert_eq!(filters(&w).1, "Q-0001");
}

#[test]
fn clicking_a_suggestion_uses_the_live_query_as_the_normal_filter() {
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0002");
    type_text(&mut w, "Q-0001");
    click(&mut w, "Suggestion Q-0001");

    assert_eq!(selected(&w), Some("Q-0001"));
    assert_eq!(filters(&w).1, "Q-0001");
}

#[test]
fn an_empty_filtered_queue_explains_the_zero_rows_without_hiding_navigation() {
    let mut w = open(WIDE);
    set_filter(&mut w, "no-match-for-this-queue");
    w.h.run();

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
    assert!(w.has("Panel tab · Queue"));
    assert!(w.has("Records panel"));
}

#[test]
fn a_revision_change_discards_the_highlighted_suggestion() {
    let mut w = open(WIDE);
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

    w.h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    w.settle();
    assert_ne!(selected(&w), Some("I-0002"));
    assert!(!has_tab(&w, "I-0002"));
}

#[test]
fn ctrl_k_and_ctrl_r_open_and_escape_restores() {
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0001");

    w.ctrl(Key::K);
    assert!(searching(&w));
    assert!(w.h.ctx.text_edit_focused());
    // The old text is selected, so typing replaces it.
    w.h.event(egui::Event::Text("C-0013".to_owned()));
    w.settle();
    assert_eq!(filters(&w).0, "C-0013");
    w.key(Key::Escape);
    assert!(!searching(&w));
    assert_eq!(filters(&w), ("Q-0001", "Q-0001"));

    w.ctrl(Key::R);
    assert!(w.has("HEAD"));
    assert!(w.has("v0.7.0"));
    assert!(w.h.ctx.text_edit_focused());
    w.key(Key::Escape);
    assert!(!w.h.state().model.picker_open);
    assert!(!w.has("v0.7.0"));
}

#[test]
fn escape_restores_the_filter_also_after_a_press_on_the_box() {
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0001");
    click(&mut w, &format!("{SEARCH} \u{b7} Q-0001"));
    w.h.event(egui::Event::Text("C-0013".to_owned()));
    w.settle();
    assert_eq!(filters(&w).1, "C-0013");
    w.key(Key::Escape);
    assert_eq!(filters(&w), ("Q-0001", "Q-0001"));
}

#[test]
fn a_filter_saved_after_a_revision_change_comes_back_on_escape() {
    let mut w = open(WIDE);
    set_filter(&mut w, "Q-0001");
    w.ctrl(Key::R);
    click(&mut w, "v0.7.0");
    assert_eq!(
        w.h.state().model.ui.revision_label.as_deref(),
        Some("v0.7.0")
    );

    type_text(&mut w, "C-0013");
    w.key(Key::Escape);
    assert_eq!(filters(&w), ("Q-0001", "Q-0001"));
}

#[test]
fn letters_typed_in_the_search_do_not_act_on_the_panels() {
    let mut w = open(WIDE);
    type_text(&mut w, "ae");
    for key in [Key::A, Key::E] {
        w.key(key);
    }
    let filter = &w.h.state().model.ui.filter;
    assert!(!filter.only_author && !filter.only_ready);
}

#[test]
fn nothing_behind_the_dialog_acts_when_a_row_has_the_keyboard() {
    let mut w = open(WIDE);
    for id in ["C-0013", "C-0012"] {
        w.h.state_mut().open_record_tab(id);
        w.settle();
        w.h.run();
    }
    assert!(shows(&w, "Details"));
    type_text(&mut w, "C-00");
    w.key(Key::Tab);
    assert!(!w.h.ctx.text_edit_focused());
    w.key(Key::F4);
    w.h.key_press_modifiers(Modifiers::ALT, Key::ArrowLeft);
    w.settle();
    w.h.run();
    assert!(searching(&w));
    assert!(shows(&w, "Details"));
    assert!(w
        .h
        .query_all_by_label_contains("Document · C-0012")
        .next()
        .is_some());
}

#[test]
fn a_typed_revision_changes_the_revision_in_the_bar() {
    let mut w = open(WIDE);
    let head = revision_button(&w, "HEAD");
    assert!(w.has(&head));

    w.ctrl(Key::R);
    w.type_enter("HEAD^");
    w.h.run();

    assert!(!w.h.state().model.picker_open);
    let shown = revision_button(&w, "HEAD^");
    assert!(w.has(&shown), "{shown}");
    assert!(!w.has(&head));
    let short = w.h.state().model.short_commit();
    assert!(!head.ends_with(&short), "{head} {short}");
}

#[test]
fn a_revision_that_does_not_exist_is_refused() {
    let mut w = open(WIDE);
    let head = revision_button(&w, "HEAD");
    w.ctrl(Key::R);
    w.type_enter("no-such-revision");
    w.h.run();

    assert!(w.h.state().model.status_is_error);
    assert!(!w.h.state().model.picker_open);
    assert!(w.has(&head));
}

#[test]
fn the_picker_marks_the_tag_in_view() {
    let mut w = open(WIDE);
    w.ctrl(Key::R);
    assert!(in_view(&w, "HEAD"));
    assert!(!in_view(&w, "v0.3.0"));
    click(&mut w, "v0.3.0");

    w.ctrl(Key::R);
    assert!(in_view(&w, "v0.3.0"));
    assert!(!in_view(&w, "HEAD"));
}

#[test]
fn the_filter_buttons_are_drawn_once_and_the_box_says_what_is_on() {
    let mut w = open(WIDE);
    assert_eq!(w.h.query_all_by_label("Needs author · 2").count(), 1);
    for words in ["Needs author", "Ready"] {
        assert!(w
            .h
            .query_all_by_label_contains(words)
            .all(|node| node.rect().top() >= BAR));
    }
    assert!(w.has(SEARCH));

    w.key(Key::A);
    w.h.run();
    assert!(w.has(&format!("{SEARCH} \u{b7} Needs author")));
}

#[test]
fn a_polish_window_finds_a_command_by_polish_and_english_words() {
    let mut w = open(WIDE);
    restart_in_polish(&mut w, WIDE);
    for words in ["filtr: got", "toggle ready"] {
        type_text(&mut w, words);
        assert!(w.has("Polecenie filtr: gotowe"), "{words}");
        w.key(Key::Escape);
    }
}
