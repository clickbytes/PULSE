use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn a_dialog_is_named_and_stays_inside_a_narrow_window() {
    let h = window(220., |ui| {
        plain(
            &ui.ctx().clone(),
            Id::unique("test-dialog"),
            "A title that is longer than the dialog is wide, by far",
            "Close",
            |ui| ui.label("Body"),
        );
    });
    let close = h.get_by_label("Close").rect();
    assert!(close.right() <= 220.0 && close.left() >= 0.0);
    h.get_by_label("Body");
}

#[test]
fn the_search_box_starts_near_the_top() {
    let h = window(400., |ui| {
        search(&ui.ctx().clone(), Id::unique("test-search"), |ui| {
            ui.label("Rows")
        });
    });
    assert!((h.get_by_label("Rows").rect().top() - SEARCH_TOP).abs() < 4.0);
}
