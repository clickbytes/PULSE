//! docs/UI-WALKTHROUGH.md run headless on the half-life-3 bundle. Every step 1-20 maps to a test
//! (the table is checked by `every_walkthrough_step_maps_to_a_test`):
//!
//! | step | test (file) |
//! |---|---|
//! | 1 to 8 | `steps_1_to_8_queue_and_filters` (walkthrough.rs) |
//! | 9 | `step_9_jump_to_a_record_outside_the_queue` (walkthrough.rs) |
//! | 10 to 12 | `steps_10_to_12_evidence_by_tab_focus` (walkthrough.rs) |
//! | 13 to 17 | `steps_13_to_17_revision_overlay_and_absent_state` (walkthrough.rs) |
//! | 18 | `step_18_reset_layout` (walkthrough.rs) |
//! | 19 | `step_19_the_queue_cannot_be_closed` (walkthrough.rs) |
//! | 20 | `a_moved_tab_is_restored_from_the_state_file` (persist.rs) |
mod support;
use eframe::egui::{self, Key};
use egui_kittest::kittest::Queryable;
use pulse::view::RevSpec;
use pulse_ui::Tab;
use support::window;

/// (first step, last step, test name, file)
const MAP: &[(u32, u32, &str, &str)] = &[
    (1, 8, "steps_1_to_8_queue_and_filters", "walkthrough.rs"),
    (
        9,
        9,
        "step_9_jump_to_a_record_outside_the_queue",
        "walkthrough.rs",
    ),
    (
        10,
        12,
        "steps_10_to_12_evidence_by_tab_focus",
        "walkthrough.rs",
    ),
    (
        13,
        17,
        "steps_13_to_17_revision_overlay_and_absent_state",
        "walkthrough.rs",
    ),
    (18, 18, "step_18_reset_layout", "walkthrough.rs"),
    (
        19,
        19,
        "step_19_the_queue_cannot_be_closed",
        "walkthrough.rs",
    ),
    (
        20,
        20,
        "a_moved_tab_is_restored_from_the_state_file",
        "persist.rs",
    ),
];

#[test]
fn every_walkthrough_step_maps_to_a_test() {
    let sources = [
        ("walkthrough.rs", include_str!("walkthrough.rs")),
        ("persist.rs", include_str!("persist.rs")),
    ];
    for step in 1..=20u32 {
        let hits: Vec<_> = MAP
            .iter()
            .filter(|(a, b, _, _)| (*a..=*b).contains(&step))
            .collect();
        assert_eq!(hits.len(), 1, "step {step} must map to exactly one test");
        let (_, _, name, file) = hits[0];
        let src = sources.iter().find(|(f, _)| f == file).unwrap().1;
        assert!(
            src.contains(&format!("fn {name}(")),
            "step {step}: no test {name} in {file}"
        );
    }
    // The walkthrough document has exactly 20 numbered steps.
    let doc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../docs/UI-WALKTHROUGH.md"
    ))
    .unwrap();
    for step in 1..=20 {
        assert!(doc.contains(&format!("\n{step}. ")), "doc step {step}");
    }
    assert!(!doc.contains("\n21. "));
}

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
    assert!(w.has("Needs author \u{b7} 2 (on)"));
    w.key(Key::A);
    assert!(w.has("11 shown of 11"));
    w.key(Key::E);
    assert!(w.has("Ready (on)"));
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
fn step_9_jump_to_a_record_outside_the_queue() {
    let mut w = window();
    w.select("C-0013");
    assert!(w.has("S08 Lost City methane: its carbon is radiocarbon-dead"));
    assert!(
        w.has("11 shown of 11"),
        "the filter text of the jump is cleared"
    );
    assert!(w.h.state().model.filter_text.is_empty());
}

#[test]
fn steps_10_to_12_evidence_by_tab_focus() {
    let mut w = window();
    w.select("C-0013");
    assert_eq!(w.h.state().model.focus, Tab::Queue);
    w.key(Key::Tab);
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.key(Key::Tab);
    assert_eq!(w.h.state().model.focus, Tab::Evidence);
    for s in ["S-0001", "S-0003", "S-0006", "S-0007"] {
        assert!(w.has(s), "support {s}");
    }
    w.key(Key::Home);
    assert_eq!(w.h.state().model.ev_cursor, Some(0));
    assert_eq!(w.h.state().model.support_ids()[0], "S-0001");
    assert!(w.has("also supports: C-0006, C-0014, C-0016"));
    w.key(Key::J);
    assert_eq!(w.h.state().model.ev_cursor, Some(1));
    w.key(Key::K);
    w.key(Key::K);
    assert_eq!(
        w.h.state().model.ev_cursor,
        Some(0),
        "stays at the first card"
    );
    w.key(Key::End);
    assert_eq!(w.h.state().model.ev_cursor, Some(3));
    assert!(w.has("Cited in prose (not reliance)"));
    assert!(w.has("I-0002"));
    // Enter opens the highlighted support in the Inspector.
    w.key(Key::Home);
    w.key(Key::Enter);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0001"));
    // Shift+Tab goes back.
    w.h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Tab);
    w.h.run();
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
}

#[test]
fn tab_belongs_to_a_text_field_while_it_has_focus() {
    let mut w = window();
    w.ctrl(Key::K);
    w.key(Key::Tab);
    assert_eq!(
        w.h.state().model.focus,
        Tab::Queue,
        "Tab was not taken from the field"
    );
}

#[test]
fn j_and_k_act_on_the_focused_panel_only() {
    let mut w = window();
    w.key(Key::J);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    w.key(Key::Tab);
    w.key(Key::J);
    assert_eq!(
        w.h.state().model.ui.selected.as_deref(),
        Some("Q-0001"),
        "Inspector ignores J"
    );
    w.key(Key::Tab);
    w.key(Key::Tab);
    w.key(Key::Tab);
    assert_eq!(w.h.state().model.focus, Tab::Queue, "four tabs wrap around");
    w.key(Key::End);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("T-0008"));
    w.key(Key::Home);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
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
    for _ in 0..4 {
        w.key(Key::Tab);
    }
    assert_eq!(w.h.state().model.focus, Tab::Queue);
    w.ctrl(Key::W);
    assert!(w.has("Error: The Queue cannot be closed"));
    assert!(w.has("Queue"));
    // Another panel can be closed, and focus returns to the Queue.
    w.key(Key::Tab);
    w.key(Key::Tab);
    w.ctrl(Key::W);
    assert!(w.h.state().dock.find_tab(&Tab::Evidence).is_none());
    assert_eq!(w.h.state().model.focus, Tab::Queue);
    // Reset layout brings it back.
    w.h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, Key::Num0);
    w.h.run();
    assert!(w.h.state().dock.find_tab(&Tab::Evidence).is_some());
}

#[test]
fn step_18_reset_layout() {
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
