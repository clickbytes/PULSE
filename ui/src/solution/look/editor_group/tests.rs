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
    assert!((split.height() - 24.0).abs() < 0.5);
    assert!(split.right() <= 200.0 + 0.5);
    assert!(h.get_by_label("Back").rect().right() <= 200.0 - TOOLS_PAD + 0.5);
    assert!(h.get_by_label("Back").accesskit_node().is_disabled());
}

#[test]
fn the_tools_of_a_group_are_clicked_on_the_least_target() {
    for (theme, side) in [(theme::Theme::default(), 24.0), (theme::readable(), 28.0)] {
        theme::with_local(theme, || {
            let h = window(300., |ui| {
                top(
                    ui,
                    "group",
                    |_| {},
                    |ui| {
                        tool(ui, Icon::Inspector, "Split", "Ctrl+\\", false);
                        tool(ui, Icon::Corners, "Details", "F4", false);
                    },
                );
            });
            let [split, details] = ["Split", "Details"].map(|name| h.get_by_label(name).rect());
            assert_eq!(split.size(), vec2(side, side));
            assert!(split.right() <= details.left() + 0.01);
        });
    }
}
