use eframe::egui;
use egui_kittest::kittest::NodeT;
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use std::{fs, path::Path, time::Duration};

fn workspace(width: f32, copies: usize) -> (tempfile::TempDir, Harness<'static, PulseApp>) {
    let temp = tempfile::tempdir().unwrap();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let fixture = repo.join("docs/examples/experiments");
    let mapped = temp.path().join("local.json");
    let manifest = temp.path().join("research.solution.json");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&fs::read(fixture.join("local.json")).unwrap()).unwrap();
    for path in mapping.values_mut() {
        path.path = repo.join(&path.path);
    }
    fs::write(&mapped, serde_json::to_vec(&mapping).unwrap()).unwrap();
    let mut raw: serde_json::Value =
        serde_json::from_slice(&fs::read(fixture.join("research.solution.json")).unwrap()).unwrap();
    let experiments = raw["experiments"].as_array_mut().unwrap();
    let seed = experiments[0].clone();
    for index in 0..copies {
        let mut copy = seed.clone();
        copy["id"] = format!("fixture-{index:02}").into();
        experiments.push(copy);
    }
    fs::write(&manifest, serde_json::to_vec(&raw).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&manifest, &mapped);
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 950.))
        .with_accessibility_check(true)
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

fn press(h: &mut Harness<'_, PulseApp>, caption: &str) {
    h.get_by_label(caption).focus();
    h.run();
    assert!(h.get_by_label(caption).is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
}

#[test]
fn narrow_study_back_returns_to_the_browser_row_and_forward_to_content() {
    let (_temp, mut h) = workspace(650., 0);
    press(&mut h, "Browse");
    h.query_all_by_label("SEED")
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .expect("project in the tree")
        .focus();
    h.run();
    assert!(h.query_all_by_label("SEED").any(|node| node.is_focused()));
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_by_role(egui::accesskit::Role::TextInput).is_none());
    press(&mut h, "Back");
    // The drawer is back on the Lab panel; search lives in Find.
    assert!(h.query_by_label("By topic").is_some());
    assert!(h.query_all_by_label("SEED").any(|node| node.is_focused()));
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowRight);
    h.run();
    assert!(h.query_by_role(egui::accesskit::Role::TextInput).is_none());
    assert!(h.get_by_label("Browse").is_focused());
}

#[test]
fn keyboard_search_keeps_query_and_reopens_exact_experiment_sample() {
    let (_temp, mut h) = workspace(650., 0);
    h.get_by_label("Browse").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    assert!(h
        .query_by_label("Search research")
        .is_some_and(|node| node.is_focused()));
    h.event(egui::Event::Text("S013".into()));
    h.run();
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
    assert!(h.get_by_label("Search research").is_focused());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_role(egui::accesskit::Role::TextInput).is_none());
    assert!(h.get_by_label("Browse").is_focused());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    assert_eq!(
        h.get_by_label("Search research").value().as_deref(),
        Some("S013")
    );
    let result = "seed-grid · fine · S013";
    press(&mut h, result);
    h.get_by_label("physics/seed/D-031@1#S013");
    h.key_press(egui::Key::F5);
    h.step();
    for _ in 0..800 {
        h.step();
        if h.query_by_label("Reading…").is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(h.query_by_label("Reading…").is_none());
    press(&mut h, "Back");
    assert!(h.get_by_label(result).is_focused());
    press(&mut h, "Forward");
    h.get_by_label("physics/seed/D-031@1#S013");
    assert!(h.get_by_label("Browse").is_focused());
}

#[test]
fn narrow_back_restores_the_row_on_its_page_after_the_browser_cursor_moves() {
    let (_temp, mut h) = workspace(650., 42);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.event(egui::Event::Text("fine".into()));
    h.run();
    press(&mut h, "Next experiments");
    let label = "fixture-41 · fine";
    press(&mut h, label);
    press(&mut h, "Back");
    assert!(h.get_by_label(label).is_focused());
    press(&mut h, "Previous experiments");
    assert!(h.query_by_label(label).is_none());
    press(&mut h, "Forward");
    press(&mut h, "Back");
    assert!(h.get_by_label(label).is_focused());
}
