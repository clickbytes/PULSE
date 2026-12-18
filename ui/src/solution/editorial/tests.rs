use super::*;
use crate::{solution::testkit::*, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};

#[test]
fn editor_explicitly_links_corrects_withdraws_and_reopens_a_historical_sample() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("editor.sqlite");
    let w = workspace();
    let scope = EditorialScope::from_workspace(&w);
    let mut store = VerificationStore::open(&path).unwrap();
    seed_accepted_sample(&mut store, &w);
    let mut h = window(w, &path, &store);
    press(&mut h, "Preview link · attempt:q · A-02");
    h.get_by_label("Decision preview");
    h.get_by_label("Confirm claim link").click_accesskit();
    settle(&mut h);
    assert!(store
        .editorial_at(&scope, u64::MAX)
        .unwrap()
        .active
        .is_empty());
    click(&mut h, "Inconclusive");
    type_in(&mut h, 3, "One sample cannot establish a median.");
    press(&mut h, "Confirm claim link");
    let first = store.editorial_at(&scope, 1).unwrap();
    assert_eq!(first.active[0].role, EvidenceRole::Inconclusive);
    press(&mut h, "Review correction");
    click(&mut h, "Outside scope");
    type_in(&mut h, 3, "Earlier measurement interval.");
    press(&mut h, "Confirm correction");
    let second = store.editorial_at(&scope, 2).unwrap();
    assert_eq!(second.active[0].role, EvidenceRole::OutsideScope);
    assert_eq!(second.active[0].link, first.active[0].link);
    press(&mut h, "Review withdrawal");
    type_in(&mut h, 3, "Check the interval again.");
    press(&mut h, "Confirm withdrawal");
    let current = store.editorial_at(&scope, u64::MAX).unwrap();
    assert_eq!(current.events.len(), 3);
    assert!(current.active.is_empty());
    press(&mut h, "Preview link · attempt:q · A-02");
    type_in(&mut h, 2, "1");
    assert!(h.query_by_label("Confirm claim link").is_none());
    press(&mut h, "Load editorial history");
    h.get_by_label("Read-only history");
    assert!(h.query_by_label("Review correction").is_none());
    click(&mut h, "#1 · Inconclusive · Local editor");
    press(&mut h, "Open assessed sample");
    let s = &h.state().model.solution;
    assert!(!s.checks.shown);
    assert_eq!(s.nav.current.sample.as_deref(), Some("A-02"));
    assert_eq!(
        s.nav.current.document.as_deref(),
        Some("lab-01/latency/papers/claims/C-0013.md")
    );
}

fn window(w: Workspace, path: &Path, store: &VerificationStore) -> Harness<'static, PulseApp> {
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(Box::new(w), false);
    s.checks.path = path.display().to_string();
    s.loaded_store(
        s.checks.path.clone(),
        store.tasks().unwrap(),
        store.editorial_store_id().unwrap(),
    );
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_max_steps(60)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    click(&mut h, "Checks");
    type_in(&mut h, 1, "Local editor");
    click(&mut h, "Editorial decisions");
    press(&mut h, "Load editorial history");

    h
}
#[test]
fn signed_counterexample_is_editorial_only_after_confirmation_and_reopens_exact_sample() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("experiment.sqlite");
    let mut map: Mapping = serde_json::from_str(include_str!(
        "../../../../docs/examples/experiments/local.json"
    ))
    .unwrap();
    for entry in map.values_mut() {
        entry.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&entry.path);
    }
    let w = Workspace::load(
        include_str!("../../../../docs/examples/experiments/research.solution.json").into(),
        &map,
    )
    .unwrap();
    let scope = EditorialScope::from_workspace(&w);
    let mut store = VerificationStore::open(&path).unwrap();
    let target =
        pulse::verification::FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013")
            .unwrap();
    seed_target(&mut store, target);
    let mut h = window(w, &path, &store);
    press(&mut h, "Preview link · attempt:q · S013");
    h.get_by_label("seed-grid · C-017@2");
    click(&mut h, "Challenges");
    type_in(
        &mut h,
        3,
        "S013 exceeds the absolute threshold on the fine grid.",
    );
    assert!(store
        .editorial_at(&scope, u64::MAX)
        .unwrap()
        .active
        .is_empty());
    press(&mut h, "Confirm claim link");
    let page = store.editorial_at(&scope, u64::MAX).unwrap();
    assert_eq!(page.active[0].role, EvidenceRole::Challenges);
    assert!(matches!(
        page.active[0].claim,
        EditorialClaim::Experiment { .. }
    ));
    click(&mut h, "#1 · Challenges · Local editor");
    press(&mut h, "Open assessed sample");
    let selection = h
        .state()
        .model
        .solution
        .nav
        .current
        .experiment
        .as_ref()
        .unwrap();
    assert_eq!(selection.view, "fine");
    assert_eq!(selection.visible_sample(), Some("S013"));
}

#[test]
fn explicit_maximum_sequence_is_still_a_read_only_history() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("cut.sqlite");
    let w = workspace();
    let mut store = VerificationStore::open(&path).unwrap();
    seed_accepted_sample(&mut store, &w);
    let mut h = window(w, &path, &store);
    type_in(&mut h, 2, &u64::MAX.to_string());
    press(&mut h, "Load editorial history");
    h.get_by_label("Read-only history");
    assert!(h
        .query_by_label("Preview link · attempt:q · A-02")
        .is_none());
    assert_eq!(
        h.state().model.solution.editorial.through,
        u64::MAX.to_string()
    );
}

#[test]
fn replaced_database_cannot_receive_an_open_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("old.sqlite");
    let other = tmp.path().join("second.sqlite");
    let w = workspace();
    let scope = EditorialScope::from_workspace(&w);
    let mut store = VerificationStore::open(&path).unwrap();
    seed_accepted_sample(&mut store, &w);
    let mut second = VerificationStore::open(&other).unwrap();
    seed_accepted_sample(&mut second, &w);
    assert_ne!(
        store.editorial_store_id().unwrap(),
        second.editorial_store_id().unwrap()
    );
    drop(second);
    let mut h = window(w, &path, &store);
    drop(store);
    press(&mut h, "Preview link · attempt:q · A-02");
    click(&mut h, "Inconclusive");
    type_in(&mut h, 3, "Scope limited to one sample.");
    std::fs::rename(&path, tmp.path().join("previous.sqlite")).unwrap();
    std::fs::rename(&other, &path).unwrap();
    h.get_by_label("Confirm claim link").click_accesskit();
    for _ in 0..400 {
        h.step();
        if h.state().model.solution.failed {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let s = &h.state().model.solution;
    assert!(s.failed, "{}", s.message);
    for name in ["previous.sqlite", "old.sqlite"] {
        assert!(VerificationStore::open_read_only(&tmp.path().join(name))
            .unwrap()
            .editorial_at(&scope, u64::MAX)
            .unwrap()
            .events
            .is_empty());
    }
}

#[test]
fn same_target_and_attempt_with_a_different_assessment_cannot_supply_history_details() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("editor.sqlite");
    let w = workspace();
    let scope = EditorialScope::from_workspace(&w);
    let mut store = VerificationStore::open(&path).unwrap();
    seed_accepted_sample(&mut store, &w);
    let finding = store
        .editorial_candidate(&scope, "task:q", "attempt:q")
        .unwrap();
    store
        .execute_editorial(
            "link",
            &scope,
            Some(&w),
            &EditorialAction::Link {
                finding,
                role: EvidenceRole::Inconclusive,
                editor: "Editor".into(),
                reason: "A single point".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    let mut h = window(w, &path, &store);
    let mut records = store.tasks().unwrap();
    records[0].attempts[0].assessment.as_mut().unwrap().reason = "Unrelated approval".into();
    let s = &mut h.state_mut().model.solution;
    s.loaded_store(
        s.checks.path.clone(),
        records,
        store.editorial_store_id().unwrap(),
    );
    h.run();
    press(&mut h, "Load editorial history");
    click(&mut h, "#1 · Inconclusive · Editor");
    h.get_by_label("Reload matching tasks");
    assert!(h.query_by_label("Open assessed sample").is_none());
    h.get_by_label("Review correction").click_accesskit();
    settle(&mut h);
    assert!(h.query_by_label("Decision preview").is_none());
    press(&mut h, "Review withdrawal");
    assert!(h.query_by_label("Reviewer · Unrelated approval").is_none());
    h.get_by_label("Confirm withdrawal");
}

#[test]
fn compact_statement_is_unicode_safe_keyboard_reversible_and_scoped_by_row() {
    let text = format!("{} · end", "ź🧪".repeat(135));
    let full = text.clone();
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_max_steps(60)
        .with_accessibility_check(true)
        .build_ui(move |ui| {
            theme::apply(ui.ctx());
            for id in ["first", "second"] {
                ui.push_id(id, |ui| {
                    widgets::excerpt(
                        ui,
                        &text,
                        &format!("Expand {id}"),
                        &format!("Collapse {id}"),
                    )
                });
            }
        });
    assert!(h.query_by_label(&full).is_none());
    let short = format!("{}…", "ź🧪".repeat(120));
    assert_eq!(h.query_all_by_label(&short).count(), 2);
    h.get_by_label("Expand first").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label(&full);
    h.get_by_label("Expand second");
    h.get_by_label("Collapse first").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_by_label(&full).is_none());
}
