mod menu_line;
use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::solution::Mapping;
use pulse_ui::PulseApp;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

const HISTORICAL: &str = include_str!("../../docs/examples/experiments/history.solution.json");
const UNBOUND: &str = include_str!("../../docs/examples/experiments/research.solution.json");
const FINE: &str = "Open sample · fine · S013";
const COARSE: &str = "Open view · coarse";
const SELECTED: &str = "physics/seed/D-031@1#S013";
type Window = Harness<'static, PulseApp>;

struct Inputs {
    _temp: tempfile::TempDir,
    manifest: PathBuf,
    mapping: PathBuf,
    history: PathBuf,
}

impl Inputs {
    fn new(raw: &str) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let manifest = temp.path().join("research.solution.json");
        let mapping = temp.path().join("local.json");
        let mut map: Mapping =
            serde_json::from_str(include_str!("../../docs/examples/experiments/local.json"))
                .unwrap();
        for entry in map.values_mut() {
            entry.path = repo.join(&entry.path);
        }
        let seed = temp.path().join("seed");
        fs::create_dir(&seed).unwrap();
        let source = &mut map.get_mut("seed-data").unwrap().path;
        for file in ["manifest.json", "seed.csv", "history.json"] {
            fs::copy(source.join(file), seed.join(file)).unwrap();
        }
        *source = seed.clone();
        fs::write(&manifest, raw).unwrap();
        fs::write(&mapping, serde_json::to_vec(&map).unwrap()).unwrap();
        Self {
            _temp: temp,
            manifest,
            mapping,
            history: seed.join("history.json"),
        }
    }

    fn open(&self, app: &mut PulseApp) {
        app.open_solution(&self.manifest, &self.mapping);
    }

    fn window(&self, width: f32) -> Window {
        let mut app = PulseApp::new(None);
        self.open(&mut app);
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 840.))
            .with_accessibility_check(true)
            .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
        until(&mut h, |h| {
            h.query_by_label("2 of 2 folders found").is_some()
        });
        close_first_view(&mut h);
        h
    }
}

/// A fresh lab opens on its first claim with a Start tab beside it; closing both shows the
/// experiment card these tests read.
fn close_first_view(h: &mut Window) {
    for tab in ["Claim tab · C-017@2", "Tab · Start"] {
        h.get_by_label(tab);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
        h.run();
        assert!(h.query_by_label(tab).is_none());
    }
}

fn until(h: &mut Window, condition: impl Fn(&Window) -> bool) {
    for _ in 0..800 {
        h.step();
        if condition(h) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("expected history state did not become visible");
}

fn press(h: &mut Window, label: &str) {
    menu_line::reveal(h, label);
    h.get_by_label(label).focus();
    h.run();
    assert!(h.get_by_label(label).is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
}

#[test]
fn narrow_history_routes_to_exact_view_and_sample_and_back_to_origin() {
    let inputs = Inputs::new(HISTORICAL);
    let mut h = inputs.window(650.);
    press(&mut h, "Show declared history");
    h.get_by_label("Synthetic history");
    h.get_by_label("Milestones in listed order · 8");
    h.get_by_label("R-019 · Contested");
    h.get_by_label("Exact statement for this revision is unavailable.");
    h.get_by_label("Verified view coverage · 9 / 17");
    h.get_by_label("Verified view coverage · 17 / 17");
    assert!(h.query_by_label("Show protocol and coverage").is_some());

    press(&mut h, FINE);
    h.get_by_label(SELECTED);
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
    assert!(h.get_by_label(FINE).is_focused());
    assert!(h.query_by_label(SELECTED).is_none());
    press(&mut h, FINE);
    press(&mut h, COARSE);
    h.get_by_label("Grid coverage · 9 / 17");
    assert!(h.query_by_label(SELECTED).is_none());
    assert!(h.query_by_label("Absent from this view · S013").is_none());
    assert!(h.get_by_label("coarse · 9").is_focused());

    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    assert!(h.get_by_label("Search research").is_focused());
    h.key_press(egui::Key::Escape);
    h.run();
    h.get_by_label("Hide declared history");
    h.get_by_label("Grid coverage · 9 / 17");
}

#[test]
fn wide_history_does_not_follow_aliases_or_a_replaced_workspace() {
    let inputs = Inputs::new(HISTORICAL);
    let mut h = inputs.window(1500.);
    press(&mut h, "Show declared history");
    press(&mut h, "Declared relations");
    h.get_by_label("F-042 · supports · C-017@2");
    h.get_by_label("F-057 · challenges · C-017@2");
    h.get_by_label("The hypothesis target is unavailable in this history.");
    press(&mut h, FINE);
    press(&mut h, "SYNAPSE · synapse-budget");
    assert!(h.query_by_label("Synthetic history").is_none());
    assert!(h.query_by_label(FINE).is_none());
    assert!(h.query_by_label(SELECTED).is_none());
    press(&mut h, "Back");
    h.get_by_label(SELECTED);
    let replacement = Inputs::new(UNBOUND);
    replacement.open(h.state_mut());
    until(&mut h, |h| {
        h.query_by_label("2 of 2 folders found").is_some()
            && h.query_by_label("Hide declared history").is_none()
    });
    assert!(h.query_by_label("Show declared history").is_none());
    assert!(h.query_by_label(FINE).is_none());
}

#[test]
fn wrong_history_digest_is_visible_in_polish_and_keeps_deterministic_data() {
    let mut manifest: serde_json::Value = serde_json::from_str(HISTORICAL).unwrap();
    manifest["experiments"][0]["history"]["sha256"] = "0".repeat(64).into();
    let inputs = Inputs::new(&manifest.to_string());
    let mut h = inputs.window(650.);
    press(&mut h, "PL / EN");
    press(&mut h, "Pokaż zadeklarowaną historię");
    h.get_by_label("Zadeklarowana historia jest niedostępna");
    h.get_by_label("Pokrycie siatki · 9 / 17");
    assert!(h.query_by_label("Otwórz próbkę · fine · S013").is_none());
}

#[test]
fn refresh_rechecks_history_bytes_and_invalidates_the_old_repository_pin() {
    let inputs = Inputs::new(HISTORICAL);
    let mut h = inputs.window(650.);
    press(&mut h, "Show declared history");
    press(&mut h, FINE);
    h.get_by_label(SELECTED);
    fs::write(&inputs.history, "{}").unwrap();

    h.key_press(egui::Key::F5);
    until(&mut h, |h| {
        h.query_by_label("Show declared history").is_some()
    });
    assert!(h.query_by_label(SELECTED).is_none());
    h.get_by_label("Experiment revision unavailable: seed-grid");
    h.get_by_label("Grid coverage · 9 / 17");
    press(&mut h, "Show declared history");
    h.get_by_label("Declared history unavailable");
    assert!(h.query_by_label(FINE).is_none());
}
