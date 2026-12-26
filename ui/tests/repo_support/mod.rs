//! Shared by the tests of the repository face (`ui/tests/repo_<name>.rs`): the fixture repository
//! opened in the new frame, and how to find things in it. A test file declares `mod support;`
//! before `mod repo_support;`.
#![allow(dead_code)]
use crate::support::{window_sized, window_stable, Win};
use eframe::egui::{self, Rect};
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;

pub const WIDE: egui::Vec2 = egui::vec2(1280.0, 800.0);

fn switch_on(w: &mut Win) {
    w.h.state_mut().set_repo_frame(true);
    w.settle();
    w.h.run();
}

/// The fixture repository in the new frame.
pub fn open(size: egui::Vec2) -> Win {
    let mut w = window_sized(size);
    switch_on(&mut w);
    w
}

/// As `open`, in a folder whose path is the same on every run, for pictures.
pub fn open_stable(name: &str, size: egui::Vec2) -> Win {
    let mut w = window_stable(name, size);
    switch_on(&mut w);
    w
}

/// Closes the window and opens it again on the same state file, with the new frame on or off.
/// The message of the start is returned, as it stands before anything is drawn.
pub fn restart(w: &mut Win, size: egui::Vec2, on: bool) -> (String, bool) {
    w.h.state_mut().save_now();
    let mut app = PulseApp::with_state(Some(&w.repo), Some(w.state.clone()));
    app.set_repo_frame(on);
    let message = (app.model.status.clone(), app.model.status_is_error);
    w.h = Harness::builder()
        .with_size(size)
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    w.settle();
    w.steady_caret();
    message
}

/// Clicks the one thing called `label`.
pub fn click(w: &mut Win, label: &str) {
    w.h.get_by_label(label).click();
    w.settle();
    w.h.run();
}

/// Where the one thing called `label` stands.
pub fn at(w: &Win, label: &str) -> Rect {
    w.h.get_by_label(label).rect()
}

/// Whether a place shows: every head has its own "Hide panel" button. `title` is that of the
/// panel in front: "Records", "Queue", "History" or "Details".
pub fn shows(w: &Win, title: &str) -> bool {
    w.has(&format!("Hide panel · {title}"))
}

/// The row of a record in the records tree: the leftmost thing that carries its id (the queue
/// repeats the id further right).
pub fn tree_row(w: &Win, id: &str) -> Rect {
    w.h.query_all_by_label(id)
        .map(|node| node.rect())
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap_or_else(|| panic!("no row {id}"))
}

pub fn double_click(w: &mut Win, pos: egui::Pos2) {
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    // kittest advances the clock a quarter second per frame, so the delay that makes two clicks
    // a double click is widened.
    w.h.ctx
        .options_mut(|o| o.input_options.max_double_click_delay = 1.0);
    for _ in 0..2 {
        for pressed in [true, false] {
            w.h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
        }
        w.h.step();
    }
    w.settle();
    w.h.run();
}

/// Closes the window and opens it again in Polish, in the new frame. The language is a saved
/// preference of the lab window, so it is set in the state file.
pub fn restart_in_polish(w: &mut Win, size: egui::Vec2) {
    w.h.state_mut().save_now();
    let file = std::fs::read_to_string(&w.state).unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&file).unwrap();
    file["ui"]["layout"]["solutions"]["pl"] = true.into();
    std::fs::write(&w.state, file.to_string()).unwrap();
    let mut app = PulseApp::with_state(Some(&w.repo), Some(w.state.clone()));
    app.set_repo_frame(true);
    w.h = Harness::builder()
        .with_size(size)
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    w.settle();
    w.steady_caret();
}
