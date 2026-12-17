//! The DevTool editor on its own, for the `devtool_editor` snapshot: its fixed look and the profile
//! bar, with the pickers closed. `UPDATE_SNAPSHOTS=true cargo test -p pulse-ui --features snapshots`.
#![cfg(feature = "snapshots")]

use pulse_ui::{devtool, theme};

#[test]
fn devtool_editor() {
    let mut h = egui_kittest::Harness::builder()
        .with_size(eframe::egui::vec2(440.0, 900.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, d: &mut devtool::DevTool| {
                theme::apply(ui.ctx());
                devtool::editor(ui, d);
            },
            devtool::DevTool::default(),
        );
    h.run();
    h.snapshot("devtool_editor");
}
