//! docs/THEME-COMPARE.md row 4: the side tree is kept between 200 and 320 px, whatever the saved
//! layout or a drag left; the Inspector column is kept between 270 and 380 px.

mod support;
#[allow(unused_imports)]
use pulse_ui::DockExt;

use eframe::egui;
use egui_kittest::Harness;
use pulse_ui::{PulseApp, Tab};
use support::clone_bundle;

#[test]
fn a_wide_saved_sidebar_is_brought_back_to_320_px() {
    let (_t, repo) = clone_bundle("half-life-3");
    let mut app = PulseApp::new(Some(&repo));
    // As in the owner's run: the Explorer's split at half the window.
    let node = app.dock.find_kind(Tab::Explorer).unwrap().node;
    let parent = node.parent().unwrap();
    if let egui_dock::Node::Horizontal(s) = &mut app.dock.main_surface_mut()[parent] {
        s.fraction = 0.5;
    } else {
        panic!("the Explorer is the left child of a horizontal split");
    }
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    for _ in 0..6 {
        h.run();
    }
    let path = h.state().dock.find_kind(Tab::Explorer).unwrap();
    let rect = h.state().dock.main_surface()[path.node].rect().unwrap();
    assert!(
        rect.width() <= 322.0 && rect.width() >= 198.0,
        "Explorer is {} px wide",
        rect.width()
    );
}

#[test]
fn a_wide_window_keeps_the_inspector_column_within_380_px() {
    let (_t, repo) = clone_bundle("half-life-3");
    let app = PulseApp::new(Some(&repo));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1920.0, 1080.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    for _ in 0..6 {
        h.run();
    }
    for tab in [Tab::Inspector, Tab::Evidence] {
        let path = h.state().dock.find_kind(tab).unwrap();
        let rect = h.state().dock.main_surface()[path.node].rect().unwrap();
        assert!(
            rect.width() <= 382.0 && rect.width() >= 268.0,
            "the column is {} px wide",
            rect.width()
        );
    }
}
