use super::*;
use crate::PulseApp;
use egui_kittest::{kittest::Queryable, Harness};
use std::fs;

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const OTHER: &str = "lab-01/replication/model/study/claims/C-0013.md";

fn mounted() -> (Studio, Arc<SolutionView>) {
    let mut studio = Studio {
        active: true,
        ..Default::default()
    };
    studio.install(Box::new(crate::solution::testkit::workspace()), false);
    let workspace = studio.workspace.clone().unwrap();
    studio
        .nav
        .apply(
            &workspace,
            Navigate::DocumentSample {
                document: CLAIM.into(),
                sample: "A-02".into(),
            },
        )
        .unwrap();
    (studio, workspace)
}

fn finish(studio: &mut Studio) {
    let ctx = egui::Context::default();
    for _ in 0..400 {
        studio.poll(&ctx);
        if studio.pending.is_none() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("document comparison worker did not finish")
}

#[test]
fn setup_comparison_closes_hidden_desks_only_while_setup_is_visible() {
    let dir = tempfile::tempdir().unwrap();
    let (mut studio, workspace) = mounted();
    let receipt = dir.path().join("compared.json");
    workspace.save(&receipt, true).unwrap();
    let file = receipt.display().to_string();

    studio.inbox.open();
    studio.checks.shown = true;
    studio.drafts.shown = true;
    studio.drawer = true;
    studio.settings = true;
    studio.read_comparison(
        &workspace,
        file.clone(),
        CLAIM.into(),
        Some("A-02".into()),
        Entry::Setup,
        None,
    );
    finish(&mut studio);
    assert!(!studio.settings && !studio.inbox.shown && !studio.checks.shown);
    assert!(!studio.drafts.shown && !studio.drawer);
    assert!(studio
        .comparison
        .as_ref()
        .unwrap()
        .matches(&studio.nav.current));

    // Bookmark comparison uses the same Setup completion rule.
    let bookmark = || {
        let prior = Workspace::reopen(&receipt, &Mapping::default()).unwrap();
        let Outcome::DocumentDiff(panel) =
            ComparisonPanel::prepare(&workspace, prior, file.clone(), CLAIM, Some("A-02")).unwrap()
        else {
            panic!("expected bookmarked comparison")
        };
        panel
    };
    studio.settings = true;
    studio.startup.shown = true;
    studio.inbox.open();
    studio.compared_document(bookmark(), &egui::Context::default());
    assert!(studio.settings && studio.startup.shown && studio.inbox.shown);

    studio.startup.shown = false;
    studio.compared_document(bookmark(), &egui::Context::default());
    assert!(!studio.settings && !studio.inbox.shown);
    assert!(studio
        .comparison
        .as_ref()
        .unwrap()
        .matches(&studio.nav.current));
}

#[test]
fn callback_keeps_the_current_desk_and_only_arms_focus_for_the_exact_research_view() {
    let dir = tempfile::tempdir().unwrap();
    let (mut studio, workspace) = mounted();
    let receipt = dir.path().join("prior.json");
    workspace.save(&receipt, true).unwrap();
    let file = receipt.display().to_string();

    studio.compare_archive(&workspace, file.clone());
    studio.settings = true;
    finish(&mut studio);
    assert!(studio.settings);
    assert!(studio
        .comparison
        .as_ref()
        .unwrap()
        .focus_close
        .get()
        .is_none());

    studio.read_comparison(
        &workspace,
        file.clone(),
        CLAIM.into(),
        Some("A-02".into()),
        Entry::Setup,
        None,
    );
    studio.settings = false;
    studio.checks.shown = true;
    finish(&mut studio);
    assert!(studio.checks.shown);
    assert!(studio
        .comparison
        .as_ref()
        .unwrap()
        .focus_close
        .get()
        .is_none());

    studio.checks.shown = false;
    studio.compare_archive(&workspace, file.clone());
    studio
        .nav
        .apply(&workspace, Navigate::Sample("A-04".into()))
        .unwrap();
    finish(&mut studio);
    let panel = studio.comparison.as_ref().unwrap();
    assert!(!panel.matches(&studio.nav.current));
    assert!(panel.focus_close.get().is_none());

    studio
        .nav
        .apply(&workspace, Navigate::Sample("A-02".into()))
        .unwrap();
    studio.compare_archive(&workspace, file);
    finish(&mut studio);
    let panel = studio.comparison.as_ref().unwrap();
    assert!(panel.matches(&studio.nav.current));
    assert!(panel.focus_close.get().is_some());
}

#[test]
fn archive_action_requires_retention_and_does_not_borrow_local_sources() {
    let dir = tempfile::tempdir().unwrap();
    let (mut studio, workspace) = mounted();
    let receipt = dir.path().join("no-bytes.json");
    workspace.save(&receipt, false).unwrap();
    studio.compare_archive(&workspace, receipt.display().to_string());
    finish(&mut studio);
    assert!(!studio.failed && studio.message.is_empty());
    assert!(studio
        .comparison_actions
        .failure_reason()
        .unwrap()
        .contains("requires a retained receipt"));
    assert!(studio.comparison.is_none());

    studio.settings = true;
    studio.read_comparison(
        &workspace,
        receipt.display().to_string(),
        CLAIM.into(),
        None,
        Entry::Setup,
        None,
    );
    // The Setup command retains existing mapping behavior.
    finish(&mut studio);
    assert!(matches!(
        studio.comparison.as_ref().unwrap().diff.before.state,
        DocumentState::Present { .. }
    ));
    assert!(
        studio.settings,
        "a different sample selection keeps Setup visible"
    );
    studio.settings = false;

    let wrong = dir.path().join("wrong-scope.json");
    let mut manifest: serde_json::Value =
        serde_json::from_str(&workspace.receipt.manifest).unwrap();
    manifest["solutionId"] = serde_json::json!("another-solution");
    Workspace::load(manifest.to_string(), &workspace.mapping)
        .unwrap()
        .save(&wrong, true)
        .unwrap();
    studio.compare_archive(&workspace, wrong.display().to_string());
    finish(&mut studio);
    assert!(!studio.failed && studio.message.is_empty());
    assert!(studio
        .comparison_actions
        .failure_reason()
        .unwrap()
        .contains("different solution identity"));

    let damaged = dir.path().join("damaged.json");
    workspace.save(&damaged, true).unwrap();
    let hash = &workspace.receipt.versions["papers"].files["claims/C-0013.md"].hash;
    fs::remove_file(dir.path().join("damaged.json.files").join(hash)).unwrap();
    studio.compare_archive(&workspace, damaged.display().to_string());
    finish(&mut studio);
    assert!(matches!(
        studio.comparison.as_ref().unwrap().diff.before.state,
        DocumentState::Unavailable { .. }
    ));

    studio.nav.current.sample = Some("unknown".into());
    studio.compare_archive(&workspace, damaged.display().to_string());
    assert!(studio.pending.is_none());
}

#[test]
fn archive_error_leaves_other_desks_alone_and_drops_stale_selection_or_workspace() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("missing.json").display().to_string();
    let (mut studio, workspace) = mounted();
    studio.compare_archive(&workspace, file.clone());
    studio.checks.shown = true;
    finish(&mut studio);
    assert!(studio.checks.shown);
    assert!(!studio.failed && studio.message.is_empty());
    assert!(studio.comparison_actions.failure_reason().is_some());

    studio.comparison_actions = Default::default();
    studio.checks.shown = false;
    studio.compare_archive(&workspace, file.clone());
    studio
        .nav
        .apply(&workspace, Navigate::Sample("A-04".into()))
        .unwrap();
    finish(&mut studio);
    assert!(studio.comparison_actions.failure_reason().is_none());
    assert!(!studio.failed && studio.message.is_empty());

    let stale = ArchiveFailure {
        workspace: Arc::downgrade(&workspace),
        location: studio.nav.current.clone(),
        file,
        reason: Error("stale archive error".into()),
        resume: false,
    };
    studio.install(Box::new(crate::solution::testkit::workspace()), false);
    let remount = studio.workspace.clone().unwrap();
    studio
        .nav
        .apply(
            &remount,
            Navigate::DocumentSample {
                document: CLAIM.into(),
                sample: "A-04".into(),
            },
        )
        .unwrap();
    studio.archive_comparison_failed(stale, &egui::Context::default());
    assert!(studio.comparison_actions.failure_reason().is_none());
}

#[test]
fn comparing_snapshots_keeps_the_active_sample_and_never_appears_on_an_alias() {
    let dir = tempfile::tempdir().unwrap();
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/examples/solution");
    let mut map: Mapping =
        serde_json::from_slice(&fs::read(demo.join("local.json")).unwrap()).unwrap();
    for (name, local) in &mut map {
        local.path = dir.path().join(name)
    }
    for file in [
        "papers/claims/C-0013.md",
        "model/study/claims/C-0013.md",
        "measurements/series/a/latency.samples.json",
    ] {
        let path = dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(demo.join(file), path).unwrap();
    }
    let raw = fs::read_to_string(demo.join("research.solution.json")).unwrap();
    let snapshot = dir.path().join("previous.json");
    Workspace::load(raw.clone(), &map)
        .unwrap()
        .save(&snapshot, true)
        .unwrap();
    let series = dir
        .path()
        .join("measurements/series/a/latency.samples.json");
    fs::write(
        &series,
        fs::read_to_string(&series).unwrap().replace("18.4", "24.7"),
    )
    .unwrap();
    let text = dir.path().join("papers/claims/C-0013.md");
    fs::write(
        &text,
        fs::read_to_string(&text)
            .unwrap()
            .replace("status: proposed", "status: checked")
            .replace("20 ms.", "27 ms."),
    )
    .unwrap();
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(Box::new(Workspace::load(raw, &map).unwrap()), false);
    s.save_path = snapshot.display().to_string();
    let w = s.workspace.clone().unwrap();
    s.nav
        .apply(
            &w,
            Navigate::DocumentSample {
                document: CLAIM.into(),
                sample: "A-02".into(),
            },
        )
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(690., 950.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    h.run();
    crate::solution::testkit::reveal(&mut h, "Setup");
    h.get_by_label("Setup").click();
    h.run();
    h.get_by_label("Compare selected document").scroll_to_me();
    h.run();
    h.get_by_label("Compare selected document").click();
    h.run_steps(3);
    for _ in 0..800 {
        h.step();
        if h.state().model.solution.pending.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run();
    h.get_by_label("Document comparison");
    h.get_by_label("Compared snapshot session");
    h.get_by_label("Changed fields · 1");
    h.get_by_label("A-02 · Same measurement and unit");
    h.get_by_label("18.4 ms");
    h.get_by_label("24.7 ms");
    assert_eq!(
        h.state().model.solution.nav.current.sample.as_deref(),
        Some("A-02")
    );
    h.state_mut()
        .model
        .solution
        .nav
        .apply(&w, Navigate::Document(OTHER.into()))
        .unwrap();
    h.run();
    assert!(h.query_by_label("Document comparison").is_none());
    h.get_by_label("Back").click();
    h.run();
    h.get_by_label("Close comparison").click();
    h.run();
    assert!(h.query_by_label("Document comparison").is_none());
    assert_eq!(
        h.state().model.solution.nav.current.sample.as_deref(),
        Some("A-02")
    );
}
