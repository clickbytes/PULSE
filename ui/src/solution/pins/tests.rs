use super::*;
use crate::PulseApp;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::verification::{CheckResult, VerificationStore};
use std::time::Duration;

type Window = Harness<'static, PulseApp>;
fn wait(h: &mut Window) {
    for _ in 0..800 {
        h.step();
        if h.state().model.solution.pending.is_none() {
            h.run();
            let s = &h.state().model.solution;
            if s.pending.is_none() {
                assert!(!s.failed, "{}", s.message);
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("worker did not finish")
}
fn press(h: &mut Window, label: &str) {
    crate::solution::testkit::reveal(h, label);
    h.get_by_label(label).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    wait(h);
}
fn window(app: PulseApp) -> Window {
    let mut h = Harness::builder()
        .with_size(egui::vec2(740., 900.))
        .with_max_steps(60)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    wait(&mut h);
    h
}
fn replay(path: &Path) -> Window {
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.save_path = path.display().to_string();
    s.prefs.hidden.push(Widget::Measurements);
    s.load(true);
    window(app)
}
#[test]
fn filtered_experiment_has_no_queue_or_save_then_reopens_and_checks_original_input() {
    let temp = tempfile::tempdir().unwrap();
    let receipt = temp.path().join("pin.json");
    let db = temp.path().join("checks.db");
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
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(Box::new(w), false);
    s.save_path = receipt.display().to_string();
    s.keep = true;
    let mut h = window(app);
    press(&mut h, "fine · 17");
    press(&mut h, "First exceedance");
    press(&mut h, "coarse · 9");
    press(&mut h, "Checks");
    h.get_by_label("Absent from this view · S013");
    assert!(h.query_by_label("Queue sample check").is_none());
    press(&mut h, "Setup");
    h.get_by_label("Save new snapshot").click_accesskit();
    wait(&mut h);
    assert!(!receipt.exists());
    press(&mut h, "Research");
    press(&mut h, "Back");
    h.get_by_label("physics/seed/D-031@1#S013");
    press(&mut h, "Setup");
    press(&mut h, "Save new snapshot");
    let r = Receipt::read(&receipt).unwrap();
    let pin = r.experiment_selection.unwrap();
    assert_eq!(pin.sample, "S013");
    assert_eq!(pin.view, "fine");
    drop(h);
    let mut h = replay(&receipt);
    h.get_by_label("Historical snapshot");
    h.get_by_label("Over limit · +0.34 %");
    h.state_mut().model.solution.checks.path = db.display().to_string();
    press(&mut h, "Checks");
    h.query_all_by_role(egui::accesskit::Role::TextInput)
        .nth(1)
        .unwrap()
        .focus();
    h.run();
    h.event(egui::Event::Text("Reviewer".into()));
    h.run();
    press(&mut h, "Queue sample check");
    press(&mut h, "Run check");
    h.get_by_label("Absolute error exceeds limit");
    let store = VerificationStore::open_read_only(&db).unwrap();
    let task = store.tasks().unwrap().pop().unwrap();
    assert_eq!(task.target.experiment().unwrap().selection, pin);
    let observation = task.attempts[0].observation.as_ref().unwrap();
    assert_eq!(observation.result, CheckResult::AboveThreshold);
    assert_eq!(observation.method, Some(pin.method));
    assert!((observation.value.unwrap() - 0.34).abs() < 1e-8);
    press(&mut h, "Show pinned sample");
    h.get_by_label("physics/seed/D-031@1#S013");
}
