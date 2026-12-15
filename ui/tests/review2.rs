//! R2 fixes: glyphs never panic, the scroll flag clears, errors are words, chips say on/off.
mod support;
use eframe::egui::Key;
use egui_kittest::kittest::Queryable;
use pulse::view::RevSpec;
use support::{scratch_repo, window, window_at};

const ODD: &str = "\u{1F9EA} \u{4E2D}\u{6587} \u{0639}\u{0631}\u{0628}\u{064A} \u{2713} \u{2192} x\u{207B}\u{00B9} 20\u{2103}";

#[test]
fn a_title_with_emoji_cjk_arabic_and_symbols_does_not_panic() {
    let rec = format!(
        "---\nid: Q-0001\nkind: question\nstatus: open\ntitle: \"{ODD}\"\nneeds: [author]\n---\n\n## Statement\n\n{ODD}\n"
    );
    let (tmp, repo) = scratch_repo(&[("IDS.txt", "Q-0001\n"), ("questions/Q-0001.md", &rec)]);
    let state = tmp.path().join("state.json");
    let mut w = window_at(tmp, repo, state, eframe::egui::vec2(1280.0, 800.0));
    w.key(Key::J);
    w.h.run();
    assert!(w.has(ODD), "title shown (queue row and Inspector)");
}

#[test]
fn the_scroll_flag_clears_after_the_frame_that_scrolled() {
    let mut w = window();
    w.key(Key::J);
    w.h.run();
    assert!(!w.h.state().model.scroll_to_selected.get());
    // Stays clear on later frames, so the list does not snap back.
    for _ in 0..5 {
        w.h.step();
    }
    assert!(!w.h.state().model.scroll_to_selected.get());
}

#[test]
fn chips_say_on_or_off_in_words() {
    let mut w = window();
    assert!(w.has("Needs author \u{b7} 2 (off)"));
    assert!(w.has("Ready (off)"));
    w.key(Key::A);
    assert!(w.has("Needs author \u{b7} 2 (on)"));
}

#[test]
fn a_failed_count_is_an_error_not_zero() {
    let mut w = window();
    w.h.state_mut().model.base = Some((RevSpec::Head, Err("boom".into())));
    w.h.run();
    assert!(w.has("Error: count unavailable"));
    assert!(w.has("Needs author \u{b7} ? (off)"));
    assert!(!w.has("Needs author \u{b7} 0 (off)"));
}

#[test]
fn a_failed_retro_is_shown_in_the_inspector() {
    let mut w = window();
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.select("C-0012");
    let key = w.h.state().model.retro.as_ref().unwrap().0.clone();
    w.h.state_mut().model.retro = Some((key, Err("not an ancestor".into())));
    w.h.run();
    assert!(w.has("Error: cannot show later corrections: not an ancestor"));
}

#[test]
fn a_refusal_on_the_status_bar_starts_with_error() {
    let mut w = window();
    w.ctrl(Key::R);
    w.type_enter("no-such-rev");
    assert!(w.h.query_all_by_label_contains("Error: ").next().is_some());
}
