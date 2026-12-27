//! The keys of the repository face (issue #55): one check per entry of the command catalogue, the
//! list of keys, "Open selected" and the developer tool.
mod repo_support;
mod support;

use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};
use pulse::command::CATALOG;
use pulse::git::Git;
use pulse_ui::{PulseApp, Tab, TabId};
use repo_support::{click, open, restart_in_polish, shows, WIDE};
use support::Win;

const INTRO: &str = "F1 or ? opens this list, Esc closes it.";

/// The names that have a test below, in the order of the catalogue.
const CHECKED: &[&str] = &[
    "select_next",
    "select_prev",
    "toggle_author_filter",
    "toggle_ready_filter",
    "set_filter_text",
    "set_revision",
    "capture",
    "reset_layout",
    "open_projects",
    "toggle_left",
    "toggle_bottom",
    "refresh",
    "focus_next_panel",
    "close_tab",
    "close_picker",
];

fn press(w: &mut Win, key: Key) {
    w.key(key);
    w.h.run();
}

fn chord(w: &mut Win, modifiers: Modifiers, key: Key) {
    w.h.key_press_modifiers(modifiers, key);
    w.settle();
    w.h.run();
}

fn rows(w: &Win) -> Vec<String> {
    let queue = w.h.state().model.queue_view().unwrap().as_ref().unwrap();
    queue.rows.iter().map(|row| row.id.clone()).collect()
}

fn selected(w: &Win) -> Option<String> {
    w.h.state().model.ui.selected.clone()
}

/// A text of the status line, which stands at the foot.
fn in_line(w: &Win, words: &str) -> bool {
    let foot = w.h.ctx.content_rect().bottom() - 70.0;
    w.h.query_all_by_label_contains(words)
        .any(|node| node.rect().top() >= foot)
}

fn has_tab(w: &Win, id: &str) -> bool {
    w.h.state().repo_tabs().contains(&TabId::record(id))
}

fn commit_something(w: &Win) -> String {
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false", "-c", "safe.directory=*", "-C"])
            .arg(&w.repo)
            .args(args)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    git(&["commit", "--allow-empty", "-m", "later"]);
    git(&["rev-parse", "HEAD"])
}

#[test]
fn every_key_of_the_catalogue_has_a_check() {
    let names: Vec<&str> = CATALOG.iter().map(|command| command.name).collect();
    assert_eq!(names, CHECKED);
}

// select_next
#[test]
fn j_and_down_take_the_next_row_of_the_queue() {
    let mut w = open(WIDE);
    let rows = rows(&w);
    press(&mut w, Key::J);
    assert_eq!(selected(&w).as_ref(), Some(&rows[0]));
    press(&mut w, Key::ArrowDown);
    assert_eq!(selected(&w).as_ref(), Some(&rows[1]));
}

// select_prev
#[test]
fn k_and_up_take_the_previous_row_of_the_queue() {
    let mut w = open(WIDE);
    let rows = rows(&w);
    for _ in 0..3 {
        press(&mut w, Key::J);
    }
    assert_eq!(selected(&w).as_ref(), Some(&rows[2]));
    press(&mut w, Key::K);
    assert_eq!(selected(&w).as_ref(), Some(&rows[1]));
    press(&mut w, Key::ArrowUp);
    assert_eq!(selected(&w).as_ref(), Some(&rows[0]));
}

// toggle_author_filter
#[test]
fn a_shows_only_what_needs_the_author() {
    let mut w = open(WIDE);
    press(&mut w, Key::A);
    assert!(w.has("2 shown of 11"));
    press(&mut w, Key::A);
    assert!(w.has("11 shown of 11"));
}

// toggle_ready_filter
#[test]
fn e_shows_only_what_is_ready() {
    let mut w = open(WIDE);
    press(&mut w, Key::E);
    assert!(w.h.state().model.ui.filter.only_ready);
    let queue = w.h.state().model.queue_view().unwrap().as_ref().unwrap();
    assert!(queue.rows.iter().all(|row| row.ready));
    press(&mut w, Key::E);
    assert!(!w.h.state().model.ui.filter.only_ready);
}

// set_filter_text
#[test]
fn ctrl_k_searches_and_enter_selects_the_record() {
    let mut w = open(WIDE);
    w.ctrl(Key::K);
    w.h.run();
    assert!(w.h.state().model.search_open);
    w.type_enter("Q-0003");
    w.h.run();
    assert_eq!(selected(&w).as_deref(), Some("Q-0003"));
    assert!(!w.h.state().model.search_open);
}

// set_revision
#[test]
fn ctrl_r_opens_the_choice_of_revision() {
    let mut w = open(WIDE);
    assert!(!w.has("Typed revision"));
    chord(&mut w, Modifiers::COMMAND, Key::R);
    assert!(w.has("Typed revision"));
}

// capture
#[test]
fn ctrl_s_freezes_the_selected_record() {
    let mut w = open(WIDE);
    w.select("Q-0003");
    chord(&mut w, Modifiers::COMMAND, Key::S);
    let commit = w.h.state().model.short_commit();
    assert!(w.h.state().model.last_captured.is_some());
    assert!(in_line(&w, &format!("froze Q-0003 at {commit}")));
}

// reset_layout
#[test]
fn ctrl_shift_0_restores_the_places_and_the_pages() {
    let mut w = open(WIDE);
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    chord(&mut w, Modifiers::COMMAND, Key::B);
    assert!(!shows(&w, "Records"));
    chord(&mut w, Modifiers::COMMAND | Modifiers::SHIFT, Key::Num0);
    assert!(shows(&w, "Records"));
    assert_eq!(w.h.state().repo_tabs(), [TabId::from(Tab::Relations)]);
}

// open_projects
#[test]
fn ctrl_o_opens_the_projects() {
    let mut w = open(WIDE);
    chord(&mut w, Modifiers::COMMAND, Key::O);
    assert!(w.has("Add folder"));
    press(&mut w, Key::Escape);
    assert!(!w.has("Add folder"));
}

// toggle_left
#[test]
fn ctrl_b_hides_and_shows_the_records() {
    let mut w = open(WIDE);
    chord(&mut w, Modifiers::COMMAND, Key::B);
    assert!(!shows(&w, "Records"));
    chord(&mut w, Modifiers::COMMAND, Key::B);
    assert!(shows(&w, "Records"));
}

// toggle_bottom
#[test]
fn ctrl_j_hides_and_shows_the_queue_and_history() {
    let mut w = open(WIDE);
    chord(&mut w, Modifiers::COMMAND, Key::J);
    assert!(!shows(&w, "Queue"));
    chord(&mut w, Modifiers::COMMAND, Key::J);
    assert!(shows(&w, "Queue"));
}

// refresh
#[test]
fn f5_reads_head_again() {
    let mut w = open(WIDE);
    let new = commit_something(&w);
    press(&mut w, Key::F5);
    assert_eq!(w.h.state().model.short_commit(), Git::short(&new));
}

// focus_next_panel
#[test]
fn tab_and_shift_tab_move_the_keys_between_the_panels() {
    let mut w = open(WIDE);
    assert!(in_line(&w, "Queue · Tab"));
    for name in ["Details", "Details · sources", "History", "Queue"] {
        press(&mut w, Key::Tab);
        assert!(in_line(&w, &format!("{name} · Tab")), "{name}");
    }
    chord(&mut w, Modifiers::SHIFT, Key::Tab);
    assert!(in_line(&w, "History · Tab"));
}

// close_tab
#[test]
fn ctrl_w_closes_the_page_but_never_the_queue() {
    let mut w = open(WIDE);
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();
    chord(&mut w, Modifiers::COMMAND, Key::W);
    assert!(!has_tab(&w, "C-0013"));
    assert_eq!(w.h.state().model.focus, Tab::Queue);
    chord(&mut w, Modifiers::COMMAND, Key::W);
    assert!(in_line(&w, "Error: The Queue cannot be closed"));
}

// close_picker
#[test]
fn escape_closes_the_choice_of_revision() {
    let mut w = open(WIDE);
    chord(&mut w, Modifiers::COMMAND, Key::R);
    press(&mut w, Key::Escape);
    assert!(!w.has("Typed revision"));
}

#[test]
fn f1_and_the_question_mark_list_every_key() {
    let mut w = open(WIDE);
    press(&mut w, Key::F1);
    assert!(w.has(INTRO));
    for command in CATALOG {
        assert!(w.has(command.key), "{}", command.key);
    }
    for key in [
        "Shift+Enter",
        "F12",
        "Alt+Left / Alt+Right",
        "Ctrl+\\",
        "F4",
    ] {
        assert!(w.has(key), "{key}");
    }
    assert_eq!(w.has("Ctrl+F12"), cfg!(debug_assertions));
    press(&mut w, Key::Escape);
    assert!(!w.has(INTRO));
    chord(&mut w, Modifiers::SHIFT, Key::Questionmark);
    assert!(w.has(INTRO));
    click(&mut w, "Close");
    assert!(!w.has(INTRO));
}

#[test]
fn the_list_of_keys_is_polish_in_a_polish_window() {
    let mut w = open(WIDE);
    restart_in_polish(&mut w, WIDE);
    press(&mut w, Key::F1);
    assert!(w.has("F1 lub ? otwiera tę listę, Esc ją zamyka."));
    assert!(w.has("następny wiersz kolejki"));
    for command in CATALOG {
        assert!(w.has(command.key), "{}", command.key);
        assert!(!w.has(command.help), "still in English: {}", command.name);
    }
}

#[test]
fn f12_opens_the_selected_record_and_leaves_the_developer_tool_shut() {
    let mut w = open(WIDE);
    press(&mut w, Key::F12);
    assert!(in_line(&w, "Error: nothing is selected"));
    w.select("Q-0003");
    press(&mut w, Key::F12);
    assert!(has_tab(&w, "Q-0003"));
    assert!(!w.h.state().model.devtool.open);
}

#[test]
fn f12_does_nothing_behind_the_search() {
    let mut w = open(WIDE);
    press(&mut w, Key::J);
    let id = selected(&w).unwrap();
    w.ctrl(Key::K);
    w.h.run();
    press(&mut w, Key::F12);
    assert!(!has_tab(&w, &id));
}

/// The old window keeps F12 for the developer tool; `devtool.rs` checks its editor.
#[cfg(debug_assertions)]
#[test]
fn ctrl_f12_opens_the_developer_tool() {
    let mut w = open(WIDE);
    press(&mut w, Key::J);
    let id = selected(&w).unwrap();
    chord(&mut w, Modifiers::COMMAND, Key::F12);
    assert!(w.h.state().model.devtool.open);
    assert!(!has_tab(&w, &id));
}

/// On the start card there is nothing to open, and the list of keys is still there.
#[test]
fn f1_works_without_a_repository_and_f12_does_nothing() {
    let mut app = PulseApp::with_state(None, None);
    app.set_repo_frame(true);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    h.run();
    h.key_press(Key::F12);
    h.run();
    assert!(h.state().repo_tabs().iter().all(|tab| tab.record.is_none()));
    h.key_press(Key::F1);
    h.run();
    assert!(h.query_all_by_label(INTRO).next().is_some());
}
