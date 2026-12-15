//! kittest's accessibility check ON for our own widgets. egui_dock 0.23 draws its splitters
//! without an accessible name and offers no way to set one (its `Style` has no label or id
//! option), so the dock windows in the other tests turn the check off; here the bars and the four
//! panels are drawn without the dock.
mod support;
use eframe::egui::Key;

#[test]
fn our_widgets_have_accessible_names() {
    let mut w = support::flat_window();
    w.select("C-0013");
    w.h.run();
    assert!(w.has("Rests on (4)"));
    // The harness panics in `run` when a widget lacks an accessible name.
    w.key(Key::Tab);
    w.ctrl(Key::R);
    w.h.run();
}
