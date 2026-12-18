use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

#[test]
fn keyboard_history_restores_the_document_tab_and_survives_reload() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let demo = repo.join("docs/examples/solution");
    let temp = tempfile::tempdir().unwrap();
    let local = temp.path().join("local.json");
    let mut map: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(demo.join("local.json")).unwrap()).unwrap();
    for mapping in map.values_mut() {
        mapping.path = repo.join(&mapping.path);
    }
    std::fs::write(&local, serde_json::to_vec(&map).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&demo.join("research.solution.json"), &local);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1420., 950.))
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    let paper = "C-0013 · Opóźnienia · papers";
    let replication = "C-0013 · Replikacja · model";
    for _ in 0..200 {
        h.step();
        if h.query_all_by_label(paper).next().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.query_all_by_label(paper).next().unwrap().click();
    h.run();
    h.get_by_label("Samples · absolute magnitude").click();
    h.run();
    h.get_by_label_contains("A-02").click();
    h.run();
    h.get_by_label_contains("Selected sample  ·  A-02");
    h.query_all_by_label(replication).next().unwrap().click();
    h.run();

    h.get_by_role(egui::accesskit::Role::TextInput).focus();
    h.run();
    h.event(egui::Event::Text("C-0013".into()));
    h.run();
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
    assert!(h.get_by_role(egui::accesskit::Role::TextInput).is_focused());
    assert!(h
        .query_all_by_label_contains("Selected sample")
        .next()
        .is_none());
    h.query_all_by_label(replication).next().unwrap().focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
    assert!(h.query_all_by_label(paper).any(|node| node.is_focused()));
    h.get_by_label_contains("Selected sample  ·  A-02");

    h.key_press(egui::Key::F5);
    h.step();
    for _ in 0..200 {
        h.step();
        if h.query_all_by_label("Reading…").next().is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(h.query_all_by_label("Reading…").next().is_none());
    assert!(h.query_all_by_label(paper).any(|node| node.is_focused()));
    h.get_by_label_contains("Selected sample  ·  A-02");
    assert_eq!(
        h.get_by_role(egui::accesskit::Role::TextInput)
            .value()
            .as_deref(),
        Some("C-0013")
    );

    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowRight);
    h.run();
    assert!(h
        .query_all_by_label(replication)
        .any(|node| node.is_focused()));
    assert!(h
        .query_all_by_label_contains("Selected sample")
        .next()
        .is_none());
}
