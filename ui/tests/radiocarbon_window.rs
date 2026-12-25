//! The radiocarbon example lab in the window: its pages open and nothing calls the real numbers
//! made up.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

fn lab() -> Window {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let example = root.join("docs/examples/radiocarbon");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(example.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let map = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(map.as_file(), &mapping).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&example.join("radiocarbon.solution.json"), map.path());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    expect(&mut h, "Palette");
    h
}

fn has(h: &Window, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

fn expect(h: &mut Window, text: &str) {
    let started = std::time::Instant::now();
    while started.elapsed() < Duration::from_secs(30) {
        h.step();
        if has(h, text) {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let labels = h.root().children_recursive();
    let shown: Vec<_> = labels.filter_map(|n| n.accesskit_node().label()).collect();
    panic!("\"{text}\" did not appear; shown: {shown:#?}");
}

fn activate(h: &mut Window, text: &str) {
    expect(h, text);
    h.query_all_by_label_contains(text)
        .find(|node| matches!(node.accesskit_node().role(), Role::Button | Role::Link))
        .unwrap_or_else(|| panic!("No button or link with \"{text}\""))
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn palette(h: &mut Window, query: &str) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    h.event(egui::Event::Text(query.into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn real(h: &mut Window, page: &str) {
    assert!(!has(h, "Made-up test data"), "{page}");
    assert!(!has(h, "Declared history unavailable"), "{page}");
    #[cfg(feature = "snapshots")]
    if let Ok(folder) = std::env::var("PICTURES") {
        let picture = h.render().unwrap();
        picture.save(format!("{folder}/{page}.png")).unwrap();
    }
}

#[test]
fn the_pages_of_the_radiocarbon_lab_open_and_show_real_data() {
    let mut h = lab();
    real(&mut h, "c14-first");
    palette(&mut h, "Old wood fits");
    expect(&mut h, "Claim tab · C-101@1");
    real(&mut h, "c14-libby");
    palette(&mut h, "Steady air for 9,000");
    expect(&mut h, "Claim tab · C-201@2");
    assert!(has(&h, "F-202"));
    real(&mut h, "c14-claim");
    activate(&mut h, "Compare with version 1");
    expect(&mut h, "comparison of versions");
    assert!(has(&h, "the last 20,000 years"));
    real(&mut h, "c14-compare");
    palette(&mut h, "Steady air for 9,000");
    activate(&mut h, "History of this claim");
    expect(&mut h, "Steps in the order of the file");
    assert!(has(&h, "1949-12-23"));
    real(&mut h, "c14-history");
    palette(&mut h, "D-201");
    h.run();
    real(&mut h, "c14-data");
    palette(&mut h, "Steady air for 20,000");
    expect(&mut h, "Claim tab · C-201@1");
    real(&mut h, "c14-early");
}
