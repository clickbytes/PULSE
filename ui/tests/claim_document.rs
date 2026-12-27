//! Pictures of the claim page as a document, in both themes and in Polish, for a person to look at.
//! The theme is set for the whole process, so they have their own:
//! `PULSE_PICTURES=<folder> cargo test -p pulse-ui --features snapshots --test claim_document`.
//! Without the folder nothing is drawn.
#![cfg(feature = "snapshots")]

mod menu_line;
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::{theme, PulseApp};
use std::{path::Path, time::Duration};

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

fn claim(width: f32, height: f32, polish: bool) -> Window {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/examples/experiments");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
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
        .with_size(egui::vec2(width, height))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .wgpu()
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

#[test]
fn pictures_of_the_claim_document() {
    let Ok(folder) = std::env::var("PULSE_PICTURES") else {
        return;
    };
    let readable = include_str!("../themes/readable.json");
    let readable = theme::Theme::from_json(readable).unwrap();
    let themes = [
        ("default", theme::Theme::default()),
        ("readable", readable.clone()),
    ];
    let save = |h: &mut Window, name: String| {
        h.render()
            .unwrap()
            .save(format!("{folder}/{name}.png"))
            .unwrap();
    };
    for (name, theme) in themes {
        theme::set(theme);
        for (width, height) in [(1440.0, 900.0), (1920.0, 1020.0)] {
            let mut h = claim(width, height, false);
            save(&mut h, format!("claim-{name}-{width}x{height}"));
            // The same page further down, to the end.
            for part in 1..=4 {
                h.event(egui::Event::PointerMoved(egui::pos2(
                    width / 2.0,
                    height / 2.0,
                )));
                h.event(egui::Event::MouseWheel {
                    source: egui::MouseWheelSource::Wheel,
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -(height - 300.0)),
                    modifiers: Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                });
                h.run_steps(30);
                save(&mut h, format!("claim-{name}-{width}x{height}-{part}"));
            }
        }
    }
    theme::set(readable);
    let mut h = claim(1440.0, 900.0, true);
    save(&mut h, "claim-readable-polish-1440x900".into());
}
