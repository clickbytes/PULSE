//! The choice of the theme, in the whole window. A process of its own, because the current theme
//! is one for the whole process; the tests here take turns.
use eframe::egui::{self, Color32, Key};
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::theme::{self, Rgb, Theme};
use pulse_ui::{devtool, themes, PulseApp};
use std::{path::Path, sync::Mutex};

type Window = Harness<'static, PulseApp>;

static TURN: Mutex<()> = Mutex::new(());

/// The settings page: a solution that cannot be read leaves the window there.
fn settings(state: &Path) -> Window {
    let mut app = PulseApp::with_state(None, Some(state.to_owned()));
    app.autosave = false;
    let missing = state.with_file_name("missing.solution.json");
    app.open_solution(&missing, &state.with_file_name("missing.map.json"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100., 900.))
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    for _ in 0..400 {
        h.step();
        if h.query_by_label("Violet").is_some() {
            h.run();
            h.get_by_label("Violet").scroll_to_me();
            h.run();
            return h;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("no settings page");
}

/// Whether the last frame fills a rectangle with `color`.
fn draws(h: &Window, color: Color32) -> bool {
    fn fills(shape: &egui::Shape, color: Color32) -> bool {
        match shape {
            egui::Shape::Rect(rect) => rect.fill == color,
            egui::Shape::Vec(shapes) => shapes.iter().any(|shape| fills(shape, color)),
            _ => false,
        }
    }
    let shapes = &h.output().shapes;
    shapes.iter().any(|clipped| fills(&clipped.shape, color))
}

/// A theme of this test whose panels no built-in theme has.
fn odd() -> (Theme, Color32) {
    let color = Color32::from_rgb(250, 0, 250);
    let mut theme = Theme::default();
    theme.colors.panel = Rgb(color);
    (theme, color)
}

#[test]
fn a_choice_restyles_the_window_at_once_and_survives_a_restart() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = tempfile::tempdir().unwrap();
    let state = temp.path().join("state.json");
    let (profile, color) = odd();
    theme::set(profile);
    let mut h = settings(&state);
    assert_eq!(h.state().chosen_theme(), "readable");
    assert!(draws(&h, color));

    h.get_by_label("Violet").click();
    h.run();
    assert_eq!(h.state().chosen_theme(), "violet");
    assert_eq!(theme::current(), themes::find("violet").theme());
    assert!(!draws(&h, color));
    assert!(draws(&h, theme::current().colors.panel.0));
    h.state_mut().save_now();
    drop(h);

    let mut again = PulseApp::with_state(None, Some(state));
    assert_eq!(again.chosen_theme(), "violet");
    theme::set(odd().0);
    again.start_theme().unwrap();
    // A developer's ui/theme.json wins over the choice.
    let expected = match devtool::theme_path().is_file() {
        true => devtool::read_theme_file().unwrap().unwrap(),
        false => themes::find("violet").theme(),
    };
    assert_eq!(theme::current(), expected);
    theme::set(Theme::default());
}

#[test]
fn a_state_file_without_the_setting_or_with_an_unknown_one_loads_as_readable() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = tempfile::tempdir().unwrap();
    let state = temp.path().join("state.json");
    let mut app = PulseApp::with_state(None, Some(state.clone()));
    app.save_now();
    drop(app);
    let written = std::fs::read_to_string(&state).unwrap();
    assert!(written.contains("\"theme\""), "{written}");
    for given in [None, Some("neon")] {
        let mut file: serde_json::Value = serde_json::from_str(&written).unwrap();
        let prefs = file["ui"]["layout"]["solutions"].as_object_mut().unwrap();
        match given {
            None => prefs.remove("theme"),
            Some(id) => prefs.insert("theme".into(), id.into()),
        };
        std::fs::write(&state, file.to_string()).unwrap();
        let app = PulseApp::with_state(None, Some(state.clone()));
        assert_eq!(app.chosen_theme(), "readable", "{given:?}");
        assert!(!app.model.status_is_error, "{}", app.model.status);
    }
}

#[test]
fn the_keyboard_reaches_the_choice_and_takes_it() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = tempfile::tempdir().unwrap();
    theme::set(Theme::default());
    let mut h = settings(&temp.path().join("state.json"));
    // Readable stands before Violet, so the way back is Shift+Tab.
    for (label, id, key, back) in [
        ("Violet", "violet", Key::Space, false),
        ("Readable", "readable", Key::Enter, true),
    ] {
        let mut reached = false;
        for _ in 0..200 {
            if back {
                h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Tab);
            } else {
                h.key_press(Key::Tab);
            }
            h.run();
            if h.get_by_label(label).is_focused() {
                reached = true;
                break;
            }
        }
        assert!(reached, "Tab does not reach {label}");
        h.key_press(key);
        h.run();
        assert_eq!(h.state().chosen_theme(), id);
    }
    theme::set(Theme::default());
}
