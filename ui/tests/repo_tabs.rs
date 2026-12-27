//! A record document as a page with tabs in the new frame of a plain repository (issue #51).
//! The first half is new behaviour; the second repeats the checks of `record_tab.rs` and
//! `document.rs`, which the old window keeps.
mod repo_support;
mod support;

use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::{PulseApp, Tab, TabId};
use repo_support::{at, click, double_click, open, restart, shows, tree_row, WIDE};
use support::{clone_bundle, scratch_repo, Win};

const C13_TITLE: &str = "S08 Lost City methane: its carbon is radiocarbon-dead";
const NARROW: egui::Vec2 = egui::vec2(800.0, 700.0);

fn open_tab(w: &mut Win, id: &str) {
    w.h.state_mut().open_record_tab(id);
    w.settle();
    w.h.run();
}

fn tabs_of(w: &Win, id: &str) -> usize {
    w.h.state()
        .repo_tabs()
        .iter()
        .filter(|tab| tab.record.as_deref() == Some(id))
        .count()
}

fn contains(w: &Win, words: &str) -> bool {
    w.h.query_all_by_label_contains(words).next().is_some()
}

/// The line under the tabs names the document that has the keys.
fn reads(w: &Win, id: &str) -> bool {
    contains(w, &format!("Document · {id}"))
}

fn alt(w: &mut Win, key: Key) {
    w.h.key_press_modifiers(Modifiers::ALT, key);
    w.settle();
    w.h.run();
}

fn disabled(w: &Win, label: &str) -> bool {
    format!("{:?}", w.h.get_by_label(label)).contains("disabled: true")
}

fn click_at(w: &mut Win, pos: egui::Pos2) {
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

fn wheel_down(w: &mut Win, over: egui::Pos2) {
    w.h.event(egui::Event::PointerMoved(over));
    w.h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -180.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    });
    w.h.run();
}

/// The left and right edges of the middle column, in a wide window without a split.
fn column(w: &Win) -> (f32, f32) {
    (
        at(w, "Hide panel · Records").right(),
        at(w, "Split").right() + 6.0,
    )
}

/// The tab of `id` in the strip: it stands level with its close button, left of it.
fn tab(w: &Win, id: &str) -> egui::Pos2 {
    let close = at(w, &format!("Close {id}"));
    w.h.query_all_by_label(id)
        .map(|node| node.rect())
        .filter(|r| (r.center().y - close.center().y).abs() < 4.0 && r.center().x < close.left())
        .max_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap_or_else(|| panic!("no tab {id}"))
        .center()
}

/// The one tab over the right page of a split.
fn right_tab(w: &Win, name: &str) -> egui::Pos2 {
    let strip = at(w, "Split");
    w.h.query_all_by_label(name)
        .map(|node| node.rect())
        .filter(|r| (r.center().y - strip.center().y).abs() < 8.0 && r.left() > strip.right())
        .max_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap_or_else(|| panic!("no right tab {name}"))
        .center()
}

#[test]
fn tabs_and_the_active_one_come_back_after_a_restart() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    open_tab(&mut w, "C-0012");
    let first = tab(&w, "C-0013");
    click_at(&mut w, first);
    assert!(reads(&w, "C-0013"));
    w.ctrl(Key::Backslash);
    w.h.run();
    restart(&mut w, WIDE, true);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    assert_eq!(tabs_of(&w, "C-0012"), 1);
    assert!(reads(&w, "C-0013"), "the page in front again");
    assert!(w.has(C13_TITLE));
    assert!(!w.has("Close split"), "the second page is not saved");
    assert!(disabled(&w, "Back"), "nor the history");
    // The page in front has the keys, as its tab has in the old window.
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.ctrl(Key::W);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 0);
    assert!(!contains(&w, "cannot be closed"));
}

#[test]
fn a_restored_page_opens_its_relations_with_enter() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    restart(&mut w, WIDE, true);
    w.h.run();
    w.key(Key::Enter);
    w.settle();
    assert_eq!(w.h.state().model.graph_target.as_deref(), Some("C-0013"));
    assert_eq!(w.h.state().model.focus, Tab::Relations);
}

#[test]
fn record_tabs_of_an_old_layout_are_opened_once() {
    let mut w = support::window();
    open_tab(&mut w, "C-0013");
    open_tab(&mut w, "C-0012");
    restart(&mut w, WIDE, true);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    assert_eq!(tabs_of(&w, "C-0012"), 1);
    assert!(reads(&w, "C-0012"), "the tab that had the keys is in front");
    w.ctrl(Key::W);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0012"), 0);
    restart(&mut w, WIDE, true);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0012"), 0, "closed stays closed");
    assert_eq!(tabs_of(&w, "C-0013"), 1);
}

#[test]
fn alt_arrows_and_the_buttons_step_back_and_forward() {
    let mut w = open(WIDE);
    assert!(disabled(&w, "Back") && disabled(&w, "Forward"));
    open_tab(&mut w, "C-0013");
    open_tab(&mut w, "C-0012");
    alt(&mut w, Key::ArrowLeft);
    assert!(reads(&w, "C-0013"));
    alt(&mut w, Key::ArrowLeft);
    assert_eq!(w.h.state().model.focus, Tab::Relations);
    alt(&mut w, Key::ArrowRight);
    assert!(reads(&w, "C-0013"));
    click(&mut w, "Forward");
    assert!(reads(&w, "C-0012"));
    assert!(disabled(&w, "Forward"));
    click(&mut w, "Back");
    assert!(reads(&w, "C-0013"));
}

#[test]
fn back_reopens_a_page_that_was_closed() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    open_tab(&mut w, "C-0012");
    click(&mut w, "Close C-0012");
    assert_eq!(tabs_of(&w, "C-0012"), 0);
    alt(&mut w, Key::ArrowLeft);
    assert_eq!(tabs_of(&w, "C-0012"), 1);
    assert!(reads(&w, "C-0012"));
}

#[test]
fn back_is_never_a_step_to_the_page_already_in_front() {
    let mut w = open(WIDE);
    click(&mut w, "Close Relations");
    assert!(w.has("Double-click a record to open it."));
    open_tab(&mut w, "C-0013");
    click(&mut w, "Close C-0013");
    open_tab(&mut w, "C-0013");
    alt(&mut w, Key::ArrowLeft);
    assert_eq!(w.h.state().model.focus, Tab::Relations);
}

#[test]
fn ctrl_backslash_shows_two_pages_and_hides_the_second() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    let show = "Show relations · C-0013";
    assert_eq!(w.h.query_all_by_label(show).count(), 1);
    w.ctrl(Key::Backslash);
    w.h.run();
    assert_eq!(w.h.query_all_by_label(show).count(), 2);
    assert!(w.has("Make active") && w.has("Close split"));
    w.ctrl(Key::Backslash);
    w.h.run();
    assert_eq!(w.h.query_all_by_label(show).count(), 1);
    assert!(!w.has("Close split"));
    click(&mut w, "Split");
    assert!(w.has("Close split"));
    click(&mut w, "Close split");
    assert!(!w.has("Close split"));
    assert_eq!(tabs_of(&w, "C-0013"), 1, "closing the split closes no tab");
}

/// The strip scrolls: a tab out of view keeps a place beyond the strip's edge, clipped there, so
/// what is checked is the tab in front.
#[test]
fn the_tab_in_front_stays_clear_of_the_buttons_of_the_strip() {
    let mut w = open(egui::vec2(1440.0, 900.0));
    open_tab(&mut w, "C-0012");
    open_tab(&mut w, "C-0013");
    w.ctrl(Key::Backslash);
    w.h.run();
    let clear = |w: &Win, id: &str| {
        let close = at(w, &format!("Close {id}"));
        for button in ["Back", "Forward", "Split"] {
            assert!(
                close.right() <= at(w, button).left() + 0.5,
                "{id} reaches under {button}"
            );
        }
        assert!(tab(w, id).x > at(w, "Hide panel · Records").right());
    };
    clear(&w, "C-0013");
    alt(&mut w, Key::ArrowLeft);
    assert!(reads(&w, "C-0012"));
    clear(&w, "C-0012");
    alt(&mut w, Key::ArrowRight);
    clear(&w, "C-0013");
}

#[test]
fn a_narrow_window_has_no_second_page() {
    let mut w = open(NARROW);
    open_tab(&mut w, "C-0013");
    assert!(disabled(&w, "Split"));
    w.ctrl(Key::Backslash);
    w.h.run();
    assert!(!w.has("Close split"));
}

#[test]
fn the_left_page_keeps_its_scroll_when_the_split_opens() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    let over = w.h.get_by_label("Statement").rect().center();
    for _ in 0..3 {
        wheel_down(&mut w, over);
    }
    let strip = at(&w, "Split").bottom();
    assert!(w.h.get_by_label("Statement").rect().top() < strip);
    w.ctrl(Key::Backslash);
    w.h.run();
    let left =
        w.h.query_all_by_label("Statement")
            .map(|node| node.rect())
            .min_by(|a, b| a.left().total_cmp(&b.left()))
            .expect("the left page");
    assert!(left.top() < strip, "still scrolled");
}

/// C-0013 on the left with the keys, C-0012 on the right.
fn two_pages() -> Win {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    open_tab(&mut w, "C-0012");
    w.ctrl(Key::Backslash);
    w.h.run();
    let left = tab(&w, "C-0013");
    click_at(&mut w, left);
    assert!(reads(&w, "C-0013"));
    w
}

fn sides(w: &Win) -> (f32, f32) {
    (
        at(w, "Show relations · C-0013").center().x,
        at(w, "Show relations · C-0012").center().x,
    )
}

#[test]
fn a_click_hands_the_keys_to_the_other_side_and_no_page_moves() {
    let mut w = two_pages();
    let (c13, c12) = sides(&w);
    assert!(c13 < c12);
    let right = right_tab(&w, "C-0012");
    click_at(&mut w, right);
    assert!(reads(&w, "C-0012"), "the right page has the keys");
    let (c13, c12) = sides(&w);
    assert!(c13 < c12, "and both stand where they did");
    w.ctrl(Key::W);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0012"), 0, "the keys act on the right page");
    assert_eq!(tabs_of(&w, "C-0013"), 1);
}

#[test]
fn make_active_hands_over_and_close_split_keeps_the_left_page() {
    let mut w = two_pages();
    click(&mut w, "Make active");
    assert!(reads(&w, "C-0012"));
    click(&mut w, "Close split");
    assert!(!w.has("Close split"));
    assert!(reads(&w, "C-0013"), "the left page stays");
    assert!(!w.has("Show relations · C-0012"));
}

#[test]
fn escape_works_from_a_relations_page_on_the_right_of_a_split() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    click(&mut w, "Show relations · C-0013");
    w.ctrl(Key::Backslash);
    w.h.run();
    assert!(w.has("Relations is shown on the other side."));
    let left = tab(&w, "C-0013");
    click_at(&mut w, left);
    let right = right_tab(&w, "Relations");
    click_at(&mut w, right);
    assert_eq!(w.h.state().model.focus, Tab::Relations);
    w.key(Key::Escape);
    w.h.run();
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    assert!(reads(&w, "C-0013"));
}

#[test]
fn a_page_says_the_kind_and_copies_its_commit() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    assert!(w.has("claim · C-0013"));
    let commit = match w.h.state().model.records.get("C-0013") {
        Some((_, Ok(record))) => record.commit.clone(),
        _ => panic!("no answer for C-0013"),
    };
    w.h.get_by_label(&commit).click();
    let mut copied = false;
    for _ in 0..4 {
        w.h.step();
        copied |=
            w.h.output()
                .platform_output
                .commands
                .iter()
                .any(|c| matches!(c, egui::OutputCommand::CopyText(t) if *t == commit));
    }
    assert!(copied, "the commit is on the clipboard");
}

#[test]
fn a_document_of_another_record_is_refused() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    let answer = w.h.state().model.records.get("C-0013").unwrap().clone();
    w.h.state_mut()
        .model
        .records
        .insert("C-0998".to_owned(), answer);
    w.h.state_mut().open_record_tab("C-0998");
    w.h.run();
    assert!(contains(&w, "Record identity mismatch for C-0998"));
}

/// As `restart`, with the saved language set to Polish.
fn restart_in_polish(w: &mut Win) {
    w.h.state_mut().save_now();
    let text = std::fs::read_to_string(&w.state).unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
    file["ui"]["layout"]["solutions"]["pl"] = serde_json::json!(true);
    std::fs::write(&w.state, file.to_string()).unwrap();
    let mut app = PulseApp::with_state(Some(&w.repo), Some(w.state.clone()));
    app.set_repo_frame(true);
    w.h = Harness::builder()
        .with_size(WIDE)
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    w.settle();
    w.h.run();
}

#[test]
fn a_page_speaks_polish() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    restart_in_polish(&mut w);
    for words in [
        "Wybierz rekord",
        "Pokaż powiązania · C-0013",
        "Pola rekordu",
        "Wstecz",
        "Podziel",
        "Zamknij C-0013",
    ] {
        assert!(w.has(words), "missing {words:?}");
    }
    for words in ["Select record", "Record fields", "Close C-0013", "Back"] {
        assert!(!w.has(words), "English {words:?} left");
    }
}

// The checks of `record_tab.rs`, against the pages of the new frame.

fn graph_center(w: &Win) -> String {
    let (_, answer) = w.h.state().model.graph.as_ref().expect("graph answer");
    answer.as_ref().expect("successful graph").center.clone()
}

fn show_relations_label(id: &str) -> String {
    format!("Show relations · {id}")
}

fn click_graph_node(w: &mut Win, id: &str) {
    let hops = w.h.get_by_label("2 hops").rect();
    let fit = w.h.get_by_label("Fit").rect();
    let below = at(w, "Panel tab · History");
    let viewport = egui::Rect::from_min_max(
        egui::pos2(hops.left() - 12.0, hops.bottom()),
        egui::pos2(fit.right() + 12.0, below.top()),
    );
    let pos =
        w.h.query_all_by_label(id)
            .find(|node| viewport.contains(node.rect().center()))
            .expect("graph node inside the Relations canvas")
            .rect()
            .center();
    click_at(w, pos);
}

#[test]
fn a_record_tab_shows_its_record_while_the_selection_is_another() {
    let mut w = open(WIDE);
    w.select("Q-0001");
    w.clear_filter();
    assert!(!w.has(C13_TITLE));
    open_tab(&mut w, "C-0013");
    assert!(w.has(C13_TITLE), "the record tab shows C-0013's title");
    let m = &w.h.state().model;
    assert_eq!(
        m.ui.selected.as_deref(),
        Some("Q-0001"),
        "selection unchanged"
    );
    assert!(matches!(m.records.get("C-0013"), Some((_, Ok(_)))));
    assert!(m.is_settled());
}

#[test]
fn j_and_k_in_a_record_tab_do_not_move_the_queue_selection() {
    let mut w = open(WIDE);
    w.select("Q-0001");
    open_tab(&mut w, "C-0013");
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.key(Key::J);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    w.key(Key::K);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert!(w.has(C13_TITLE));
}

#[test]
fn enter_from_a_record_document_shows_relations_for_that_document() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    w.key(Key::Enter);
    w.settle();
    assert_eq!(graph_center(&w), "C-0013");
    assert_eq!(w.h.state().model.focus, Tab::Relations);
}

#[test]
fn escape_from_document_relations_returns_to_the_origin_document() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();
    assert_eq!(w.h.state().model.graph_return.as_deref(), Some("C-0013"));
    w.key(Key::Escape);
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    assert!(w.has("C-0013"), "origin document tab is visible again");
    assert!(w.has(C13_TITLE));
}

#[test]
fn shift_enter_from_queue_or_preview_opens_the_selected_record_in_the_center() {
    for focus in [Tab::Queue, Tab::Inspector] {
        let mut w = open(WIDE);
        w.select("Q-0001");
        w.h.state_mut().focus_tab(focus);
        w.h.run();
        w.h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
        w.settle();
        assert_eq!(tabs_of(&w, "Q-0001"), 1, "Shift+Enter from {focus:?}");
    }
}

#[test]
fn show_relations_from_record_tab_uses_tab_record_and_preserves_selection() {
    let mut w = open(WIDE);
    w.select("Q-0001");
    w.clear_filter();
    open_tab(&mut w, "C-0013");
    assert!(
        w.h.query_by_label(&show_relations_label("C-0013"))
            .is_some(),
        "the active record tab exposes its relations action"
    );
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();

    let m = &w.h.state().model;
    assert_eq!(
        m.ui.selected.as_deref(),
        Some("Q-0001"),
        "selection stays on queue record"
    );
    let ((_, selected_id), selected_answer) = m.inspector.as_ref().expect("queue Inspector answer");
    assert_eq!(
        selected_id, "Q-0001",
        "Inspector remains backed by the queue selection"
    );
    assert!(
        selected_answer.is_ok(),
        "Evidence remains available for the queue selection"
    );
    assert_eq!(graph_center(&w), "C-0013", "graph is for the record tab");
    assert_eq!(m.focus, Tab::Relations);
    assert!(w.has("S-0007"), "the tab's graph contains its source");
    w.h.get_by_label("1 hop").click();
    w.settle();
    assert_eq!(
        graph_center(&w),
        "C-0013",
        "changing graph depth keeps the record tab as centre"
    );
    w.h.get_by_label("2 hops").click();
    w.settle();
    w.h.run();
    click_graph_node(&mut w, "S-0007");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));
    assert_eq!(
        graph_center(&w),
        "S-0007",
        "clicking the source moves graph centre"
    );
    w.h.get_by_label("Back to document").click();
    w.settle();
    w.h.run();
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    assert!(w.has(C13_TITLE), "return restores the record document");
}

#[test]
fn show_relations_from_record_tab_works_without_a_queue_selection() {
    let mut w = open(WIDE);
    assert!(w.h.state().model.ui.selected.is_none());
    open_tab(&mut w, "C-0013");
    assert!(
        w.h.query_by_label(&show_relations_label("C-0013"))
            .is_some(),
        "the record tab action does not depend on a queue selection"
    );
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();

    let m = &w.h.state().model;
    assert_eq!(m.ui.selected, None);
    assert_eq!(graph_center(&w), "C-0013");

    w.key(Key::A);
    assert_eq!(w.h.state().model.ui.selected, None);
    assert_eq!(w.h.state().model.graph_target.as_deref(), Some("C-0013"));
    assert_eq!(
        graph_center(&w),
        "C-0013",
        "filter changes keep the document graph"
    );
}

#[test]
fn selecting_the_current_list_record_from_its_document_graph_changes_the_center() {
    let mut w = open(WIDE);
    w.select("S-0007");
    w.clear_filter();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));
    open_tab(&mut w, "C-0013");
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();
    assert_eq!(graph_center(&w), "C-0013");
    assert_eq!(w.h.state().model.graph_return.as_deref(), Some("C-0013"));

    click_graph_node(&mut w, "S-0007");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));
    assert_eq!(graph_center(&w), "S-0007");
    assert_eq!(w.h.state().model.graph_return.as_deref(), Some("C-0013"));
    assert!(w.has("Back to document"));

    w.h.get_by_label("Back to document").click();
    w.settle();
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    assert!(w.has(C13_TITLE));
}

#[test]
fn show_relations_from_record_tab_uses_the_non_head_revision() {
    let mut w = open(WIDE);
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.settle();
    let revision = w.h.state().model.ui.revision.clone();
    assert_ne!(revision, pulse::view::RevSpec::Head);
    open_tab(&mut w, "C-0013");
    assert!(w
        .h
        .query_by_label(&show_relations_label("C-0013"))
        .is_some());

    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();

    let m = &w.h.state().model;
    let ((graph_revision, graph_id), answer) = m.graph.as_ref().expect("graph answer");
    assert_eq!(graph_revision, &revision);
    assert_eq!(graph_id, "C-0013");
    assert_eq!(answer.as_ref().expect("successful graph").center, "C-0013");
}

#[test]
fn a_late_graph_answer_for_a_document_does_not_replace_the_current_selection_graph() {
    let mut w = open(WIDE);
    w.select("Q-0001");
    open_tab(&mut w, "C-0013");
    w.h.state_mut().model.graph = None;
    w.h.state_mut().model.inject_worker_sleep(1200);

    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.h.run();
    assert_eq!(
        w.h.state()
            .model
            .pending_graph
            .as_ref()
            .map(|(_, id)| id.as_str()),
        Some("C-0013")
    );
    w.h.get_by_label("Back to document").click();
    w.h.run();
    assert_eq!(
        w.h.state()
            .model
            .pending_graph
            .as_ref()
            .map(|(_, id)| id.as_str()),
        Some("Q-0001"),
        "the current selection replaces the pending document graph"
    );
    w.settle();

    let m = &w.h.state().model;
    let ((_, id), answer) = m.graph.as_ref().expect("current graph answer");
    assert_eq!(id, "Q-0001");
    assert_eq!(answer.as_ref().expect("successful graph").center, "Q-0001");
}

#[test]
fn single_click_previews_and_open_in_tab_is_explicit() {
    let mut w = open(WIDE);
    let pos = tree_row(&w, "Q-0001").center();
    click_at(&mut w, pos);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert_eq!(
        w.h.state()
            .model
            .inspector
            .as_ref()
            .map(|((_, id), _)| id.as_str()),
        Some("Q-0001"),
        "single click previews the selected record"
    );
    assert_eq!(tabs_of(&w, "Q-0001"), 0, "preview does not open a tab");

    click(&mut w, "Open in tab");
    assert_eq!(tabs_of(&w, "Q-0001"), 1);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    w.h.state_mut().focus_tab(Tab::Inspector);
    w.h.run();
    click(&mut w, "Open in tab");
    assert_eq!(
        tabs_of(&w, "Q-0001"),
        1,
        "reopening focuses the existing tab"
    );
}

#[test]
fn double_click_on_an_explorer_row_opens_the_tab_and_reopening_focuses_it() {
    let mut w = open(WIDE);
    for _ in 0..2 {
        let pos = tree_row(&w, "Q-0003").center();
        double_click(&mut w, pos);
        assert_eq!(
            tabs_of(&w, "Q-0003"),
            1,
            "one tab, however often it is opened"
        );
    }
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
}

#[test]
fn a_record_tab_closes() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    w.ctrl(Key::W);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 0);
    assert!(shows(&w, "Details"), "the Inspector panel stays");
    w.settle();
    assert!(
        w.h.state().model.records.is_empty(),
        "its answer is dropped"
    );
}

#[test]
fn a_layout_with_a_record_tab_round_trips() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    w.h.state_mut().save_now();
    let written = std::fs::read_to_string(&w.state).unwrap();
    assert!(written.contains("\"record\""), "{written}");
    restart(&mut w, WIDE, true);
    w.h.run();
    assert!(w.h.state().repo_tabs().contains(&TabId::record("C-0013")));
    assert!(matches!(
        w.h.state().model.records.get("C-0013"),
        Some((_, Ok(_)))
    ));
}

#[test]
fn a_saved_record_tab_restores_across_resize_and_closes_without_stale_state() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    restart(&mut w, NARROW, true);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    assert!(reads(&w, "C-0013"));

    // Reopening focuses the saved tab without inserting a duplicate.
    open_tab(&mut w, "C-0013");
    assert_eq!(tabs_of(&w, "C-0013"), 1);

    w.h.state_mut().focus_tab(Tab::Queue);
    w.h.run();
    assert!(contains(&w, "Queue · Tab"));
    w.h.set_size(WIDE);
    w.settle();
    w.h.run();
    assert!(
        contains(&w, "Queue · Tab"),
        "focus survives narrowing and widening"
    );

    open_tab(&mut w, "C-0013");
    w.ctrl(Key::W);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 0);
    assert!(w.h.state().model.records.is_empty());
    assert!(w.h.state().model.graph_return.is_none());
}

#[test]
fn shift_enter_on_a_suggestion_opens_a_record_tab() {
    let mut w = open(WIDE);
    w.select("Q-0001");
    w.clear_filter();
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text("C-0013".to_string()));
    w.settle();
    w.key(Key::ArrowDown);
    w.h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    w.settle();
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    assert_eq!(
        w.h.state().model.ui.selected.as_deref(),
        Some("Q-0001"),
        "the selection stays"
    );
    assert!(w.has(C13_TITLE));
}

#[test]
fn the_explorer_and_ctrl_k_open_the_same_record_by_one_route() {
    let mut w = open(WIDE);
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text("Q-0003".to_string()));
    w.settle();
    w.key(Key::ArrowDown);
    w.h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    w.settle();
    w.h.run();
    assert_eq!(tabs_of(&w, "Q-0003"), 1, "Ctrl+K opens the tab");
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    // Leave the tab, then ask for the same record from the tree.
    w.h.state_mut().focus_tab(Tab::Queue);
    w.h.run();
    assert_eq!(w.h.state().model.focus, Tab::Queue);
    let pos = tree_row(&w, "Q-0003").center();
    double_click(&mut w, pos);
    assert_eq!(tabs_of(&w, "Q-0003"), 1, "still one tab");
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
}

#[test]
fn opening_another_repository_drops_the_record_answers() {
    // Declared before the window, so that it is dropped after it (the window's worker reads it).
    let (_tmp2, repo2) = clone_bundle("half-life-3");
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    assert!(matches!(
        w.h.state().model.records.get("C-0013"),
        Some((_, Ok(_)))
    ));
    w.h.state_mut()
        .model
        .open_repo(&repo2.display().to_string());
    {
        let m = &w.h.state().model;
        assert!(m.records.is_empty());
        assert!(m.pending_record.is_none());
    }
    w.settle();
    assert!(w.h.state().model.is_settled());
    assert_eq!(tabs_of(&w, "C-0013"), 1, "the tab stays");
    assert!(
        matches!(w.h.state().model.records.get("C-0013"), Some((_, Ok(_)))),
        "loaded again"
    );
    let original = w.repo.display().to_string();
    w.h.state_mut().model.open_repo(&original);
    w.settle();
    let m = &w.h.state().model;
    assert!(m.is_settled());
    assert!(
        matches!(m.records.get("C-0013"), Some((_, Ok(_)))),
        "answer returns for original project"
    );
}

#[test]
fn switching_projects_clears_the_record_graph_target_and_reloads_the_tab_on_return() {
    let (_other_tmp, other) = clone_bundle("time-matters-paradox-studies");
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();
    assert_eq!(w.h.state().model.graph_target.as_deref(), Some("C-0013"));

    w.h.state_mut()
        .model
        .open_repo(&other.display().to_string());
    assert!(w.h.state().model.records.is_empty());
    assert!(w.h.state().model.graph.is_none());
    assert!(w.h.state().model.graph_target.is_none());
    w.settle();
    assert!(w.h.state().model.is_settled());

    let original = w.repo.display().to_string();
    w.h.state_mut().model.open_repo(&original);
    w.settle();
    let m = &w.h.state().model;
    assert!(m.is_settled());
    assert!(matches!(m.records.get("C-0013"), Some((_, Ok(_)))));
    assert!(m.graph_target.is_none());
}

#[test]
fn a_record_tab_follows_the_revision_and_f5() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0012");
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.settle();
    w.h.run();
    {
        let m = &w.h.state().model;
        let (rev, ans) = m.records.get("C-0012").expect("answer");
        assert_eq!(*rev, m.ui.revision, "the answer is for the revision shown");
        assert!(ans.is_ok());
        assert!(m.pending_record.is_none());
    }
    w.key(Key::F5);
    w.settle();
    let m = &w.h.state().model;
    assert!(m.is_settled());
    assert_eq!(
        m.records.get("C-0012").map(|(r, _)| r),
        Some(&m.ui.revision)
    );
}

#[test]
fn a_record_tab_in_a_narrow_window_stays_closed_after_widening() {
    let mut w = open(NARROW);
    open_tab(&mut w, "C-0013");
    assert!(matches!(
        w.h.state().model.records.get("C-0013"),
        Some((_, Ok(_)))
    ));
    w.ctrl(Key::W);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 0);
    w.h.set_size(WIDE);
    w.settle();
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 0, "not back after widening");
    assert!(w.h.state().model.records.is_empty());
}

#[test]
fn ctrl_b_in_a_narrow_window_shows_the_records_without_losing_the_document() {
    let mut w = open(NARROW);
    open_tab(&mut w, "C-0013");
    w.ctrl(Key::B);
    w.h.run();
    assert!(shows(&w, "Records"));
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    w.ctrl(Key::B);
    w.h.run();
    assert!(!shows(&w, "Records"));
    assert!(w.has(C13_TITLE));
}

#[test]
fn a_record_tab_for_an_unknown_id_says_it_is_absent() {
    let mut w = open(WIDE);
    open_tab(&mut w, "Z-9999");
    let m = &w.h.state().model;
    assert!(m.is_settled());
    assert!(matches!(m.records.get("Z-9999"), Some((_, Ok(_)))));
    assert!(contains(&w, "Z-9999 is absent"));
}

/// Q-0001 selected, the page C-0013 in front: the document's actions act on C-0013.
fn acts_on_the_active_tab_not_the_selection(w: &mut Win) {
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert_eq!(tabs_of(w, "C-0013"), 1);
    assert_eq!(w.h.state().model.focus, Tab::Inspector);

    w.key(Key::J);
    w.key(Key::K);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));

    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();
    assert_eq!(graph_center(w), "C-0013", "button");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));

    w.h.get_by_label("Back to document").click();
    w.settle();
    w.h.run();
    assert!(w.h.state().model.graph_target.is_none());
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.key(Key::Enter);
    w.settle();
    assert_eq!(graph_center(w), "C-0013", "Enter");
    assert_eq!(w.h.state().model.graph_target.as_deref(), Some("C-0013"));
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));

    w.key(Key::Escape);
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.h.get_by_label("Select record").click();
    w.settle();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("C-0013"));
}

#[test]
fn document_actions_follow_the_active_tab_not_the_selected_row() {
    let mut w = open(WIDE);
    w.select("Q-0001");
    w.clear_filter();
    open_tab(&mut w, "C-0013");
    acts_on_the_active_tab_not_the_selection(&mut w);
}

#[test]
fn jk_move_only_inside_the_list_that_has_focus() {
    let mut w = open(WIDE);
    w.select("Q-0001");
    w.clear_filter();
    open_tab(&mut w, "C-0013");
    w.h.state_mut().focus_tab(Tab::Queue);
    w.h.run();
    w.key(Key::J);
    let moved = w.h.state().model.ui.selected.clone();
    assert_ne!(moved.as_deref(), Some("Q-0001"), "J moved in the Queue");
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    w.key(Key::K);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    open_tab(&mut w, "C-0013");
    w.key(Key::J);
    w.key(Key::J);
    w.key(Key::K);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    w.select("C-0013");
    w.clear_filter();
    w.h.state_mut().focus_tab(Tab::Evidence);
    w.h.run();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("C-0013"));
    let before = w.h.state().model.ev_cursor;
    w.key(Key::J);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("C-0013"));
    assert_ne!(
        w.h.state().model.ev_cursor,
        before,
        "J moved the evidence cursor"
    );
}

#[test]
fn document_actions_still_follow_the_tab_after_switching_projects_and_back() {
    let (_other_tmp, other) = clone_bundle("time-matters-paradox-studies");
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    w.h.state_mut()
        .model
        .open_repo(&other.display().to_string());
    w.settle();
    let original = w.repo.display().to_string();
    w.h.state_mut().model.open_repo(&original);
    w.settle();
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 1, "the record tab survived");
    assert!(
        matches!(
            w.h.state().model.records.get("C-0013"),
            Some((_, Ok(i))) if i.id == "C-0013"
        ),
        "and its record loaded again"
    );
    assert!(w.has(C13_TITLE));
    w.select("Q-0001");
    w.clear_filter();
    let pos = tab(&w, "C-0013");
    click_at(&mut w, pos);
    acts_on_the_active_tab_not_the_selection(&mut w);
}

// The checks of `document.rs`.

#[test]
fn document_shows_body_sections_support_titles_and_scrolls_to_the_end() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    for label in [
        "Statement",
        "Evidence",
        "Alternative explanation",
        "Pathway line (I-0002)",
        "What would end it",
        "Against the source",
        "Record fields",
        "S-0007",
        "Labidi et al. 2024, clumped isotope signatures of abiotic methane",
        "F¹⁴C",
        "δ¹³C",
        "Δ¹³CH₃D",
    ] {
        assert!(contains(&w, label), "document is missing {label:?}");
    }
    let heading_rect = w.h.get_by_label("Statement").rect();
    let (_, right) = column(&w);
    let viewport = egui::Rect::from_min_max(
        egui::pos2(heading_rect.left() - 8.0, heading_rect.top() - 8.0),
        egui::pos2(right, at(&w, "Panel tab · Queue").top() - 8.0),
    );
    let ending = w.h.get_by_label_contains("Against the source");
    assert!(
        !viewport.intersects(ending.rect()),
        "ending starts below the viewport"
    );
    for _ in 0..40 {
        wheel_down(&mut w, heading_rect.center());
        if viewport.intersects(w.h.get_by_label_contains("Against the source").rect()) {
            break;
        }
    }
    assert!(
        viewport.intersects(w.h.get_by_label_contains("Against the source").rect()),
        "incremental scrolling should bring the ending section into view"
    );
    assert!(reads(&w, "C-0013"));
}

#[test]
fn long_frontmatter_field_wraps_as_document_text_without_tooltip() {
    let long_value = "trace-segment-".repeat(180);
    let content = format!(
        "---\nid: C-0999\ntitle: Long field\nkind: claim\nstatus: proposed\ntrace: {long_value}\n---\n\n## Statement\n\nA short body.\n"
    );
    let (_tmp, repo) = scratch_repo(&[("claims/C-0999.md", &content)]);
    let state = repo.join("state.json");
    let mut app = PulseApp::with_state(Some(&repo), Some(state));
    app.set_repo_frame(true);
    let mut h = Harness::builder()
        .with_size(NARROW)
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    h.run();
    h.state_mut().open_record_tab("C-0999");
    // By the clock, as `Win::settle` waits: a count of frames runs out on a busy machine.
    let started = std::time::Instant::now();
    loop {
        h.run();
        if !h.state().model.is_pending() {
            break;
        }
        assert!(
            started.elapsed().as_secs() < 20,
            "the worker did not answer"
        );
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    h.run();
    assert!(h.get_by_label("Record fields").rect().width() < 780.0);
    let field = h.get_by_label_contains("trace-segment");
    assert!(field.rect().width() < 780.0);
    assert!(field.rect().height() > 20.0);
    assert!(h.query_all_by_label("Open in tab").next().is_none());
}

#[test]
fn malformed_document_has_an_explicit_error_state() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    let revision = w.h.state().model.records.get("C-0013").unwrap().0.clone();
    w.h.state_mut().model.records.insert(
        "C-0998".to_owned(),
        (revision, Err("fixture parse failure".to_owned())),
    );
    w.h.state_mut().open_record_tab("C-0998");
    w.h.run();
    assert!(contains(&w, "Error loading C-0998"));
}

#[test]
fn same_revision_loading_keeps_document_visible_and_disables_actions() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    let revision = w.h.state().model.records.get("C-0013").unwrap().0.clone();
    w.h.state_mut().model.pending_record = Some((revision, "C-0013".to_owned()));
    w.h.run();

    assert!(w.h.query_all_by_label("Statement").next().is_some());
    assert!(contains(&w, "loading C-0013"));
    assert!(disabled(&w, "Show relations · C-0013"));
    assert!(w.h.state().model.graph_target.is_none());
}

#[test]
fn document_enter_opens_relations_and_escape_returns_with_focus_cue() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    assert!(reads(&w, "C-0013"));
    w.key(Key::Enter);
    w.h.run();
    assert!(contains(&w, "Relations · C-0013"));
    w.key(Key::Escape);
    w.h.run();
    assert!(reads(&w, "C-0013"));
}

#[test]
fn help_overlay_consumes_enter_before_preview_and_document_routes() {
    let mut w = open(WIDE);
    w.select("Q-0001");
    w.clear_filter();
    w.h.state_mut().focus_tab(Tab::Inspector);
    w.h.run();
    w.key(Key::F1);
    assert!(w.h.state().model.help_open);
    w.h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    w.h.run();
    assert!(w.h.state().model.help_open);
    assert_eq!(tabs_of(&w, "Q-0001"), 0);
    assert!(w.h.state().model.graph_target.is_none());
    w.key(Key::Escape);
    assert!(!w.h.state().model.help_open);

    open_tab(&mut w, "C-0013");
    w.key(Key::F1);
    assert!(w.h.state().model.help_open);
    w.key(Key::Enter);
    assert!(w.h.state().model.help_open);
    assert!(w.h.state().model.graph_target.is_none());
    assert!(!contains(&w, "Relations · C-0013"));
    w.key(Key::Escape);
    assert!(!w.h.state().model.help_open);
}

#[test]
fn escape_dismisses_revision_picker_before_document_navigation() {
    let mut w = open(WIDE);
    open_tab(&mut w, "C-0013");
    w.ctrl(Key::R);
    assert!(w.h.state().model.picker_open);
    w.key(Key::Escape);
    assert!(!w.h.state().model.picker_open);
    assert!(w.h.state().model.graph_target.is_none());
    assert!(!contains(&w, "Relations · C-0013"));
    w.key(Key::Enter);
    assert_eq!(w.h.state().model.graph_target.as_deref(), Some("C-0013"));
}

#[test]
fn a_cached_historical_correction_stays_with_its_record_during_the_next_load() {
    let mut w = open(WIDE);
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.select("C-0012");
    w.settle();

    let (c12_key, c12_answer) =
        w.h.state()
            .model
            .retro
            .clone()
            .expect("C-0012 historical correction answer");
    assert_eq!(c12_key.1, "C-0012");
    assert!(matches!(
        &c12_answer,
        Ok(retro) if retro.status_changed && retro.now.status.as_deref() == Some("withdrawn")
    ));

    w.select("C-0013");
    w.settle();
    let revision = c12_key.0.clone();
    let model = &mut w.h.state_mut().model;
    model.retro = Some((c12_key.clone(), c12_answer.clone()));
    model.pending_retro = Some((revision, "C-0013".to_owned()));
    w.h.run();

    assert!(w.has(C13_TITLE));
    assert!(contains(&w, "loading corrections"));
    assert!(!contains(&w, "later correction: withdrawn"));
    let model = &w.h.state().model;
    assert_eq!(model.retro.as_ref().map(|(key, _)| key), Some(&c12_key));
    assert_eq!(
        model.pending_retro.as_ref().map(|(_, id)| id.as_str()),
        Some("C-0013")
    );
}

/// The id in its own cell of the Queue, in the bottom panel. Details, which is drawn earlier and
/// reaches as low, may name the same record, so the middle column bounds it on both sides.
fn queue_cell(w: &Win, id: &str) -> egui::Pos2 {
    let below = at(w, "Panel tab · Queue").bottom();
    let (left, right) = column(w);
    w.h.query_all_by_label(id)
        .map(|n| n.rect().center())
        .find(|p| p.x > left && p.x < right && p.y > below)
        .unwrap_or_else(|| panic!("no Queue row for {id}"))
}

#[test]
fn a_queue_row_previews_on_one_click_and_opens_a_tab_on_a_double_click() {
    let mut w = open(WIDE);
    let pos = queue_cell(&w, "Q-0001");
    click_at(&mut w, pos);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert_eq!(tabs_of(&w, "Q-0001"), 0, "one click opens no tab");

    w.h.state_mut().focus_tab(Tab::Queue);
    w.h.run();
    w.key(Key::Enter);
    assert_eq!(tabs_of(&w, "Q-0001"), 0, "Enter keeps the preview");

    // The low panel draws only the rows in view; T-0001 is the other one that needs the author.
    let pos = queue_cell(&w, "T-0001");
    double_click(&mut w, pos);
    assert_eq!(tabs_of(&w, "T-0001"), 1, "double click opens the tab");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("T-0001"));
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
}

/// Scrolls over `over` until a thing called `label` stands between `left` and `right` and above
/// `bottom`, and returns its centre.
fn scroll_to(
    w: &mut Win,
    label: &str,
    over: egui::Pos2,
    (left, right): (f32, f32),
    bottom: f32,
) -> egui::Pos2 {
    for _ in 0..40 {
        let found =
            w.h.query_all_by_label_contains(label)
                .map(|n| n.rect().center())
                .find(|p| p.x > left && p.x < right && p.y < bottom);
        if let Some(found) = found {
            return found;
        }
        wheel_down(w, over);
    }
    panic!("{label} never came into view");
}

#[test]
fn choosing_a_source_keeps_the_open_document() {
    let mut w = open(WIDE);
    w.select("Q-0001");
    w.clear_filter();
    open_tab(&mut w, "C-0013");
    assert_eq!(tabs_of(&w, "C-0013"), 1);

    // A supporting record inside the document.
    let page = column(&w);
    let over = w.h.get_by_label("Statement").rect().center();
    let bottom = at(&w, "Panel tab · Queue").top() - 20.0;
    for _ in 0..40 {
        let link =
            w.h.query_all_by_role_and_label(Role::Link, "S-0007")
                .map(|n| n.rect().center())
                .find(|p| p.x > page.0 && p.x < page.1 && p.y < bottom);
        if let Some(link) = link {
            click_at(&mut w, link);
            break;
        }
        wheel_down(&mut w, over);
    }
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));
    assert_eq!(tabs_of(&w, "C-0013"), 1, "document row");

    // The same source from Ctrl+K.
    w.select("S-0006");
    assert_eq!(tabs_of(&w, "C-0013"), 1, "Ctrl+K");

    // A support row of Details (it shows the selected record's sources).
    w.select("C-0013");
    w.clear_filter();
    w.h.state_mut().focus_tab(Tab::Evidence);
    w.h.run();
    let right = column(&w).1;
    let over = egui::pos2((right + WIDE.x) / 2.0, WIDE.y / 2.0);
    let row = scroll_to(&mut w, "S-0007", over, (right, WIDE.x), WIDE.y - 40.0);
    click_at(&mut w, row);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));
    assert_eq!(tabs_of(&w, "C-0013"), 1, "Details row");
    assert!(w.has(C13_TITLE));
}

#[test]
fn a_double_click_on_the_lowest_visible_queue_row_opens_that_row() {
    // The lowest row is whole in some heights and cut by the edge in others.
    let mut cut = 0;
    // Heights at which the bottom panel still grows with the window and has room for a row.
    for height in (520..=640).step_by(8) {
        cut += usize::from(double_click_the_lowest_queue_row(height as f32));
    }
    assert!(cut > 0, "some heights cut the lowest row");
}

/// Double-clicks the lowest row that shows at all; says whether the edge cut it.
fn double_click_the_lowest_queue_row(height: f32) -> bool {
    let mut w = open(egui::vec2(1280.0, height));
    let ids: Vec<String> =
        w.h.state()
            .model
            .queue_view()
            .unwrap()
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .map(|r| r.id.clone())
            .collect();
    // The panel ends over the status line, less its own margin.
    let edge =
        w.h.query_all_by_label_contains("Queue · Tab")
            .next()
            .expect("the status line")
            .rect()
            .top()
            - 18.0;
    let below = at(&w, "Panel tab · Queue").bottom();
    let left = at(&w, "Hide panel · Records").right();
    // A row is 31 px high; a row the edge cuts shows only its upper part.
    const ROW: f32 = 31.0;
    let visible: Vec<(String, egui::Pos2, bool)> = ids
        .iter()
        .filter_map(|id| {
            let c =
                w.h.query_all_by_label(id)
                    .map(|n| n.rect().center())
                    .find(|p| p.x > left && p.y > below)?;
            let (top, bottom) = (c.y - ROW / 2.0, c.y + ROW / 2.0);
            if top >= edge - 8.0 {
                return None;
            }
            let shown_bottom = bottom.min(edge - 1.0);
            Some((
                id.clone(),
                egui::pos2(c.x, (top + shown_bottom) / 2.0),
                bottom > edge,
            ))
        })
        .collect();
    assert!(
        visible.len() < ids.len(),
        "the window is small enough for rows to lie below"
    );
    let (id, pos, was_cut) = visible
        .iter()
        .max_by(|a, b| a.1.y.total_cmp(&b.1.y))
        .cloned()
        .expect("a visible row");
    // As with a hand: the table has drawn the frames between the two clicks.
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    w.h.ctx
        .options_mut(|o| o.input_options.max_double_click_delay = 2.0);
    for click in 0..2 {
        for pressed in [true, false] {
            w.h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
        }
        w.h.step();
        if click == 0 {
            for _ in 0..3 {
                w.h.step();
            }
        }
    }
    w.settle();
    w.h.run();
    assert_eq!(
        tabs_of(&w, &id),
        1,
        "height {height}: the double-clicked row {id} opened"
    );
    let records =
        w.h.state()
            .repo_tabs()
            .iter()
            .filter(|t| t.record.is_some())
            .count();
    assert_eq!(records, 1, "and no other record opened");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some(id.as_str()));
    was_cut
}
