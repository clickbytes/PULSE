use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn long_lines_wrap_inside_the_box() {
    let long = "A sentence that is far too long for one line of a narrow box. ".repeat(3);
    let name = long.clone();
    let h = window(220., move |ui| {
        show(ui, |ui| ui.label(&long));
    });
    let rect = h.get_by_label(&name).rect();
    assert!(rect.left() >= 16.0 - 0.5 && rect.right() <= 220.0 - 16.0 + 0.5);
}
