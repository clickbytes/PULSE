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
    h.get_by_label("What is in this file?");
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
    assert!(!has(&h, "What is in this file?"));
    h.get_by_label("Claim tab · C-101@1");
}

#[test]
fn the_chart_of_the_tab_names_the_declared_quantity_and_unit() {
    let h = data_tab();
    assert!(has(&h, "Across: Calendar age before 1950 (years)"));
    assert!(!has(&h, "s (the scan parameter)"));
}

/// The same tab in a window high enough for the chart and the whole table frame at once.
fn tall_data_tab() -> Window {
    let mut h = data_tab();
    h.set_size(egui::vec2(1440., 2000.));
    h.run();
    h
}

fn row_top(h: &Window, row: &str) -> f32 {
    h.get_by_label(row).rect().top()
}

#[test]
fn the_table_scrolls_to_rows_that_do_not_fit_in_it() {
    let mut h = tall_data_tab();
    // The table is 255 high; the last row of its first page is far below that.
    let start = row_top(&h, "Row BP09000");
    assert!(row_top(&h, "Row BP07050") > start + 255.);
    let chart = h.get_by_label("Signed values (%)").rect();

    let at = h.get_by_label("Row BP09000").rect().center();
    h.event(egui::Event::PointerMoved(at));
    for _ in 0..12 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -200.),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(4);
    }
    h.run();
    let last = h.get_by_label("Row BP07050").rect();
    assert!(
        last.top() > start - 40. && last.bottom() < start + 255.,
        "{last:?}, the table began at {start}"
    );
    assert!(row_top(&h, "Row BP09000") < start - 255.);
    // The table scrolled, not the page.
    assert_eq!(h.get_by_label("Signed values (%)").rect(), chart);
}

/// Where the chart marks the chosen point, as a share of the way from its oldest point to its
/// newest. The chart says this only by what it draws: the chosen point is the big circle.
fn marked_on_chart(h: &Window) -> Option<f32> {
    fn circles(shape: &egui::Shape, out: &mut Vec<(egui::Pos2, f32)>) {
        match shape {
            egui::Shape::Circle(circle) => out.push((circle.center, circle.radius)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| circles(shape, out)),
            _ => {}
        }
    }
    let plot = h.get_by_label("Signed values (%)").rect();
    let mut all = Vec::new();
    for clipped in &h.output().shapes {
        circles(&clipped.shape, &mut all);
    }
    all.retain(|(center, _)| plot.contains(*center));
    let small = all.iter().map(|(_, r)| *r).fold(f32::INFINITY, f32::min);
    let left = all.iter().map(|(c, _)| c.x).fold(f32::INFINITY, f32::min);
    let right = all
        .iter()
        .map(|(c, _)| c.x)
        .fold(f32::NEG_INFINITY, f32::max);
    let marked: Vec<f32> = all
        .iter()
        .filter(|(_, radius)| *radius > 2. * small)
        .map(|(center, _)| (center.x - left) / (right - left))
        .collect();
    let first = *marked.first()?;
    // Each view that holds the point marks it, all at the same place.
    assert!(
        marked.iter().all(|x| (x - first).abs() < 0.001),
        "{marked:?}"
    );
    Some(first)
}

fn row_chosen(h: &Window, row: &str) -> bool {
    h.get_by_label(row).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

#[test]
fn the_chart_and_the_table_choose_the_same_point() {
    let mut h = tall_data_tab();
    assert_eq!(marked_on_chart(&h), None);

    // A row chosen in the table is the point the chart marks.
    activate(&mut h, "every-500 · 19");
    for (row, place) in [
        ("Row BP09000", 0.),
        ("Row BP04500", 0.5),
        ("Row BP00000", 1.),
    ] {
        activate(&mut h, row);
        assert!(row_chosen(&h, row), "{row}");
        let marked = marked_on_chart(&h).expect(row);
        assert!((marked - place).abs() < 0.01, "{row}: {marked}");
    }

    // A point clicked on the chart is the row the table marks.
    click_oldest_point(&mut h);
    assert!(row_chosen(&h, "Row BP09000"));
    assert!(!row_chosen(&h, "Row BP00000"));
    assert!(marked_on_chart(&h).expect("the oldest point") < 0.01);
}
