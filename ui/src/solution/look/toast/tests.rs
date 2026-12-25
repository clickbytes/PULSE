use super::super::common::window;
use super::*;
use egui_kittest::kittest::Queryable;

#[test]
fn a_long_message_wraps_and_stays_inside_the_window() {
    let words = "Nothing was saved yet. The draft keeps what you typed. ".repeat(3);
    let said = words.clone();
    let mut h = window(240.0, move |ui| {
        show(ui.ctx(), &said);
    });
    h.run();
    let rect = h.get_by_label(&words).rect();
    assert!(rect.left() >= 0.0 && rect.right() <= 240.0);
    assert!(rect.bottom() <= 320.0 - FOOT);
}
