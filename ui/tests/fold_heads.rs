//! The heads of the parts of Details are read whole in Polish at the usual width of the window.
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

fn claim_in_polish() -> Window {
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
        .with_size(egui::vec2(1440.0, 900.0))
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
    menu_line::reveal(&mut h, "PL / EN");
    h.get_by_label("PL / EN").click();
    h.run();
    h
}

#[test]
fn the_fold_heads_of_details_are_whole_in_polish() {
    for theme in [theme::Theme::default(), readable()] {
        theme::set(theme);
        let h = claim_in_polish();
        // The words in the column of Details, on the right of the window.
        let words: Vec<_> = h
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.pos.x > 1440.0 - 330.0 => Some(&text.galley),
                _ => None,
            })
            .collect();
        let question = "CZY MOŻNA NA TYM POLEGAĆ?";
        let said: Vec<&str> = words.iter().map(|galley| galley.text()).collect();
        assert!(said.contains(&question), "{said:?}");
        for galley in words {
            let text = galley.text();
            // The heads are the words written in capitals.
            if text.chars().any(char::is_alphabetic) && text == text.to_uppercase() {
                assert!(!galley.elided, "{text}");
            }
        }
    }
    theme::set(theme::Theme::default());
}

fn readable() -> theme::Theme {
    theme::Theme::from_json(include_str!("../themes/readable.json")).unwrap()
}
