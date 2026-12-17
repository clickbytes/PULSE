//! The DevTool's profiles and A/B compare against the live theme: a profile loads, B pins and
//! swaps, and the command search resets. One test per file keeps the global theme to this process.
mod support;
use eframe::egui::Key;
use pulse_ui::{devtool, theme};
use support::window;

#[test]
fn a_profile_loads_pins_swaps_and_resets_through_the_devtool() {
    let mut w = window();
    let dir = devtool::profiles_dir();
    let compact = devtool::load_profile(&dir, "compact").unwrap();

    w.h.state_mut()
        .model
        .devtool
        .use_profile(&dir, "compact")
        .unwrap();
    w.settle();
    assert_eq!(theme::current(), compact);
    assert_eq!(w.h.state().model.devtool.profile, "compact");
    assert!(!w.h.state().model.devtool.modified());

    // B is the compact theme; the live theme moves on, and a swap brings B back.
    w.h.state_mut().model.devtool.pin_b();
    theme::set(theme::Theme::default());
    w.settle();
    w.h.state_mut().model.devtool.swap_ab();
    w.settle();
    assert_eq!(theme::current(), compact);
    assert!(w.h.state().model.devtool.showing_b);
    w.h.state_mut().model.devtool.swap_ab();
    w.settle();
    assert_eq!(theme::current(), theme::Theme::default());
    assert!(!w.h.state().model.devtool.showing_b);

    // Reset from the command search brings the built-in theme back.
    w.ctrl(Key::K);
    w.h.event(eframe::egui::Event::Text("devtool reset".to_string()));
    w.settle();
    w.key(Key::ArrowDown);
    w.key(Key::Enter);
    w.settle();
    assert_eq!(theme::current(), theme::Theme::default());
}
