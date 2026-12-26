//! A plain repository in the frame of the lab window, behind the switch (issue #46).
mod repo_support;
mod support;

use eframe::egui::{self, Key, Modifiers};
use pulse_ui::{Tab, TabId};
use repo_support::{at, click, double_click, open, restart, shows, tree_row, WIDE};
use support::{window, Win};

fn all_places(w: &Win) -> [bool; 3] {
    [shows(w, "Records"), shows(w, "Queue"), shows(w, "Details")]
}

fn saved(w: &mut Win) -> serde_json::Value {
    w.h.state_mut().save_now();
    serde_json::from_str(&std::fs::read_to_string(&w.state).unwrap()).unwrap()
}

#[test]
fn with_the_switch_off_the_old_window_is_drawn() {
    let w = window();
    assert!(w.has("Explorer (Ctrl+B)"), "the rail of the old window");
    assert!(!w.has("Records panel"), "no rail of the new frame");
    assert!(!w.has("Panel tab · Queue"), "no bottom panel");
}

#[test]
fn the_fixture_stands_in_the_new_places() {
    let mut w = open(WIDE);
    assert_eq!(all_places(&w), [true; 3]);
    assert!(!w.has("Explorer (Ctrl+B)"), "the old rail is gone");
    assert!(w.has("Records panel"));
    // The tree on the left.
    assert!(tree_row(&w, "Q-0003").right() < WIDE.x / 3.0);
    // Queue and History share the bottom place, the Queue in front.
    let queue = at(&w, "Panel tab · Queue");
    let history = at(&w, "Panel tab · History");
    assert!(queue.top() > WIDE.y / 2.0);
    assert!(history.left() > queue.left());
    assert!((history.top() - queue.top()).abs() < 1.0);
    assert!(at(&w, "11 shown of 11").top() > queue.top());
    // The Inspector stands as Details, on the right: empty at first, then with the record chosen.
    let right = WIDE.x * 2.0 / 3.0;
    assert!(at(&w, "Hide panel · Details").left() > right);
    assert!(at(&w, "No record selected").left() > right);
    w.select("Q-0003");
    w.h.run();
    assert!(!w.has("No record selected"));
    assert!(at(&w, "Open in tab").left() > right);
    assert!(at(&w, "Show relations").left() > right);
}

#[test]
fn a_double_click_opens_a_record_and_closing_returns_to_the_queue() {
    let mut w = open(WIDE);
    click(&mut w, "Panel tab · History");
    assert!(shows(&w, "History"));
    let row = tree_row(&w, "Q-0003").center();
    double_click(&mut w, row);
    let record = TabId::record("Q-0003");
    assert!(w.h.state().repo_tabs().contains(&record));
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    click(&mut w, "Close Q-0003");
    assert!(!w.h.state().repo_tabs().contains(&record));
    assert!(!w.has("Close Q-0003"));
    assert!(shows(&w, "Queue"), "back at the queue");
    assert_eq!(w.h.state().model.focus, Tab::Queue);
}

#[test]
fn the_keys_move_the_places_and_a_restart_keeps_them() {
    let mut w = open(WIDE);
    w.ctrl(Key::B);
    w.h.run();
    assert_eq!(all_places(&w), [false, true, true]);
    w.ctrl(Key::J);
    w.h.run();
    assert_eq!(all_places(&w), [false, false, true]);
    w.key(Key::F4);
    w.h.run();
    assert_eq!(all_places(&w), [false; 3]);
    restart(&mut w, WIDE, true);
    assert_eq!(all_places(&w), [false; 3], "kept across a restart");
    w.h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Num0);
    w.settle();
    w.h.run();
    assert_eq!(all_places(&w), [true; 3]);
    w.ctrl(Key::B);
    w.ctrl(Key::B);
    w.h.run();
    assert!(shows(&w, "Records"), "the same key shows it again");
}

#[test]
fn the_old_and_the_new_window_read_each_others_state_file() {
    // Written by the old window.
    let mut w = window();
    let file = saved(&mut w);
    assert!(file["ui"]["layout"]["dock"].is_object());
    assert!(file["ui"]["layout"].get("repo_frame").is_none());
    let (status, error) = restart(&mut w, WIDE, true);
    assert!(!error && !status.contains("not used"), "{status}");
    assert_eq!(all_places(&w), [true; 3]);
    // Written by the new one.
    w.ctrl(Key::B);
    w.h.run();
    let file = saved(&mut w);
    assert!(file["ui"]["layout"]["dock"].is_object());
    assert!(file["ui"]["layout"]["repo_frame"].is_object());
    let (status, error) = restart(&mut w, WIDE, false);
    assert!(!error && !status.contains("not used"), "{status}");
    assert!(w.has("Explorer (Ctrl+B)"), "the old window");
    assert!(w.h.state().dock.iter_all_tabs().count() > 0);
    // A save of the old window keeps what the new one wrote.
    w.ctrl(Key::J);
    let file = saved(&mut w);
    assert!(file["ui"]["layout"]["repo_frame"].is_object());
    restart(&mut w, WIDE, true);
    assert!(!shows(&w, "Records"), "still hidden in the new window");
}

#[test]
fn a_narrow_window_does_not_change_the_saved_sizes() {
    let mut w = open(WIDE);
    let details = at(&w, "Hide panel · Details");
    w.h.set_size(egui::vec2(780.0, 800.0));
    w.h.run();
    assert!(!shows(&w, "Details"), "one place at a time");
    click(&mut w, "Details panel");
    assert!(shows(&w, "Details"));
    click(&mut w, "Queue panel");
    assert!(shows(&w, "Queue"));
    assert!(w.has("Projects (Ctrl+O)") && w.has("All keys (F1)"));
    let file = saved(&mut w);
    assert!(file["ui"]["layout"]["repo_frame"]["layout"]["enlarged"].is_null());
    w.h.set_size(WIDE);
    w.h.run();
    w.h.run();
    assert_eq!(at(&w, "Hide panel · Details"), details);
}

#[test]
fn f4_does_nothing_under_the_open_dialog() {
    let mut w = open(WIDE);
    w.ctrl(Key::O);
    assert!(w.h.state().model.open_dialog);
    w.key(Key::F4);
    w.key(Key::Escape);
    w.h.run();
    assert!(!w.h.state().model.open_dialog);
    assert!(shows(&w, "Details"), "untouched");
    w.key(Key::F4);
    w.h.run();
    assert!(!shows(&w, "Details"), "and it works without the dialog");
}

#[cfg(feature = "snapshots")]
fn picture(name: &str, size: egui::Vec2) {
    let mut w = repo_support::open_stable(name, size);
    w.h.event(egui::Event::PointerGone);
    w.h.run();
    w.h.snapshot(name);
}

#[cfg(feature = "snapshots")]
#[test]
fn snapshot_repo_frame_1440() {
    picture("repo_frame_1440", egui::vec2(1440.0, 900.0));
}

#[cfg(feature = "snapshots")]
#[test]
fn snapshot_repo_frame_780() {
    picture("repo_frame_780", egui::vec2(780.0, 900.0));
}
