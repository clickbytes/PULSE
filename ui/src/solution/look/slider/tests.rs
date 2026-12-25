use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn the_slider_is_named_and_keeps_its_least_width() {
    let h = window(220., |ui| {
        let mut value = 3.0;
        show(ui, "Upper end", &mut value, 0.0..=10.0, 1.0);
    });
    assert!(h.get_by_label("Upper end").rect().width() >= LEAST - 0.5);
}
