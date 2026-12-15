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
    w.ctrl(Key::K);
    w.key(Key::Backspace);
    w.key(Key::Enter);
    w.key(Key::Escape);
    w.h.snapshot("window_c0013");
}

#[test]
fn snapshot_queue_row_selected() {
    let mut w = window();
    w.key(Key::J);
    w.key(Key::J);
    w.h.snapshot("window_queue_selected");
}
