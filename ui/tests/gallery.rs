//! The component gallery (docs/THEME.md T7): every widget in each state, as one PNG.
//! `UPDATE_SNAPSHOTS=true cargo test -p pulse-ui --features snapshots`.
#![cfg(feature = "snapshots")]

#[test]
fn gallery() {
    let mut h = egui_kittest::Harness::builder()
        .with_size(eframe::egui::vec2(500.0, 1060.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui(|ui| pulse_ui::theme::gallery(ui));
    h.run();
    h.snapshot("gallery");
}
