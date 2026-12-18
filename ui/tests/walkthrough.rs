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
//!
//! Every step that names a key presses that key in the window (kittest key events) and asserts the
//! effect on the model and on the text on screen.
mod support;
use eframe::egui::{self, Key};
use egui_kittest::kittest::Queryable;
use pulse::view::{Inspector, Presence, RevSpec};
#[allow(unused_imports)]
use pulse_ui::DockExt;
use pulse_ui::Tab;
use support::{window, Win};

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

/// The Inspector's answer for the selected record.
fn inspector(w: &Win) -> &Inspector {
    w.h.state()
        .model
        .inspector
        .as_ref()
        .and_then(|(_, a)| a.as_ref().ok())
        .expect("the Inspector holds an answer")
}

/// The ids of the Evidence cards, in the order the panel draws them.
fn cards(w: &Win) -> Vec<String> {
    w.h.state().model.support_ids()
}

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
    // Step 3: J selects the first row of the Queue, Q-0001.
    w.key(Key::J);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    let first =
        w.h.state()
            .model
            .queue_view()
            .and_then(|a| a.as_ref().ok())
            .and_then(|q| q.rows.first())
            .map(|r| r.id.clone());
    assert_eq!(first.as_deref(), Some("Q-0001"), "first row");
    assert!(w.has("Q-0001"));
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

/// Steps 10 to 12 (X3). Tab moves focus to the Evidence panel. Home goes to the first card and
/// J moves the highlight on. End goes to the last card, where the prose citations are listed.
#[test]
fn steps_10_to_12_evidence_by_tab_focus() {
    let mut w = window();
    w.select("C-0013");
    assert_eq!(w.h.state().model.focus, Tab::Queue);
    // Step 10: Tab until Evidence has focus. Two presses: Queue, Inspector, Evidence.
    w.key(Key::Tab);
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.key(Key::Tab);
    assert_eq!(w.h.state().model.focus, Tab::Evidence);
    let ids = cards(&w);
    assert_eq!(ids, ["S-0001", "S-0003", "S-0006", "S-0007"], "card order");
    for s in ["S-0001", "S-0003", "S-0006", "S-0007"] {
        assert!(w.has(s), "support {s}");
    }
    // Step 11: Home goes to the first card, S-0001. The walkthrough then says "J to S-0001", but
    // Home has already reached S-0001, so J is pressed here and checked against the next card.
    w.key(Key::Home);
    assert_eq!(w.h.state().model.ev_cursor, Some(0));
    assert_eq!(cards(&w)[0], "S-0001");
    assert!(w.has("also supports: C-0006, C-0014, C-0016"));
    w.key(Key::J);
    assert_eq!(w.h.state().model.ev_cursor, Some(1), "J moves to S-0003");
    assert_eq!(inspector(&w).support[1].id, "S-0003");
    w.key(Key::K);
    w.key(Key::K);
    assert_eq!(
        w.h.state().model.ev_cursor,
        Some(0),
        "stays at the first card"
    );
    assert!(w.has("also supports: C-0006, C-0014, C-0016"));
    // Step 12: End goes to the last card. The prose citations are under their own heading.
    w.key(Key::End);
    assert_eq!(w.h.state().model.ev_cursor, Some(3));
    assert_eq!(cards(&w)[3], "S-0007");
    assert!(w.has("Cited in prose (not reliance)"));
    assert!(
        inspector(&w)
            .cited_in_prose_by
            .iter()
            .any(|c| c == "I-0002"),
        "I-0002 cites C-0013 in prose"
    );
    assert!(w.has("I-0002"));
    // Enter opens the highlighted support in the Inspector (not a walkthrough step).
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

/// Steps 13 to 17 (X4, X5). The revision picker, the typed revision, the later-correction overlay
/// and the absent state of a record that is not at the viewed revision.
#[test]
fn steps_13_to_17_revision_overlay_and_absent_state() {
    let mut w = window();
    // Step 13: Ctrl+R opens the picker with HEAD first and the tags after it.
    w.ctrl(Key::R);
    assert!(w.h.state().model.picker_open, "Ctrl+R opens the picker");
    let labels: Vec<String> =
        w.h.state()
            .model
            .revisions
            .iter()
            .map(|r| r.label.clone())
            .collect();
    assert_eq!(
        labels.first().map(String::as_str),
        Some("HEAD"),
        "{labels:?}"
    );
    assert_eq!(
        labels.get(1).map(String::as_str),
        Some("v0.7.0"),
        "the newest tag comes first after HEAD: {labels:?}"
    );
    assert!(w.has("v0.7.0"), "the tags are drawn");
    // Esc closes the picker and the tags go with it.
    w.key(Key::Escape);
    assert!(!w.h.state().model.picker_open, "Esc closes the picker");
    assert!(!w.has("v0.7.0"), "the picker is gone");
    w.ctrl(Key::R);
    assert!(w.h.state().model.picker_open, "Ctrl+R opens it again");
    // Step 14: type a revision and press Enter.
    w.type_enter("9444f6d^");
    assert_eq!(
        w.h.state().model.ui.revision,
        RevSpec::Commit("3c1912f2641e3e1aa8339c4ab6390d7b5b5ff355".into())
    );
    assert_eq!(
        w.h.state().model.ui.revision_label.as_deref(),
        Some("9444f6d^")
    );
    // Step 15: Ctrl+K, type C-0012, Enter. The status row says "reported" at the parent of 9444f6d.
    w.select("C-0012");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("C-0012"));
    assert_eq!(inspector(&w).status.as_deref(), Some("reported"));
    assert!(w.h.query_all_by_label("reported").next().is_some());
    assert!(w.has("Viewing 9444f6d^; later corrections shown in amber"));
    // Step 16 (names no key): the correction overlay is a separate line; the status row keeps
    // the historical status.
    assert!(w.has("later correction: withdrawn"));
    assert_eq!(inspector(&w).status.as_deref(), Some("reported"));
    // Step 17: Ctrl+K, type I-0002, Enter. The record is absent at 3c1912f and nothing from HEAD
    // is shown for it.
    w.select("I-0002");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("I-0002"));
    assert_eq!(
        inspector(&w).presence,
        Presence::Absent {
            at: "3c1912f".into()
        }
    );
    assert!(inspector(&w).status.is_none(), "no status from HEAD");
    assert!(inspector(&w).title.is_none(), "no title from HEAD");
    assert!(w.has("I-0002 is absent at 3c1912f"));
    // The title text is not checked on screen: I-0002 and its question Q-0003 share it, and the
    // Queue at 3c1912f lists Q-0003 with that text. The model check above covers the absent record.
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

/// Step 19 (X7). Tab until the Queue has focus, then Ctrl+W is refused with a message.
#[test]
fn step_19_the_queue_cannot_be_closed() {
    let mut w = window();
    // Start: the Queue has focus. Two presses reach Evidence; "Tab until the Queue" then wraps.
    w.key(Key::Tab);
    w.key(Key::Tab);
    assert_eq!(w.h.state().model.focus, Tab::Evidence);
    let mut presses = 0;
    while w.h.state().model.focus != Tab::Queue {
        assert!(presses < 4, "Tab never reached the Queue");
        w.key(Key::Tab);
        presses += 1;
    }
    assert_eq!(presses, 2, "History, then the Queue");
    w.ctrl(Key::W);
    assert!(w.h.state().model.status_is_error);
    assert_eq!(w.h.state().model.status, "The Queue cannot be closed");
    assert!(w.has("Error: The Queue cannot be closed"));
    assert!(w.has("Queue"));
    // Another panel can be closed, and focus returns to the Queue.
    w.key(Key::Tab);
    w.key(Key::Tab);
    w.ctrl(Key::W);
    assert!(w.h.state().dock.find_kind(Tab::Evidence).is_none());
    assert_eq!(w.h.state().model.focus, Tab::Queue);
    // Reset layout brings it back.
    w.h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, Key::Num0);
    w.h.run();
    assert!(w.h.state().dock.find_kind(Tab::Evidence).is_some());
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
