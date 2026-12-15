use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use pulse_ui::PulseApp;

#[test]
fn a_window_without_a_repository_shows_the_start_card() {
    // egui_dock 0.23 draws its splitters without an accessible name, which kittest's
    // accessibility check rejects; see ui/SPIKE.md. The check stays off until that is resolved.
    let mut harness = Harness::builder()
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), PulseApp::new(None));
    harness.run();
    // No repository: the start card, not the panels.
    harness.get_by_label("Open a research repository");
}
