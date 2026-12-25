use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn the_search_box_starts_near_the_top() {
    let h = window(400., |ui| {
        search(&ui.ctx().clone(), Id::unique("test-search"), |ui| {
            ui.label("Rows")
        });
    });
    assert!((h.get_by_label("Rows").rect().top() - SEARCH_TOP).abs() < 4.0);
}
