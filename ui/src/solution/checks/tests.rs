use super::*;
use crate::PulseApp;
use egui_kittest::{kittest::Queryable, Harness};

#[test]
fn explicit_controls_keep_observation_and_editorial_decision_separate() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("checks.db");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut mapping: Mapping = serde_json::from_str(include_str!(
        "../../../../docs/examples/solution/local.json"
    ))
    .unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path)
    }
    let workspace = Workspace::load(
        include_str!("../../../../docs/examples/solution/research.solution.json").into(),
        &mapping,
    )
    .unwrap();
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(Box::new(workspace), false);
    let w = s.workspace.as_ref().unwrap();
    s.nav
        .apply(
            w,
            Navigate::Document("lab-01/latency/papers/claims/C-0013.md".into()),
        )
        .unwrap();
    s.nav.apply(w, Navigate::Sample("A-02".into())).unwrap();
    s.checks.path = db.display().to_string();
    s.checks.actor = "reviewer".into();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280., 1080.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    h.run();
    crate::solution::testkit::reveal(&mut h, "Checks");
    h.get_by_label("Checks").click();
    h.run();
    for label in [
        "Queue sample check",
        "Run check",
        "Propose finding",
        "Accept finding",
    ] {
        if label == "Accept finding" {
            let s = &mut h.state_mut().model.solution;
            let original_path = s.checks.path.clone();
            let rows = VerificationStore::open(&db).unwrap().tasks().unwrap();
            let task = &rows[0];
            let attempt = &task.attempts[0];
            let finding = attempt.finding.as_ref().unwrap();
            let note = || NoteKey::new(task, &attempt.id, &finding.id);
            s.checks.notes.insert(note(), "unsubmitted draft".into());
            s.checks.path = tmp.path().join("other.db").display().to_string();
            s.checks.sync_database();
            assert!(s.checks.notes.is_empty());
            assert!(s.checks.tasks.all().is_empty());
            s.checks.path.clone_from(&original_path);
            s.loaded_tasks(original_path, rows.clone());
            assert!(s.checks.notes.is_empty());
            s.checks.notes.insert(note(), "reviewed sample".into());
            h.run();
        }
        h.get_by_label(label).click();
        h.step();
        for _ in 0..400 {
            h.step();
            if h.state().model.solution.pending.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        h.run();
        assert!(
            !h.state().model.solution.failed,
            "{}",
            h.state().model.solution.message
        );
        let tasks = VerificationStore::open(&db).unwrap().tasks().unwrap();
        assert_eq!(tasks.len(), 1);
        let a = &tasks[0].attempts[0];
        assert_eq!(a.observation.is_some(), label != "Queue sample check");
        assert_eq!(
            a.finding.is_some(),
            matches!(label, "Propose finding" | "Accept finding")
        );
        assert_eq!(a.assessment.is_some(), label == "Accept finding");
    }
    h.get_by_label("Show pinned sample").click();
    h.run();
    assert_eq!(
        h.state().model.solution.nav.current.sample.as_deref(),
        Some("A-02")
    );
}
