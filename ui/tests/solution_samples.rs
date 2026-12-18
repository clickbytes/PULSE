use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

#[test]
fn narrow_sample_table_and_plot_share_selection_with_explicit_missing_values() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let fixture = repo.join("docs/examples/solution");
    let temp = tempfile::tempdir().unwrap();
    let local = temp.path().join("local.json");
    let mut map: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(fixture.join("local.json")).unwrap()).unwrap();
    for mapping in map.values_mut() {
        mapping.path = repo.join(&mapping.path);
    }
    let measurements = temp.path().join("measurements");
    let series = measurements.join("series/a");
    std::fs::create_dir_all(&series).unwrap();
    std::fs::write(
        series.join("latency.samples.json"),
        r#"{"unit":"ms","threshold":20,"samples":{"A-01":-16.2,"A-02":18.4,"A-03":null,"A-04":21.5}}"#,
    )
    .unwrap();
    map.get_mut("measurements").unwrap().path = measurements;
    std::fs::write(&local, serde_json::to_vec(&map).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&fixture.join("research.solution.json"), &local);
    let mut h = Harness::builder()
        .with_size(egui::vec2(560., 950.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..200 {
        h.step();
        if h.query_all_by_label("Browse").next().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.get_by_label("Browse").click();
    h.run();
    h.get_by_label("C-0013 · Opóźnienia · papers").click();
    h.run();
    h.get_by_label("Coverage");
    h.get_by_label("3 / 4");
    h.get_by_label("Threshold");
    h.get_by_label("20 ms");
    h.get_by_label("Samples · absolute magnitude").click();
    h.run();

    h.get_by_label("A-01  ·  -16.2 ms").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label("Selected sample  ·  A-01  ·  -16.2 ms");

    h.get_by_label("Missing only").click();
    h.run();
    h.get_by_label("Selected sample is filtered out");
    h.get_by_label("Selected sample  ·  A-01  ·  -16.2 ms");
    h.get_by_label("A-03  ·  missing");
    assert!(h.query_all_by_label("A-01  ·  -16.2 ms").next().is_none());
    h.get_by_label("Restore source series").click();
    h.run();
    h.get_by_label("A-01  ·  -16.2 ms");
    h.get_by_label("Selected sample  ·  A-01  ·  -16.2 ms");

    let plot = h.get_by_label("Absolute magnitude by sample (ms)").rect();
    let point = egui::pos2(plot.left() + plot.width() * 0.625, plot.center().y);
    h.event(egui::Event::PointerMoved(point));
    h.step();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    h.get_by_label("Selected sample  ·  A-03  ·  missing");
}
