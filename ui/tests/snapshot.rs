//! Local PNG snapshots (needs a GPU): `cargo test -p pulse-ui --features snapshots`.
//! `UPDATE_SNAPSHOTS=1` writes new images; they land in `ui/tests/snapshots/`.
#![cfg(feature = "snapshots")]
mod support;
use eframe::egui::Key;
use support::window;

#[test]
fn snapshot_c0013_selected() {
    let mut w = window();
    w.select("C-0013");
    // Clear the filter text the jump left behind, so the whole queue is visible.
    w.clear_filter();
    w.h.snapshot("window_c0013");
}

#[test]
fn snapshot_queue_row_selected() {
    let mut w = window();
    w.key(Key::J);
    w.key(Key::J);
    w.h.snapshot("window_queue_selected");
}

#[test]
fn snapshot_retro_c0012_at_9444f6d_parent() {
    let mut w = window();
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.select("C-0012");
    w.clear_filter();
    w.h.snapshot("window_retro_c0012");
}

#[test]
fn snapshot_narrow_800() {
    let mut w = support::window_sized(eframe::egui::vec2(800.0, 700.0));
    w.key(Key::J);
    w.h.snapshot("window_narrow");
}

#[test]
fn snapshot_history_c0012_at_head() {
    let mut w = window();
    w.select("C-0012");
    w.h.state_mut().focus_tab(pulse_ui::Tab::History);
    w.h.run();
    w.h.snapshot("window_history_c0012");
}
