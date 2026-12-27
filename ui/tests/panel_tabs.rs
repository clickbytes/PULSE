//! The names of the tabs of the bottom panel stand whole in the whole window.
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::{theme, PulseApp};
use std::{path::Path, time::Duration};

mod menu_line;

type Window = Harness<'static, PulseApp>;

fn until(h: &mut Window, label: &str) {
    for _ in 0..800 {
        h.step();
        if h.query_all_by_label_contains(label).next().is_some() {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("\"{label}\" did not appear");
}

fn claim(width: f32, polish: bool) -> Window {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let map = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(map.as_file(), &mapping).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&examples.join("history.solution.json"), map.path());
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 900.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    until(&mut h, "Palette");
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    h.event(egui::Event::Text("C-017".into()));
    h.run();
    h.key_press(Key::Enter);
    until(&mut h, "Claim tab · C-017@2");
    if polish {
        menu_line::reveal(&mut h, "PL / EN");
        h.get_by_label("PL / EN").click();
        h.run();
    }
    h
}

const ENGLISH: [&str; 5] = [
    "NEEDS ATTENTION",
    "CHECKS",
    "DECISIONS",
    "TO DO",
    "AI AT WORK",
];
const POLISH: [&str; 5] = [
    "WYMAGA UWAGI",
    "SPRAWDZENIA",
    "DECYZJE",
    "DO ZROBIENIA",
    "PRACA AI",
];

#[test]
fn no_tab_of_the_bottom_panel_is_cut_at_1440_1200_or_780() {
    let readable = theme::Theme::from_json(include_str!("../themes/readable.json")).unwrap();
    for theme in [theme::Theme::default(), readable] {
        theme::set(theme);
        for (width, polish) in [1440.0, 1200.0, 780.0]
            .into_iter()
            .flat_map(|width| [(width, false), (width, true)])
        {
            let mut h = claim(width, polish);
            // The narrow window shows the panel only when asked for it.
            if width < 1000.0 {
                h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::M);
                h.run();
            }
            let names = if polish { POLISH } else { ENGLISH };
            let drawn: Vec<(String, bool)> = h
                .output()
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => {
                        Some((text.galley.text().to_owned(), text.galley.elided))
                    }
                    _ => None,
                })
                .collect();
            let whole = |name: &str| drawn.contains(&(name.to_owned(), false));
            for name in names {
                assert!(whole(name), "{width} {polish} {name}: {drawn:?}");
            }
            // One switch for a reader of the screen, wherever it stands.
            let switch = if polish { "Cały lab" } else { "Whole lab" };
            assert_eq!(h.query_all_by_label(switch).count(), 1, "{width} {polish}");
        }
    }
    theme::set(theme::Theme::default());
}
