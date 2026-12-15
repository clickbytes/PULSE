use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use pulse_ui::PulseApp;

#[test]
fn queue_tab_is_visible_after_one_frame() {
    // egui_dock 0.23 draws its splitters without an accessible name, which kittest's
    // accessibility check rejects; see ui/SPIKE.md. The check stays off until that is resolved.
    let mut harness = Harness::builder()
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), PulseApp::new(None));
    harness.run();
    harness.get_by_label("Queue");
    harness.get_by_label("Inspector");
    harness.get_by_label("Evidence");
    harness.get_by_label("History");
}
