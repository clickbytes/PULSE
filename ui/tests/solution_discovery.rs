mod menu_line;
use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::solution::Mapping;
use pulse_ui::PulseApp;
use serde_json::Value;
use std::{fs, path::Path, time::Duration};

fn browser(width: f32, copies: usize) -> (tempfile::TempDir, Harness<'static, PulseApp>) {
    let temp = tempfile::tempdir().unwrap();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let fixture = repo.join("docs/examples/experiments");
    let mapped = temp.path().join("local.json");
    let manifest = temp.path().join("research.solution.json");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(fixture.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = repo.join(&entry.path);
    }
    let mut raw: Value =
        serde_json::from_slice(&fs::read(fixture.join("research.solution.json")).unwrap()).unwrap();
    let experiments = raw["experiments"].as_array_mut().unwrap();
    let original = experiments[0].clone();
    for index in 0..copies {
        let mut copy = original.clone();
        copy["id"] = Value::String(format!("fixture-{index:02}"));
        experiments.push(copy);
    }
    fs::write(&mapped, serde_json::to_vec(&mapping).unwrap()).unwrap();
    fs::write(&manifest, serde_json::to_vec(&raw).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&manifest, &mapped);
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 980.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..800 {
        h.step();
        if h.query_by_label("2 of 2 folders found").is_some() {
            h.run();
            return (temp, h);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("experiment fixture unavailable")
}

fn press(h: &mut Harness<'_, PulseApp>, label: &str) {
    menu_line::reveal(h, label);
    h.get_by_label(label).focus();
    h.run();
    assert!(h.get_by_label(label).is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
}

fn search(h: &mut Harness<'_, PulseApp>, query: &str) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label("Search research").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text(query.into()));
    h.run();
}

#[test]
fn keyboard_finds_distinct_claims_and_opens_exact_sample_in_each_study() {
    let (_temp, mut h) = browser(1500., 0);
    search(&mut h, "c-017");
    h.get_by_label("Experiment results · 3");
    h.get_by_label("seed-grid · coarse");
    h.get_by_label("seed-grid · fine");
    h.get_by_label("synapse-budget · all");
    search(&mut h, "S013");
    h.get_by_label("Experiment results · 2");
    assert!(h.query_by_label("seed-grid · coarse · S013").is_none());
    press(&mut h, "seed-grid · fine · S013");
    h.get_by_label("physics/seed/D-031@1#S013");
    h.get_by_label("Experiment results · 1");
    assert!(h.query_by_label("synapse-budget · all · S013").is_none());
    press(&mut h, "Whole solution");
    press(&mut h, "synapse-budget · all · S013");
    h.get_by_label("systems/synapse/D-031@1#S013");
    press(&mut h, "Back");
    h.get_by_label("physics/seed/D-031@1#S013");
    assert_eq!(
        h.get_by_label("Search research").value().as_deref(),
        Some("S013")
    );
}

#[test]
fn narrow_browser_pages_experiment_views_and_opens_the_second_page() {
    let (_temp, mut h) = browser(660., 22);
    press(&mut h, "Browse");
    search(&mut h, "fine");
    h.get_by_label("Experiment results · 23");
    h.get_by_label("fixture-21 · fine");
    search(&mut h, "fixture-");
    h.get_by_label("Experiment results · 44");
    h.get_by_label("fixture-19 · fine");
    assert!(h.query_by_label("fixture-20 · fine").is_none());
    press(&mut h, "Next experiments");
    assert!(h.query_by_label("fixture-19 · fine").is_none());
    press(&mut h, "fixture-21 · fine");
    h.get_by_label("Grid coverage · 17 / 17");
    assert!(h.query_by_label("Next experiments").is_none());
    press(&mut h, "PL / EN");
    press(&mut h, "Przeglądaj");
    h.get_by_label("Wyniki eksperymentów · 44");
    h.get_by_label("Następne eksperymenty");
}
