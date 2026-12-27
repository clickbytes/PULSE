use eframe::egui;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::solution::Mapping;
use pulse_ui::PulseApp;
use std::{fs, path::Path, time::Duration};

fn demo(width: f32) -> (tempfile::TempDir, Harness<'static, PulseApp>) {
    let tmp = tempfile::tempdir().unwrap();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let demo = repo.join("docs/examples/experiments");
    let file = tmp.path().join("map.json");
    let mut map: Mapping =
        serde_json::from_slice(&fs::read(demo.join("local.json")).unwrap()).unwrap();
    for local in map.values_mut() {
        local.path = repo.join(&local.path)
    }
    fs::write(&file, serde_json::to_vec(&map).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&demo.join("research.solution.json"), &file);
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 980.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..800 {
        h.step();
        if h.query_all_by_label("2 of 2 folders found")
            .next()
            .is_some()
        {
            h.run();
            close_first_view(&mut h);
            return (tmp, h);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("experiment fixture unavailable")
}
/// A fresh lab opens on a claim in a tab, with Start beside it. These tests are about the card of
/// the middle view, which shows once both are closed.
fn close_first_view(h: &mut Harness<'_, PulseApp>) {
    h.get_by_label_contains("Claim tab · ");
    for _ in 0..2 {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
        h.run();
    }
    assert!(h
        .query_all_by_label_contains("Claim tab · ")
        .next()
        .is_none());
    assert!(h.query_by_label("Tab · Start").is_none());
}
fn press(h: &mut Harness<'_, PulseApp>, label: &str) {
    h.get_by_label(label).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
}

#[test]
fn same_alias_distinct_rules_and_absent_coarse_selection() {
    let (_tmp, mut h) = demo(660.);
    h.get_by_label("physics/seed · C-017@2");
    h.get_by_label("Grid coverage · 9 / 17");
    h.get_by_label("Over limit · 0");
    press(&mut h, "fine · 17");
    h.get_by_label("Grid coverage · 17 / 17");
    h.get_by_label("Over limit · 1");
    press(&mut h, "First exceedance");
    h.get_by_label("physics/seed/D-031@1#S013");
    h.get_by_label("Over limit · +0.34 %");
    press(&mut h, "coarse · 9");
    h.get_by_label("Absent from this view · S013");
    assert!(h.query_by_label("Over limit · +0.34 %").is_none());
    press(&mut h, "SYNAPSE · synapse-budget");
    h.get_by_label("systems/synapse · C-017@2");
    assert!(h.query_by_label("Absent from this view · S013").is_none());
    press(&mut h, "S013 · -1 ms");
    h.get_by_label("systems/synapse/D-031@1#S013");
    h.get_by_label("Within limit · -1 ms");
    press(&mut h, "First exceedance");
    h.get_by_label("systems/synapse/D-031@1#S002");
    h.get_by_label("Over limit · +4 ms");
    press(&mut h, "SEED · seed-grid");
    h.get_by_label("Absent from this view · S013");
    press(&mut h, "fine · 17");
    h.get_by_label("physics/seed/D-031@1#S013");
    h.get_by_label("Over limit · +0.34 %");
}
#[test]
fn signed_plot_hit_has_the_same_row_as_the_keyboard() {
    let (_tmp, mut h) = demo(1410.);
    press(&mut h, "fine · 17");
    let plot = h.get_by_label("Signed values (%)").rect();
    let point = egui::pos2(plot.left() + plot.width() * 13.5 / 17., plot.center().y);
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
    h.get_by_label("physics/seed/D-031@1#S013");
    press(&mut h, "S008 · 0 %");
    h.get_by_label("physics/seed/D-031@1#S008");
    assert!(h.query_by_label("physics/seed/D-031@1#S013").is_none());
}

#[test]
fn a_data_set_of_the_seed_lab_opened_from_the_tree_shows_its_values() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let demo = repo.join("docs/examples/experiments");
    let file = tmp.path().join("map.json");
    let mut map: Mapping =
        serde_json::from_slice(&fs::read(demo.join("local.json")).unwrap()).unwrap();
    for local in map.values_mut() {
        local.path = repo.join(&local.path)
    }
    fs::write(&file, serde_json::to_vec(&map).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&demo.join("history.solution.json"), &file);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 980.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..800 {
        h.step();
        if h.query_all_by_label("2 of 2 folders found")
            .next()
            .is_some()
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run();

    // The filter of the tree is typed in Find; the Lab tree then shows the matching rows.
    press(&mut h, "Find panel");
    h.get_by_label("Filter tree").focus();
    h.run();
    h.event(egui::Event::Text("D-031".into()));
    h.run();
    press(&mut h, "Lab panel");
    // Both projects have a data set of this name; SEED comes first.
    h.query_all_by_label("D-031@1")
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .expect("the row of the data set in the tree")
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();

    h.get_by_label("Tab · Measurements");
    h.get_by_label("coarse · 9");
    h.get_by_label("fine · 17");
    h.get_by_label("Row S013");
    assert!(h.query_by_label("Select a data view").is_none());
    let unfinished = h.query_all_by_label_contains("Tab · ").any(|tab| {
        let label = tab.accesskit_node().label();
        label.is_some_and(|label| label.ends_with(" · "))
    });
    assert!(!unfinished);
}
