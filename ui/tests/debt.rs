//! Window tests must not leave their temporary folders behind. On Windows a folder with a running
//! `git cat-file --batch` child cannot be removed, and `tempfile` ignores the failed removal, so a
//! worker thread that outlives its window leaks the whole clone (7 GB over a full test run).
mod support;
use egui_kittest::kittest::{NodeT, Queryable};
use pulse::view::RevSpec;
use pulse_ui::{DockExt, Tab};
use support::*;

#[test]
fn dropping_a_window_removes_its_temp_folder() {
    let mut w = window();
    // Reading a record starts the `git cat-file --batch` reader that keeps the folder in use.
    w.select("C-0013");
    let root = w.repo.parent().unwrap().to_path_buf();
    assert!(root.exists());
    // A request still being worked on when the window goes: the worker thread is the last one to
    // let go of the repository.
    w.h.state_mut().model.inject_worker_sleep(700);
    drop(w);
    assert!(
        !root.exists(),
        "the folder {} is still there after the window was dropped",
        root.display()
    );
}

#[test]
fn a_repository_the_window_left_is_released_too() {
    let mut w = window();
    w.select("C-0013");
    let first = w.repo.parent().unwrap().to_path_buf();
    let (other_tmp, other) = clone_bundle("half-life-3");
    // The first window's worker is busy when the window moves to the second clone: the UI thread
    // must not wait for it.
    w.h.state_mut().model.inject_worker_sleep(700);
    let t = std::time::Instant::now();
    w.h.state_mut()
        .model
        .open_repo(&other.display().to_string());
    assert!(
        t.elapsed() < std::time::Duration::from_millis(400),
        "switching repositories waited for the old worker: {:?}",
        t.elapsed()
    );
    w.settle();
    // The window now reads the second clone; the first is only closed in the background.
    assert_eq!(w.h.state().model.repo.as_deref(), Some(other.as_path()));
    let other_root = other_tmp.path().to_path_buf();
    drop(w);
    assert!(!first.exists(), "the first clone is still there");
    drop(other_tmp);
    assert!(!other_root.exists(), "the second clone is still there");
}

/// REVIEW-SHELL3 SH3-4: in a narrow window, a long folder name must not push the buttons on the
/// right of the header out of the window.
#[test]
fn a_long_folder_name_leaves_the_header_buttons_in_a_narrow_window() {
    let long = "a-repository-folder-with-a-very-long-name-that-keeps-going-and-going-and-going";
    let (tmp, repo) = clone_bundle_as("half-life-3", long);
    let state = tmp.path().join("state.json");
    let size = eframe::egui::vec2(800.0, 600.0);
    let mut w = window_at(tmp, repo, state, size);
    w.select("C-0013");
    let window = eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, size);
    for label in ["Ready (off)", "Open\u{2026}"] {
        let node = w.h.get_by_label_contains(label.trim_end_matches(" (off)"));
        let r = node.rect();
        assert!(
            window.contains_rect(r) && r.width() > 8.0,
            "{label} is at {r:?}, outside the {window:?} window"
        );
    }
    let author = w.h.get_by_label_contains("Needs author");
    let (a, ready) = (author.rect(), w.h.get_by_label_contains("Ready").rect());
    assert!(window.contains_rect(a) && window.contains_rect(ready));
    assert!(!a.intersects(ready), "the chips overlap: {a:?} {ready:?}");
    // The left-hand buttons and the chips do not run into each other.
    let open = w.h.get_by_label_contains("Open").rect();
    assert!(open.right() <= a.left(), "Open {open:?} runs into {a:?}");
}

/// REVIEW-SHELL3 SH3-6: a control client waits for `settled`; with the Relations tab in a dock the
/// graph answer is part of what it waits for.
#[test]
fn the_window_is_not_settled_while_the_graph_answer_is_missing_or_stale() {
    let mut w = window();
    w.select("C-0013");
    assert!(
        w.h.state().model.want_graph,
        "Relations is in the default dock"
    );
    assert!(w.h.state().model.graph.is_some(), "the graph was asked for");
    assert!(w.h.state().model.is_settled());
    // Missing.
    let answer = w.h.state_mut().model.graph.take();
    assert!(!w.h.state().model.is_settled(), "no graph answer");
    // Stale: the answer is for another revision.
    let mut stale = answer.clone().unwrap();
    stale.0 .0 = RevSpec::Commit("0000000".into());
    w.h.state_mut().model.graph = Some(stale);
    assert!(
        !w.h.state().model.is_settled(),
        "a graph of another revision"
    );
    // The real one comes back after a frame.
    w.h.state_mut().model.graph = None;
    w.settle();
    assert!(w.h.state().model.is_settled());
    assert!(w.h.state().model.graph.is_some());
}

#[test]
fn only_the_narrow_dock_holding_relations_also_holds_settled_back() {
    let mut w = window();
    w.select("C-0013");
    // Relations leaves the wide dock; the narrow one (drawn below 900 px) still has it.
    let p = w.h.state().dock.find_kind(Tab::Relations).unwrap();
    w.h.state_mut().dock.remove_tab(p);
    w.h.run();
    assert!(w.h.state().model.want_graph, "the narrow dock has the tab");
    w.h.state_mut().model.graph = None;
    assert!(!w.h.state().model.is_settled());
    // Neither dock has it: nothing asks for the graph, so nothing waits for it.
    let n = w.h.state().dock_narrow.find_kind(Tab::Relations).unwrap();
    w.h.state_mut().dock_narrow.remove_tab(n);
    w.h.run();
    assert!(!w.h.state().model.want_graph);
    w.h.state_mut().model.graph = None;
    assert!(w.h.state().model.is_settled());
}

/// REVIEW-SHELL3 SH3-8: "Research (this view)" is the selected rail item, not a button.
#[test]
fn the_current_view_in_the_rail_is_not_a_button_and_a_click_changes_nothing() {
    let mut w = window();
    let node = w.h.get_by_label("Research (this view)");
    let role = format!("{:?}", node.accesskit_node().role());
    assert_ne!(role, "Button", "it is drawn as a button");
    let at = node.rect().center();
    let before = (
        w.h.state().model.open_dialog,
        w.h.state().model.help_open,
        w.h.state().model.focus,
        w.h.state().model.status.clone(),
        w.h.state().model.ui.clone(),
        w.h.state().model.queued_requests(),
    );
    w.h.event(eframe::egui::Event::PointerMoved(at));
    w.h.run();
    for pressed in [true, false] {
        w.h.event(eframe::egui::Event::PointerButton {
            pos: at,
            button: eframe::egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        w.h.run();
    }
    w.settle();
    let m = &w.h.state().model;
    let after = (
        m.open_dialog,
        m.help_open,
        m.focus,
        m.status.clone(),
        m.ui.clone(),
        m.queued_requests(),
    );
    assert_eq!(before, after, "a click changed the window");
    assert!(w.has("Research (this view)"), "its accessible name stays");
}
