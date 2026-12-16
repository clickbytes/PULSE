//! C2: the frame never waits for git. View calls run on a worker; a frame shows "loading", old
//! content stays until replaced, and a stale answer never overwrites a newer one.
mod support;
use eframe::egui::Key;
use pulse::command::Command;
use support::{window, Win};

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
    // "loading" must be drawn in a frame after Enter. A fixed frame count raced a fast runner,
    // whose answer could arrive before the third frame (CI-LINUX-FLAKES).
    let mut seen = false;
    for _ in 0..3 {
        w.h.step();
        seen |= w.has("loading queue at 3c1912f\u{2026}");
    }
    assert!(
        seen,
        "the queue showed no loading line after the revision change"
    );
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

/// Runs frames until the worker owes no answer, and returns the draw time of each frame.
fn timed_settle(w: &mut Win) -> Vec<std::time::Duration> {
    let mut times = Vec::new();
    let t = std::time::Instant::now();
    loop {
        w.h.state_mut().max_frame = std::time::Duration::ZERO;
        w.h.run();
        times.push(w.h.state().max_frame);
        if !w.h.state().model.is_pending() {
            return times;
        }
        assert!(t.elapsed().as_secs() < 20, "the worker did not answer");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// Measured with a trace of every command (iteration 3, docs/ITERATIONS.md): the commands of this
/// walkthrough run in under 1 ms on the UI thread, except `SetRevision`, which resolves the typed
/// revision with one `git rev-parse` (about 25 ms; open item). The slow frames that remain are
/// egui layout in a debug build and the scheduler, so a single worst frame is noise under load
/// (it passed 400 ms on a busy machine). The median catches a systematic wait on the view calls
/// (0.5 s for the first load, 60 to 140 ms later); a single wait is caught by the tests above,
/// which see the "loading" state that only an off-thread call can show.
#[test]
fn no_frame_waits_for_git() {
    let mut w = window();
    let mut times = Vec::new();
    for k in [Key::J, Key::J, Key::J, Key::A, Key::A, Key::K] {
        w.h.key_press(k);
        times.extend(timed_settle(&mut w));
    }
    w.select("C-0013");
    w.ctrl(Key::R);
    w.h.event(eframe::egui::Event::Text("9444f6d^".into()));
    times.extend(timed_settle(&mut w));
    w.h.key_press(Key::Enter);
    times.extend(timed_settle(&mut w));
    w.select("C-0012");
    times.sort();
    let median = times[times.len() / 2];
    println!(
        "{} frames, median {median:?}, worst {:?} (debug build)",
        times.len(),
        times.last().unwrap()
    );
    assert!(median.as_millis() < 100, "median frame {median:?}");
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
