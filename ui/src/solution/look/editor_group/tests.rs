use super::{super::common::window, *};
use egui_kittest::kittest::{NodeT, Queryable};

#[test]
fn the_tools_stay_at_the_right_end_however_wide_the_tabs_are() {
    let mut h = window(200., |ui| {
        top(
            ui,
            "group",
            |ui| {
                for index in 0..8 {
                    ui.label(format!("A rather long tab title {index}"));
                }
            },
            |ui| {
                tool(ui, Icon::Inspector, "Split", "Ctrl+\\", false);
                word(ui, "Back", false);
            },
        );
    });
    h.run();
    let split = h.get_by_label("Split").rect();
    assert!((split.height() - TOOL).abs() < 0.5);
    assert!(split.right() <= 200.0 + 0.5);
    assert!(h.get_by_label("Back").rect().right() <= 200.0 - TOOLS_PAD + 0.5);
    assert!(h.get_by_label("Back").accesskit_node().is_disabled());
}
