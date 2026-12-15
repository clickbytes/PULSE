//! Iteration 3 regressions found while closing review findings.
mod support;
use eframe::egui;
use support::*;

/// U12 first trimmed the filter text inside the command. The window writes that text back into
/// its filter box after each command, so a space typed between two words vanished and
/// "dead carbon" could not be typed. The text is now stored as typed and trimmed only when the
/// queue filters.
#[test]
fn a_space_typed_in_the_filter_box_stays() {
    let mut w = window();
    w.ctrl(egui::Key::K);
    for piece in ["dead", " ", "c"] {
        w.h.event(egui::Event::Text(piece.to_string()));
        w.settle();
    }
    assert_eq!(w.h.state().model.filter_text, "dead c");
    assert_eq!(w.h.state().model.ui.filter.text, "dead c");
}
