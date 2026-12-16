//! T7: layout and window state in the state file, Capture, narrow windows.
mod support;
use eframe::egui::{self, Key};
use pulse::git::Git;
use pulse::state::State;
use pulse_ui::{PulseApp, Tab};
use support::{clone_bundle, window, window_sized};

#[test]
fn a_moved_tab_is_restored_from_the_state_file() {
    let (tmp, repo) = clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    let mut app = PulseApp::with_state(Some(&repo), Some(state.clone()));
    let q = app.dock.find_tab(&Tab::Queue).unwrap();
    let e = app.dock.find_tab(&Tab::Evidence).unwrap();
    assert_ne!(
        q.node, e.node,
        "default layout: Evidence is not under the Queue"
    );
    // Move Evidence into the Queue's leaf. (Since docs/SHELL.md S2 the first leaf is the
    // Explorer's, so the Queue's leaf is named.)
    app.dock.remove_tab(e);
    let q = app.dock.find_tab(&Tab::Queue).unwrap();
    app.dock.main_surface_mut()[q.node].append_tab(Tab::Evidence);
    app.save_now();
    let app2 = PulseApp::with_state(Some(&repo), Some(state));
    let q2 = app2.dock.find_tab(&Tab::Queue).unwrap();
    let e2 = app2.dock.find_tab(&Tab::Evidence).unwrap();
    assert_eq!(q2.node, e2.node, "Evidence is where it was moved");
    assert_eq!(app2.model.status, "Layout restored");
}

#[test]
fn selection_revision_and_filter_come_back() {
    let (tmp, repo) = clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    let mut app = PulseApp::with_state(Some(&repo), Some(state.clone()));
    app.model
        .run(pulse::command::Command::Select("C-0013".into()));
    app.model.run(pulse::command::Command::ToggleAuthorFilter);
    app.save_now();
    let app2 = PulseApp::with_state(None, Some(state));
    assert_eq!(app2.model.ui.selected.as_deref(), Some("C-0013"));
    assert!(app2.model.ui.filter.only_author);
    assert_eq!(app2.model.repo.as_deref(), Some(repo.as_path()));
}

#[test]
fn a_corrupt_layout_gives_a_message_and_the_default() {
    let (tmp, repo) = clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    std::fs::write(
        &state,
        r#"{"version":1,"cursors":{},"snapshots":{},"ui":{"version":1,"layout":{"nonsense":true}}}"#,
    )
    .unwrap();
    let app = PulseApp::with_state(Some(&repo), Some(state.clone()));
    assert!(
        app.model.status.starts_with("saved window state not used"),
        "{}",
        app.model.status
    );
    assert!(app.model.status_is_error);
    let q = app.dock.find_tab(&Tab::Queue).unwrap();
    let i = app.dock.find_tab(&Tab::Inspector).unwrap();
    assert_ne!(q.node, i.node, "default layout");
    // A newer version is refused the same way.
    std::fs::write(
        &state,
        r#"{"version":1,"cursors":{},"snapshots":{},"ui":{"version":9}}"#,
    )
    .unwrap();
    let app = PulseApp::with_state(Some(&repo), Some(state));
    assert!(
        app.model.status.contains("version 9"),
        "{}",
        app.model.status
    );
}

#[test]
fn capture_with_ctrl_s_reopens_as_reported_at_the_old_revision() {
    let mut w = window();
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.select("C-0012");
    w.ctrl(Key::S);
    let m = &w.h.state().model;
    assert!(m.status.starts_with("froze C-0012 at "), "{}", m.status);
    let snap = m.last_captured.clone().expect("captured");
    let st = State::open(&w.state).unwrap();
    let git = Git::open(&w.repo).unwrap();
    let r = st.reopen(&git, snap["id"].as_str().unwrap()).unwrap();
    assert_eq!(r["state"], "ok");
    assert_eq!(r["status"], "reported");
}

#[test]
fn a_narrow_window_still_shows_the_queue() {
    let mut w = window_sized(egui::vec2(800.0, 700.0));
    w.h.run();
    assert!(w.has("Queue"));
    assert!(w.has("11 shown of 11"));
    assert!(w.has("Inspector"), "side tabs are collapsed, not gone");
}

#[test]
fn f5_says_where_head_is() {
    let mut w = window();
    w.key(Key::F5);
    assert!(w.h.state().model.status.starts_with("HEAD is now "));
}
