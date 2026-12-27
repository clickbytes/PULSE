use super::super::common::window;
use super::*;
use egui_kittest::kittest::Queryable;

#[test]
fn the_box_is_as_wide_as_asked_whatever_it_says() {
    let long = "Search or type a command ".repeat(20);
    let h = window(300.0, move |ui| {
        show(ui, &long, "Ctrl+P", "Palette", 180.0);
    });
    assert_eq!(
        h.get_by_label("Palette").rect().size(),
        vec2(180.0, height())
    );
}

#[test]
fn it_takes_a_third_of_the_window_up_to_a_limit() {
    assert_eq!(width_for(1000.0), 300.0);
    assert_eq!(width_for(900.0), 270.0);
    assert_eq!(width_for(1200.0), 408.0);
    assert_eq!(width_for(2000.0), 500.0);
}
