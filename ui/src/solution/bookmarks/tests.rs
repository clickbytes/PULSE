use super::*;
use crate::{solution::testkit::*, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};
use std::fs;

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
type Window = Harness<'static, PulseApp>;

fn start(app: PulseApp) -> Window {
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_max_steps(60)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    settle(&mut h);
    h
}

fn fail_action(h: &mut Window, label: &str) {
    h.get_by_label(label).click_accesskit();
    for _ in 0..400 {
        h.step();
        if h.state().model.solution.failed {
            h.run();
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("expected failed bookmark open")
}

fn label_for(verb: &str, number: usize, pin: &SavedPin) -> String {
    format!("{verb} · #{number} · {}", &pin.revision()[..10])
}

#[test]
fn two_revisions_survive_restart_and_missing_pin_keeps_the_open_view() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    let base = workspace();
    let mut map = base.mapping.clone();
    let path = dir.path().join("papers/claims/C-0013.md");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    map.get_mut("papers").unwrap().path = dir.path().join("papers");
    let before = dir.path().join("first.json");
    let after = dir.path().join("second.json");
    let mut h = start(app);
    for (file, body) in [(&before, "Original"), (&after, "Revision two")] {
        fs::write(&path, format!("{}\n{body}", base.view.documents[CLAIM].raw)).unwrap();
        let w = Workspace::load(base.receipt.manifest.clone(), &map).unwrap();
        w.save_selection(file, true, Some(CLAIM.into()), Some("A-01".into()))
            .unwrap();
        let s = &mut h.state_mut().model.solution;
        s.install(Box::new(w), false);
        s.nav
            .apply(
                s.workspace.as_ref().unwrap(),
                Navigate::DocumentSample {
                    document: CLAIM.into(),
                    sample: "A-02".into(),
                },
            )
            .unwrap();
        s.save_path = file.display().to_string();
        h.run();
        click(&mut h, "Setup");
        press(&mut h, "Pin selection");
    }
    let prefs = serde_json::to_value(&h.state().model.solution.prefs).unwrap();
    let pins: Vec<_> = h
        .state()
        .model
        .solution
        .prefs
        .bookmarks
        .iter()
        .map(|slot| {
            let Slot::Known(pin) = slot else {
                panic!("unexpected pin")
            };
            pin.clone()
        })
        .collect();
    assert_eq!(pins.len(), 2);
    assert_ne!(pins[0].revision(), pins[1].revision());
    assert!(!prefs["bookmarks"].to_string().contains("Revision two"));
    press(&mut h, &label_for("Compare pin", 2, &pins[1]));
    assert!(h.state().model.solution.comparison.is_some());
    drop(h);
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.restore(&prefs);
    s.active = true;
    let mut h = start(app);
    fs::remove_file(&after).unwrap();
    press(&mut h, &label_for("Open pin", 2, &pins[1]));
    h.get_by_label("Historical snapshot");
    h.key_press(egui::Key::F5);
    settle(&mut h);
    let s = &h.state().model.solution;
    assert_eq!(s.nav.current.sample.as_deref(), Some("A-02"));
    let old = s.workspace.clone().unwrap();
    assert_eq!(old.receipt.sample.as_deref(), Some("A-01"));
    assert!(old.view.documents[CLAIM].raw.ends_with("Original"));
    click(&mut h, "Setup");
    fail_action(&mut h, &label_for("Open pin", 1, &pins[0]));
    let s = &h.state().model.solution;
    assert!(Arc::ptr_eq(&old, s.workspace.as_ref().unwrap()));
    assert_eq!(
        s.prefs.bookmarks,
        pins.iter().cloned().map(Slot::Known).collect::<Vec<_>>()
    );
    assert!(s.message.contains("missing"));
    fs::copy(&before, &after).unwrap();
    h.get_by_label(&label_for("Open pin", 1, &pins[0]))
        .click_accesskit();
    for _ in 0..300 {
        h.step();
        if h.state().model.solution.message.contains("bytes changed") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(h.state().model.solution.message.contains("bytes changed"));
    h.get_by_label(&label_for("Unpin", 1, &pins[0])).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(h.state().model.solution.prefs.bookmarks.len(), 2);
    press(&mut h, "Confirm unpin");
    assert_eq!(h.state().model.solution.prefs.bookmarks.len(), 1);
    assert!(after.exists());
}

#[test]
fn pin_overrides_receipt_experiment_and_filtered_focus_is_unavailable() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("two-experiments.json");
    let mut map: Mapping = serde_json::from_str(include_str!(
        "../../../../docs/examples/experiments/local.json"
    ))
    .unwrap();
    for local in map.values_mut() {
        local.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&local.path);
    }
    let w = Workspace::load(
        include_str!("../../../../docs/examples/experiments/research.solution.json").into(),
        &map,
    )
    .unwrap();
    w.save_experiment_selection(&file, true, "seed-grid", "coarse", "S000")
        .unwrap();
    let target = PinSelector::Experiment {
        experiment: "seed-grid".into(),
        view: "fine".into(),
        sample: "S013".into(),
    };
    let pin = SavedPin::capture_displayed(&file, target, &w).unwrap();
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.prefs.bookmarks.push(Slot::Known(pin.clone()));
    let mut h = start(app);
    press(&mut h, &label_for("Open pin", 1, &pin));
    let s = &h.state().model.solution;
    assert_eq!(
        s.nav.current.experiment.as_ref().unwrap().visible_sample(),
        Some("S013")
    );
    assert!(s.nav.history.is_empty());
    assert!(s.prefs.maps.values().all(Mapping::is_empty));
    click(&mut h, "coarse · 9");
    let selection = h.state().model.solution.nav.current.clone();
    h.key_press(egui::Key::F5);
    settle(&mut h);
    assert_eq!(h.state().model.solution.nav.current, selection);
    assert!(!h.state().model.solution.nav.history.is_empty());
    assert!(h.state().model.solution.save_path.is_empty());
    click(&mut h, "Setup");
    assert!(h.query_by_label("Pin selection").is_none());
    // The menu is where a draft would be offered.
    click(&mut h, "More");
    h.get_by_label("Projects");
    assert!(h.query_by_label("Draft claim").is_none());
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    click(&mut h, "Single research");
    h.key_press(egui::Key::F5);
    settle(&mut h);
    assert!(h.state().model.solution.bookmarks.active.is_none());
    assert!(h.state().model.solution.workspace.is_none());
    click(&mut h, "Discard form edits");
    let restored = &h.state().model.solution;
    assert!(restored.bookmarks.active.is_some());
    assert!(restored.workspace.is_some());
    assert_eq!(restored.nav.current, selection);
    h.key_press(egui::Key::F5);
    settle(&mut h);
    assert_eq!(h.state().model.solution.nav.current, selection);
}

#[test]
fn unknown_pin_version_does_not_remove_other_preferences_or_grant_an_action() {
    let unknown = serde_json::json!({"version":999, "selector":"opaque"});
    let prefs = serde_json::json!({"bookmarks":[unknown],"recent":["start.json"],"pl":true});
    let mut s = Studio::default();
    s.restore(&prefs);
    assert!(!s.failed);
    assert!(s.prefs.pl);
    assert_eq!(s.prefs.recent, ["start.json"]);
    assert!(matches!(s.prefs.bookmarks[0], Slot::Unsupported(_)));
    assert_eq!(
        serde_json::to_value(&s.prefs).unwrap()["bookmarks"][0],
        unknown
    );
}
