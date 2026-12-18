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
    s.loaded_tasks(s.checks.path.clone(), store.tasks().unwrap());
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
