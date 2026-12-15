//! C2: the frame never waits for git. View calls run on a worker; a frame shows "loading", old
//! content stays until replaced, and a stale answer never overwrites a newer one.
mod support;
use eframe::egui::Key;
use pulse::command::Command;
use support::window;

const C13_TITLE: &str = "S08 Lost City methane: its carbon is radiocarbon-dead";

#[test]
fn the_first_frame_after_a_command_shows_loading_then_the_answer_appears() {
    let mut w = window();
    w.h.state_mut().model.run(Command::Select("C-0013".into()));
    w.h.step();
    assert!(w.has("loading C-0013 at dfb5cec\u{2026}"), "first frame");
    assert!(!w.has(C13_TITLE), "nothing to show yet");
    w.settle();
    assert!(w.has(C13_TITLE), "answer after waiting");
    assert!(!w.has("loading C-0013 at dfb5cec\u{2026}"));
}

#[test]
fn old_content_stays_until_the_new_answer_replaces_it() {
    let mut w = window();
    w.select("C-0013");
    w.h.state_mut().model.run(Command::Select("C-0012".into()));
    w.h.step();
    assert!(w.has("loading C-0012 at dfb5cec\u{2026}"));
    assert!(
        w.has(C13_TITLE),
        "the old record stays, greyed, while loading"
    );
    w.settle();
    assert!(!w.has(C13_TITLE));
    assert!(w.has("S04 Bright structure in rewetted soil crust: the crust's organic carbon is measured, the structure is not"));
}

#[test]
fn two_quick_selects_end_on_the_second_id() {
    let mut w = window();
    w.h.state_mut().model.run(Command::Select("C-0012".into()));
    w.h.step();
    w.h.state_mut().model.run(Command::Select("C-0013".into()));
    w.settle();
    let m = &w.h.state().model;
    assert_eq!(m.inspector.as_ref().unwrap().0 .1, "C-0013");
    assert!(w.has(C13_TITLE));
    // Many in a row, answers arriving in any order.
    for id in ["C-0012", "C-0013", "C-0012", "C-0013", "C-0012"] {
        w.h.state_mut().model.run(Command::Select(id.into()));
        w.h.step();
    }
    w.settle();
    assert_eq!(w.h.state().model.inspector.as_ref().unwrap().0 .1, "C-0012");
}

#[test]
fn a_revision_change_shows_loading_for_the_queue_and_the_row_keys_wait() {
    let mut w = window();
    w.ctrl(Key::R);
    w.h.event(eframe::egui::Event::Text("9444f6d^".into()));
    w.h.run();
    w.h.key_press(Key::Enter);
    w.h.step();
    w.h.step();
    w.h.step();
    assert!(w.has("loading queue at 3c1912f\u{2026}"));
    // J while the queue loads is ignored instead of making the UI thread load a commit.
    let before = w.h.state().model.ui.selected.clone();
    w.h.key_press(Key::J);
    w.h.step();
    w.h.step();
    if w.h.state().model.pending_queue.is_some() {
        assert_eq!(w.h.state().model.ui.selected, before);
    }
    w.settle();
    use egui_kittest::kittest::Queryable;
    assert!(w.h.query_all_by_label_contains("shown of").next().is_some());
}

#[test]
fn no_frame_waits_for_git() {
    let mut w = window();
    for k in [Key::J, Key::J, Key::J, Key::A, Key::A, Key::K] {
        w.key(k);
    }
    w.select("C-0013");
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.select("C-0012");
    let worst = w.h.state().max_frame;
    println!("worst draw time over the walkthrough (debug build): {worst:?}");
    assert!(worst.as_millis() < 400, "{worst:?}");
}

#[test]
fn a_panic_in_a_view_call_becomes_an_error_answer() {
    let mut w = window();
    w.h.state_mut().model.ui.selected = Some("C-0012".into());
    w.h.state_mut().model.inject_worker_panic();
    w.settle();
    let m = &w.h.state().model;
    let (_, ans) = m.inspector.as_ref().expect("an answer arrived");
    let e = ans.as_ref().unwrap_err();
    assert!(e.contains("internal error in Inspect"), "{e}");
    assert!(!m.is_pending(), "no loading forever");
    // The worker thread lives on: a normal request still works.
    w.select("C-0013");
    assert!(w.has(C13_TITLE));
}

#[test]
fn a_dead_worker_is_reported_once_and_loading_stops() {
    let mut w = window();
    w.h.state_mut().model.kill_worker();
    std::thread::sleep(std::time::Duration::from_millis(100));
    w.h.state_mut().model.run(Command::Select("C-0013".into()));
    w.settle();
    let m = &w.h.state().model;
    assert!(!m.is_pending());
    assert!(m.status_is_error);
    assert!(m.status.contains("the view worker stopped"), "{}", m.status);
    assert!(w.has("Error: the view worker stopped; restart the window"));
}
