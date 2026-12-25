use eframe::egui;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::solution::{Mapping, Workspace};
use pulse_ui::PulseApp;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const PAPER: &str = "C-0013 · Opóźnienia · papers";
const SERIES: &str = "measurements/series/a/latency.samples.json";

struct Fixture {
    temp: tempfile::TempDir,
    manifest: PathBuf,
    map: Mapping,
    local: PathBuf,
}

impl Fixture {
    fn new(data: &[u8]) -> Self {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let fixture = repo.join("docs/examples/solution");
        let temp = tempfile::tempdir().unwrap();
        let local = temp.path().join("local.json");
        let mut map: Mapping =
            serde_json::from_slice(&std::fs::read(fixture.join("local.json")).unwrap()).unwrap();
        for mapping in map.values_mut() {
            mapping.path = repo.join(&mapping.path);
        }
        let measurements = temp.path().join("measurements");
        let series = temp.path().join(SERIES);
        std::fs::create_dir_all(series.parent().unwrap()).unwrap();
        std::fs::write(&series, data).unwrap();
        map.get_mut("measurements").unwrap().path = measurements;
        std::fs::write(&local, serde_json::to_vec(&map).unwrap()).unwrap();
        Self {
            temp,
            manifest: fixture.join("research.solution.json"),
            map,
            local,
        }
    }

    fn open(&self, width: f32) -> Harness<'static, PulseApp> {
        let mut app = PulseApp::new(None);
        app.open_solution(&self.manifest, &self.local);
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 950.))
            .with_max_steps(30)
            .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
        wait_for(&mut h, "3 of 3 folders found");
        h
    }
}

fn wait_for(h: &mut Harness<'_, PulseApp>, text: &str) {
    for _ in 0..400 {
        h.step();
        if h.query_all_by_label(text).next().is_some() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{text} did not appear");
}

#[test]
fn narrow_sample_table_and_plot_share_selection_with_explicit_missing_values() {
    let fixture = Fixture::new(
        br#"{"unit":"ms","threshold":20,"samples":{"A-01":-16.2,"A-02":18.4,"A-03":null,"A-04":21.5}}"#,
    );
    let mut h = fixture.open(560.);
    h.get_by_label("Browse").click();
    h.run();
    // Search and its document list live in Find.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label(PAPER).click();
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

    h.get_by_label("A-04  ·  21.5 ms").click_accesskit();
    h.run();
    h.get_by_label("Missing only").click();
    h.run();
    h.get_by_label("Selected sample is filtered out");
    h.get_by_label("Selected sample  ·  A-04  ·  21.5 ms");
    h.get_by_label("A-03  ·  missing");
    assert!(h.query_all_by_label("A-04  ·  21.5 ms").next().is_none());
    h.get_by_label("Restore source series").click();
    h.run();
    h.get_by_label("A-04  ·  21.5 ms");
    h.get_by_label("Selected sample  ·  A-04  ·  21.5 ms");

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

#[test]
fn fifty_thousand_samples_restore_the_exact_page_and_preserve_manual_paging() {
    let samples: std::collections::BTreeMap<_, _> = (0..50_000)
        .map(|i| {
            let value = match i {
                0 => Some(-100_000),
                49_999 => Some(100_000),
                i if i % 100 == 0 => None,
                i => Some(i - 25_000),
            };
            (format!("S-{i:05}"), value)
        })
        .collect();
    let bytes =
        serde_json::to_vec(&serde_json::json!({"unit":"ms","threshold":-20,"samples":samples}))
            .unwrap();
    assert!(
        bytes.len() < 4 * 1024 * 1024,
        "fixture exceeds the series preview limit"
    );
    eprintln!("50,000 samples serialized as {} bytes", bytes.len());
    let fixture = Fixture::new(&bytes);
    let w = Workspace::load(
        std::fs::read_to_string(&fixture.manifest).unwrap(),
        &fixture.map,
    )
    .unwrap();
    let (series, stats) = w.view.series_with_stats(SERIES).unwrap();
    assert_eq!(series.samples["S-00000"], Some(-100_000.));
    assert_eq!(series.samples["S-25000"], None);
    assert_eq!(series.samples["S-49999"], Some(100_000.));
    assert_eq!(stats.count(false), 50_000);
    assert_eq!(stats.count(true), 499);
    assert_eq!(stats.median, Some(-1.));
    assert_eq!(stats.magnitude_limit, 100_000.);
    for (id, rank) in [("S-00000", 0), ("S-25000", 25_000), ("S-49999", 49_999)] {
        assert_eq!(stats.rank(id, false), Some(rank));
        assert_eq!(stats.ids(rank..rank + 1, false).next(), Some(id));
    }
    for (id, rank) in [("S-00100", 0), ("S-25000", 249), ("S-49900", 498)] {
        assert_eq!(stats.rank(id, true), Some(rank));
        assert_eq!(stats.ids(rank..rank + 1, true).next(), Some(id));
    }

    for (id, row, page) in [
        ("S-25000", "S-25000  ·  missing", "626 / 1250"),
        ("S-49999", "S-49999  ·  100000 ms", "1250 / 1250"),
    ] {
        let path = fixture.temp.path().join(format!("{id}.json"));
        w.save_selection(&path, true, Some(CLAIM.into()), Some(id.into()))
            .unwrap();
        let mut h = fixture.open(1420.);
        // A fresh lab opens on Start in a tab; the list of documents is in the view under it.
        h.run();
        h.get_by_label("Tab · Start");
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
        h.run();
        assert!(h.query_by_label("Tab · Start").is_none());
        h.query_all_by_label(PAPER).next().unwrap().click();
        h.run();
        h.get_by_label("Samples · absolute magnitude").click();
        h.run();
        h.get_by_label("1 / 1250");
        h.get_by_label("S-00000  ·  -100000 ms");
        h.get_by_label("49501 / 50000");
        h.get_by_label("-1 ms");

        h.get_by_label("Setup").click();
        h.run();
        let field = h.get_by_label("Snapshot file");
        assert_eq!(
            field.accesskit_node().role(),
            egui::accesskit::Role::TextInput
        );
        field.focus();
        h.run();
        h.event(egui::Event::Text(path.display().to_string()));
        h.run();
        h.get_by_label("Reopen snapshot").click_accesskit();
        wait_for(&mut h, "Historical snapshot");
        if h.query_all_by_label(page).next().is_none() {
            h.get_by_label("Samples · absolute magnitude")
                .click_accesskit();
            h.run();
        }
        h.get_by_label(page);
        h.get_by_label(row);

        h.get_by_label("Previous samples").click_accesskit();
        h.run();
        assert!(h.query_all_by_label(row).next().is_none());
        assert!(h.query_all_by_label(page).next().is_none());
        if id == "S-49999" {
            h.query_all_by_label("C-0013 · Replikacja · model")
                .next()
                .unwrap()
                .click_accesskit();
            h.run();
            assert!(h
                .query_all_by_label_contains("Selected sample")
                .next()
                .is_none());
            h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
            h.run();
            h.get_by_label(page);
        } else {
            h.get_by_label("Next samples").click_accesskit();
            h.run();
        }
        h.get_by_label(row);
        h.get_by_label("Missing only").click_accesskit();
        h.run();
        if id == "S-25000" {
            h.get_by_label("7 / 13");
            h.get_by_label(row);
        } else {
            h.get_by_label("Selected sample is filtered out");
            h.get_by_label("Restore source series").click_accesskit();
            h.run();
            h.get_by_label(page);
            h.get_by_label(row);
        }
    }
}

#[test]
fn signed_preview_keeps_the_selected_measurement_across_filter_and_mode_changes() {
    let fixture = Fixture::new(
        br#"{"unit":"ms","threshold":-2,"samples":{"A-01":-9,"A-02":-2,"A-03":null,"A-04":-1}}"#,
    );
    let mut h = fixture.open(560.);
    h.get_by_label("Browse").click();
    h.run();
    // Search and its document list live in Find.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label(PAPER).click();
    h.run();
    h.get_by_label("Samples · absolute magnitude").click();
    h.run();
    h.get_by_label("Show signed limit").click_accesskit();
    h.run();
    h.get_by_label("Samples · signed limit");
    h.get_by_label("Dashed line · signed threshold -2 ms");
    h.get_by_label("A-01  ·  -9 ms · at or below signed threshold");
    h.get_by_label("A-02  ·  -2 ms · at or below signed threshold");
    h.get_by_label("A-04  ·  -1 ms · above signed threshold")
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    let status = "Selected sample signed check · above signed threshold";
    h.get_by_label(status);
    h.get_by_label("Missing only").click_accesskit();
    h.run();
    h.get_by_label("A-03  ·  missing · check unavailable");
    h.get_by_label("Selected sample is filtered out");
    h.get_by_label(status);
    h.get_by_label("Restore source series").click_accesskit();
    h.run();
    h.get_by_label("Show signed limit").click_accesskit();
    h.run();
    h.get_by_label("Selected sample  ·  A-04  ·  -1 ms");
    h.get_by_label("A-04  ·  -1 ms");
    assert!(h.query_all_by_label(status).next().is_none());
}

#[cfg(feature = "snapshots")]
#[test]
#[ignore = "opt-in signed measurement PNGs using local wgpu"]
fn render_signed_preview() {
    let dir = tempfile::Builder::new()
        .prefix("signed-visual-")
        .tempdir()
        .unwrap()
        .keep();
    println!("signed preview renders: {}", dir.display());
    let fixture = Fixture::new(
        br#"{"unit":"ms","threshold":-2,"samples":{"A-01":-9,"A-02":-2,"A-03":null,"A-04":-1,"A-05":0,"A-06":7}}"#,
    );
    for width in [440, 640] {
        let mut h = fixture.open(width as f32);
        h.get_by_label("Browse").click();
        h.run();
        h.get_by_label(PAPER).click();
        h.run();
        h.get_by_label("Samples · absolute magnitude").click();
        h.run();
        h.get_by_label("Show signed limit").click_accesskit();
        h.run();
        h.get_by_label("A-04  ·  -1 ms · above signed threshold")
            .focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        h.get_by_label("Selected sample signed check · above signed threshold");
        let chart = h.get_by_label("Signed value by sample (ms)").rect();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width as f32, 950.));
        assert!(screen.contains_rect(chart), "{chart:?}");
        h.render()
            .unwrap()
            .save(dir.join(format!("signed-{width}.png")))
            .unwrap();
    }
}

#[test]
fn signed_table_wraps_a_long_sample_key_inside_a_narrow_card() {
    let id = "observation-".repeat(12);
    let series = serde_json::json!({"unit":"ms","threshold":-2,"samples":{(id.clone()):-1}});
    let fixture = Fixture::new(&serde_json::to_vec(&series).unwrap());
    let mut h = fixture.open(440.);
    h.get_by_label("Browse").click();
    h.run();
    // Search and its document list live in Find.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label(PAPER).click();
    h.run();
    h.get_by_label("Samples · absolute magnitude").click();
    h.run();
    h.get_by_label("Show signed limit").click_accesskit();
    h.run();
    let value = "-1 ms · above signed threshold";
    let row = format!("{id}  ·  {value}");
    let key_rect = h.get_by_label(&row).rect();
    let text_rect = h.get_by_label(value).rect();
    assert!(
        key_rect.right() <= text_rect.left(),
        "{key_rect:?} {text_rect:?}"
    );
    assert!(text_rect.right() <= 440., "{text_rect:?}");
    h.get_by_label(&row).click_accesskit();
    h.run();
    h.get_by_label(&format!("Selected sample  ·  {id}  ·  -1 ms"));
}
