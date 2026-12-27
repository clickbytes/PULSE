use eframe::egui;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse_ui::PulseApp;
use std::{fs, path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

fn click(h: &mut Window, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run();
    h.get_by_label(label).click();
    h.run();
}

fn wait_for_workbench(h: &mut Window) {
    for _ in 0..400 {
        h.step();
        if h.query_by_label("Palette").is_some() {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("Workbench did not mount the solution");
}

fn workbench(width: f32) -> Window {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let examples = root.join("docs/examples/experiments");
    let temp = tempfile::tempdir().unwrap();
    let map_file = temp.path().join("local.json");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    fs::write(&map_file, serde_json::to_vec(&mapping).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&examples.join("history.solution.json"), &map_file);
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 1050.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    wait_for_workbench(&mut h);
    h
}

/// The tab of the work says that a decision is waited for: its hint and its description.
fn waits(h: &Window) -> bool {
    let tab = h.get_by_label("Panel tab · AI at work");
    let said = tab.accesskit_node().description();
    said.as_deref() == Some("AI example · 1 awaiting your decision")
}

#[test]
fn example_work_panel_opens_followups_and_retains_deferred_results() {
    let mut h = workbench(1440.);
    click(&mut h, "Panel tab · AI at work");
    h.get_by_label("1 needs your decision");
    assert!(waits(&h));
    click(&mut h, "Compare the experiments");
    h.get_by_label("Tab · Experiments side by side");
    h.get_by_label("A · Measure S013 again");
    h.get_by_label("B · Measure the neighbouring points");
    click(&mut h, "Write to the AI");
    assert!(h.get_by_label("Steering note").is_focused());
    h.event(egui::Event::Text("Measure the baseline again".into()));
    h.run();
    click(&mut h, "Save note and show proposal");
    h.get_by_label("C · Measure the baseline first");
    assert!(!waits(&h));
    click(&mut h, "Show example result for C");
    assert!(waits(&h));
    click(&mut h, "Defer review");
    assert!(h
        .get_by_label("Reason for deferring the review")
        .is_focused());
    h.event(egui::Event::Text(
        "Keep both runs until the baseline is checked".into(),
    ));
    h.run();
    click(&mut h, "Save reason and defer");
    h.get_by_label("Keep both runs until the baseline is checked");
    h.get_by_label("A · Measure S013 again");
    h.get_by_label("B · Measure the neighbouring points");
    h.get_by_label("C · Measure the baseline first");
    assert!(!waits(&h));

    click(&mut h, "Back");
    assert!(h.get_by_label("Compare the experiments").is_focused());
    click(&mut h, "Forward");
    h.get_by_label("Keep both runs until the baseline is checked");
}

#[test]
fn compact_followups_replace_the_panel_and_back_restores_it() {
    let mut h = workbench(560.);
    click(&mut h, "AI at work panel");
    click(&mut h, "Compare the experiments");
    h.get_by_label("A · Measure S013 again");
    h.get_by_label("B · Measure the neighbouring points");
    click(&mut h, "Back");
    assert!(h.get_by_label("Compare the experiments").is_focused());
    click(&mut h, "Forward");
    h.get_by_label("A · Measure S013 again");
}
