use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn a_short_path_has_the_height_of_the_line_and_a_long_one_wraps_inside_the_window() {
    let long = "SEED + SYNAPSE › SEED › Claim C-017 › version 2 › compare ".repeat(4);
    let name = long.clone();
    let h = window(200., move |ui| {
        show(ui, "SEED + SYNAPSE › SEED");
        show(ui, &long);
    });
    let short = h.get_by_label("SEED + SYNAPSE › SEED").rect();
    assert!((short.height() - HEIGHT).abs() < 0.5);
    let wrapped = h.get_by_label(&name).rect();
    assert!(wrapped.height() > HEIGHT && wrapped.right() <= 200.0 + 0.5);
}
