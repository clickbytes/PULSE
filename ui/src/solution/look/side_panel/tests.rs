use super::super::common::window;
use super::*;
use egui_kittest::kittest::Queryable;

#[test]
fn the_head_keeps_its_tools_in_view_beside_a_long_title() {
    let title = "A title far too long for a narrow side of the window";
    let h = window(200.0, move |ui| {
        head(ui, Side::Left, title, |ui| {
            tool(ui, Icon::Plus, "Enlarge panel · Lab", false);
        });
    });
    let enlarge = h.get_by_label("Enlarge panel · Lab").rect();
    assert_eq!(enlarge.size(), vec2(TOOL, TOOL));
    assert!(enlarge.right() <= 200.0);
    let words = h.get_by_label(title).rect();
    assert!(words.right() <= enlarge.left() + 0.5);
}
