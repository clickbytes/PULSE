use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn the_choice_is_named_and_no_wider_than_its_css() {
    let h = window(220., |ui| {
        show(
            ui,
            "test-select",
            "Grids",
            &["Both grids, the coarse one and the fine one together"],
            0,
        );
    });
    assert!(h.get_by_label("Grids").rect().width() <= WIDTH + 2.0);
}
