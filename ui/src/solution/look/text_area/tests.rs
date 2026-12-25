use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn the_field_is_named_and_at_least_as_high_as_its_css() {
    let h = window(220., |ui| {
        let mut words = "long ".repeat(200);
        show(ui, Id::unique("test-text"), "Reason", "Why", &mut words, 2);
    });
    let rect = h.get_by_label("Reason").rect();
    assert!(rect.height() >= MIN_HEIGHT - 0.5 && rect.right() <= 220.0 + 0.5);
}
