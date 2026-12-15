//! docs/UI-WALKTHROUGH.md steps 1-17 and 19, run headless on the half-life-3 bundle.
mod support;
use eframe::egui::Key;
use egui_kittest::kittest::Queryable;
use pulse::view::RevSpec;
use support::window;

#[test]
fn steps_1_to_8_queue_and_filters() {
    let mut w = window();
    for t in ["Queue", "Inspector", "Evidence", "History"] {
        assert!(w.has(t), "tab {t}");
    }
    assert!(w.has("11 shown of 11"));
    assert!(w.has("Needs you (2)"));
    assert!(w.has("Waiting (9)"));
    w.key(Key::J);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    w.key(Key::A);
    assert!(w.has("2 shown of 11"), "needs author");
    assert!(w.has("Needs author \u{b7} 2"));
    w.key(Key::A);
    assert!(w.has("11 shown of 11"));
    w.key(Key::E);
    assert!(w.has("Ready"));
    assert!(w.has("11 shown of 11"), "all eleven are ready");
    w.key(Key::E);
    w.ctrl(Key::K);
    w.type_enter("Q-0002");
    assert!(w.has("1 shown of 11"));
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0002"));
    w.ctrl(Key::K);
    for _ in 0..6 {
        w.key(Key::Backspace);
    }
    w.key(Key::Enter);
    assert!(w.has("11 shown of 11"));
}

#[test]
fn steps_9_to_12_inspector_and_evidence_of_c0013() {
    let mut w = window();
    w.select("C-0013");
    assert!(w.has("S08 Lost City methane: its carbon is radiocarbon-dead"));
    for s in ["S-0001", "S-0003", "S-0006", "S-0007"] {
        assert!(w.has(s), "support {s}");
    }
    assert!(w.has("Rests on (4)"));
    assert!(w.has("also supports: C-0006, C-0014, C-0016"));
    assert!(w.has("Cited in prose (not reliance)"));
    assert!(w.has("I-0002"));
    assert!(w.has("none"), "empty sections say none");
}

#[test]
fn steps_13_to_17_revision_overlay_and_absent_state() {
    let mut w = window();
    w.ctrl(Key::R);
    assert!(w.has("HEAD"));
    w.key(Key::Escape);
    assert!(!w.h.state().model.picker_open, "Esc closes the picker");
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    assert_eq!(
        w.h.state().model.ui.revision,
        RevSpec::Commit("3c1912f2641e3e1aa8339c4ab6390d7b5b5ff355".into())
    );
    assert_eq!(
        w.h.state().model.ui.revision_label.as_deref(),
        Some("9444f6d^")
    );
    w.select("C-0012");
    assert!(w.has("Viewing 9444f6d^; later corrections shown in amber"));
    assert!(w.h.query_all_by_label("reported").next().is_some());
    assert!(w.has("later correction: withdrawn"));
    w.select("I-0002");
    assert!(w.has("I-0002 is absent at 3c1912f"));
    assert!(w.h.query_by_label("S-0001").is_none(), "nothing from HEAD");
}

#[test]
fn a_bad_revision_goes_to_the_status_bar_and_changes_nothing() {
    let mut w = window();
    w.ctrl(Key::R);
    w.type_enter("no-such-rev");
    let m = &w.h.state().model;
    assert!(m.status_is_error, "{}", m.status);
    assert_eq!(m.ui.revision, RevSpec::Head);
}

#[test]
fn step_19_the_queue_cannot_be_closed() {
    let mut w = window();
    w.h.get_by_label("Queue").click();
    w.h.run();
    w.ctrl(Key::W);
    assert!(w.has("The Queue cannot be closed"));
    assert!(w.has("Queue"));
}

#[test]
fn reset_layout_command_reports_in_the_status_bar() {
    let mut w = window();
    w.h.key_press_modifiers(
        eframe::egui::Modifiers::COMMAND | eframe::egui::Modifiers::SHIFT,
        Key::Num0,
    );
    w.h.run();
    assert!(w.has("layout reset"));
}

#[test]
fn idle_frames_do_not_touch_git() {
    let mut w = window();
    w.select("C-0013");
    let n = w.h.state().model.recomputations;
    for _ in 0..30 {
        w.h.step();
    }
    assert_eq!(w.h.state().model.recomputations, n);
    let t = std::time::Instant::now();
    for _ in 0..100 {
        w.h.step();
    }
    println!(
        "frame time: {:?} per frame (debug build)",
        t.elapsed() / 100
    );
}
