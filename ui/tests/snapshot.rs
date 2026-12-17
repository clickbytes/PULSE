//! Local PNG snapshots (needs a GPU): `cargo test -p pulse-ui --features snapshots`.
//! `UPDATE_SNAPSHOTS=1` writes new images; they land in `ui/tests/snapshots/`.
#![cfg(feature = "snapshots")]
mod support;
use eframe::egui::Key;
use egui_kittest::kittest::Queryable;
use support::window_stable;

fn win(name: &str) -> support::Win {
    window_stable(name, eframe::egui::vec2(1280.0, 800.0))
}

#[test]
fn snapshot_c0013_selected() {
    let mut w = win("snapshot_c0013_selected");
    w.select("C-0013");
    // Clear the filter text the jump left behind, so the whole queue is visible.
    w.clear_filter();
    w.h.snapshot("window_c0013");
}

#[test]
fn snapshot_relations_c0013() {
    let mut w = win("snapshot_relations_c0013");
    w.select("C-0013");
    w.clear_filter();
    w.h.get_by_label("Relations").click();
    for _ in 0..40 {
        w.h.run();
    }
    w.h.snapshot("window_relations_c0013");
}

#[test]
fn snapshot_queue_row_selected() {
    let mut w = win("snapshot_queue_row_selected");
    w.key(Key::J);
    w.key(Key::J);
    w.h.snapshot("window_queue_selected");
}

#[test]
fn snapshot_retro_c0012_at_9444f6d_parent() {
    let mut w = win("snapshot_retro_c0012_at_9444f6d_parent");
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.select("C-0012");
    w.clear_filter();
    w.h.snapshot("window_retro_c0012");
}

#[test]
fn snapshot_narrow_800() {
    let mut w = window_stable("snapshot_narrow_800", eframe::egui::vec2(800.0, 700.0));
    w.key(Key::J);
    w.h.snapshot("window_narrow");
}

#[test]
fn snapshot_history_c0012_at_head() {
    let mut w = win("snapshot_history_c0012_at_head");
    w.select("C-0012");
    w.h.state_mut().focus_tab(pulse_ui::Tab::History);
    w.h.run();
    w.h.snapshot("window_history_c0012");
}

#[test]
fn snapshot_start_screen() {
    let app = pulse_ui::PulseApp::new(None);
    let mut h = egui_kittest::Harness::builder()
        .with_size(eframe::egui::vec2(1000.0, 600.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut pulse_ui::PulseApp| app.draw(ui), app);
    h.run();
    h.snapshot("window_start");
}

#[test]
fn snapshot_help_overlay() {
    let mut w = win("snapshot_help_overlay");
    w.key(Key::F1);
    w.h.snapshot("window_help");
}

/// The start dialog with a projects folder of three repositories, one pinned project and one
/// pinned folder that is gone (docs/SHELL.md slice 1). The folders live under the target folder,
/// so their paths, and the image, stay the same between runs on one machine.
#[test]
fn snapshot_projects_dialog() {
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("shell-snapshot");
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("projects");
    for name in ["fate-of-carbon", "half-life-3", "time-matters"] {
        std::fs::create_dir_all(root.join(name).join(".git")).unwrap();
    }
    let elsewhere = base.join("elsewhere").join("seed");
    std::fs::create_dir_all(elsewhere.join(".git")).unwrap();
    let gone = base.join("old-thing");
    std::fs::create_dir_all(&gone).unwrap();
    let mut app = pulse_ui::PulseApp::new(None);
    for (p, as_root) in [(&root, true), (&elsewhere, false), (&gone, false)] {
        app.model.open_text = p.display().to_string();
        app.model.add_project(as_root);
    }
    std::fs::remove_dir_all(&gone).unwrap();
    app.model.rescan_projects();
    app.model.project_note = None;
    app.model.project_sel = 2;
    let mut h = egui_kittest::Harness::builder()
        .with_size(eframe::egui::vec2(1100.0, 700.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut pulse_ui::PulseApp| app.draw(ui), app);
    h.run();
    // The scan runs on its own thread (S1b): draw until its answer is in.
    let t = std::time::Instant::now();
    while h.state().model.is_pending() && t.elapsed() < std::time::Duration::from_secs(10) {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run();
    }
    h.snapshot("window_projects");
}

#[test]
fn snapshot_suggestions() {
    let mut w = win("snapshot_suggestions");
    w.ctrl(Key::K);
    w.h.event(eframe::egui::Event::Text("re".to_string()));
    w.settle();
    w.key(Key::ArrowDown);
    w.h.snapshot("window_suggest");
}

#[test]
fn snapshot_wide_1920() {
    let mut w = window_stable("snapshot_wide_1920", eframe::egui::vec2(1920.0, 1080.0));
    w.select("C-0013");
    w.clear_filter();
    w.h.snapshot("window_wide");
}
