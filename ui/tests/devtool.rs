//! The DevTool theme editor (debug builds): its commands in the command search, the editor window,
//! and a theme change reaching the next frame. One test per file keeps the global theme to this
//! process.
mod support;
use eframe::egui::{self, Key};
use pulse_ui::theme;
use support::window;

#[test]
fn devtool_commands_open_the_editor_and_a_theme_change_shows_live() {
    let mut w = window();
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text("devtool theme".to_string()));
    w.settle();
    assert!(w.has("Command devtool theme editor"));
    w.key(Key::ArrowDown);
    w.key(Key::Enter);
    w.settle();
    assert!(w.h.state().model.devtool.open);
    assert!(w.has("DevTool: Theme"));

    // Tokens are read at draw time: a new theme is what the next frame uses.
    let mut t = theme::current();
    t.colors.text = theme::Rgb::parse("#ffffff").unwrap();
    t.radius.pill = 9;
    theme::set(t);
    w.settle();
    assert_eq!(theme::TEXT(), egui::Color32::WHITE);
    assert_eq!(theme::radius::PILL(), 9);

    // Reset from the command search brings the built-in theme back.
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text("devtool reset".to_string()));
    w.settle();
    w.key(Key::ArrowDown);
    w.key(Key::Enter);
    w.settle();
    assert_eq!(theme::current(), theme::Theme::default());
}
