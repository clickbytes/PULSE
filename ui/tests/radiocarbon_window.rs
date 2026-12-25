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

/// The data set of the last 9,000 years, opened from the palette as a tab of its own.
fn data_tab() -> Window {
    let mut h = lab();
    palette(&mut h, "D-201");
    expect(&mut h, "every-50 · 181");
    h
}

fn press(h: &mut Window, label: &str) {
    h.get_by_label(label).focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// A click with the pointer on the left end of the chart, where the oldest point is.
fn click_oldest_point(h: &mut Window) {
    h.get_by_label("Signed values (%)").scroll_to_me();
    h.run();
    let plot = h.get_by_label("Signed values (%)").rect();
    let point = egui::pos2(plot.left() + 2., plot.center().y);
    h.event(egui::Event::PointerMoved(point));
    h.step();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
    h.run();
}

/// The one tab of measurements in the strip is this one, and it is the page in front.
fn in_front(h: &Window, tab: &str) {
    h.get_by_label(tab);
    assert_eq!(
        h.query_all_by_label_contains("Tab · Measurements").count(),
        1,
        "{tab}"
    );
    // Only the tab of a data set has this button; the card of the middle view has none.
    h.get_by_label("About this data");
}

#[test]
fn a_data_set_opened_from_the_palette_shows_its_measurements() {
    let h = data_tab();
    h.get_by_label("every-50 · 181");
    h.get_by_label("every-500 · 19");
    assert!(has(&h, "Differences from exp(s)"));
    assert!(!has(&h, "Select a data view"));
    h.get_by_label("Tab · Measurements");
    let unfinished = h.query_all_by_label_contains("Tab · ").any(|tab| {
        let label = tab.accesskit_node().label();
        label.is_some_and(|label| label.ends_with(" · "))
    });
    assert!(!unfinished);
}

#[test]
fn the_measurements_page_has_no_point_buttons() {
    let h = data_tab();
    h.get_by_label("Row BP09000");
    let tile = h.query_all_by_label_contains("BP0").any(|node| {
        let label = node.accesskit_node().label().unwrap_or_default();
        node.accesskit_node().role() == Role::Button
            && (label.starts_with("BP0") || label.starts_with("■ BP0"))
            && label.contains(" · ")
    });
    assert!(!tile);
}

#[test]
fn the_table_is_shown_without_a_toggle() {
    let h = data_tab();
    assert!(h.query_by_label("Measured values").is_none());
    h.get_by_label("Row BP09000");
    h.get_by_label("exp(s)");
}

#[test]
fn protocol_and_history_open_on_the_measurements_page() {
    let mut h = data_tab();
    assert!(!has(&h, "Hide protocol"));
    assert!(!has(&h, "Declared experiment history"));
    activate(&mut h, "Show declared history");
    expect(&mut h, "Declared experiment history");
    activate(&mut h, "Show protocol and coverage");
    expect(&mut h, "Hide protocol");
    in_front(&h, "Tab · Measurements");
}

#[test]
fn a_click_on_the_measurements_tab_stays_on_it_and_back_undoes_one_click() {
    let mut h = data_tab();
    activate(&mut h, "every-500 · 19");
    in_front(&h, "Tab · Measurements · every-500");
    activate(&mut h, "Row BP08500");
    in_front(&h, "Tab · Measurements · BP08500");
    click_oldest_point(&mut h);
    in_front(&h, "Tab · Measurements · BP09000");
    press(&mut h, "Back");
    in_front(&h, "Tab · Measurements · BP08500");
    press(&mut h, "Back");
    in_front(&h, "Tab · Measurements · every-500");
    press(&mut h, "Back");
    in_front(&h, "Tab · Measurements");
}

#[test]
fn closing_the_measurements_tab_shows_no_earlier_point_of_it() {
    let mut h = data_tab();
    activate(&mut h, "every-500 · 19");
    activate(&mut h, "Row BP08500");
    activate(&mut h, "Row BP08000");
    in_front(&h, "Tab · Measurements · BP08000");
    h.key_press_modifiers(Modifiers::COMMAND, Key::W);
    h.run();
    assert!(!has(&h, "Tab · Measurements"));
    assert!(!has(&h, "About this data"));
    h.get_by_label("Claim tab · C-101@1");
}

#[test]
fn the_chart_of_the_tab_names_the_declared_quantity_and_unit() {
    let h = data_tab();
    assert!(has(&h, "Across: Calendar age before 1950 (years)"));
    assert!(!has(&h, "s (the scan parameter)"));
}
