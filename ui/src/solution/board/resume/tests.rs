use super::*;
use crate::solution::board::decisions::tests::records;
use crate::solution::board::workbench::ClaimKey;
use crate::solution::look::status_bar;

fn seed() -> Workspace {
    load_seed(None)
}

fn load_seed(synapse: Option<&Path>) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for local in mapping.values_mut() {
        local.path = root.join(&local.path);
    }
    if let Some(synapse) = synapse {
        mapping.get_mut("synapse-data").unwrap().path = synapse.to_owned();
    }
    Workspace::load(
        std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

fn live_origin() -> OpenedFrom {
    OpenedFrom::Manifest {
        path: std::path::absolute(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../docs/examples/experiments/history.solution.json"),
        )
        .unwrap(),
        mapping: None,
    }
}

fn open_manifest(studio: &mut Studio, w: Workspace) -> Arc<SolutionView> {
    studio.resume_requested = true;
    studio.install_focus(Box::new(w), live_origin(), Comparison::Previous(None), None);
    studio.workspace.clone().unwrap()
}

#[test]
fn preferences_round_trip_resume_exact_finding_and_different_tree_selection() {
    let mut first = Studio::default();
    let w = open_manifest(&mut first, seed());
    let key = ClaimKey::new(&w.view.experiments["seed-grid"]);
    let page = Page::Finding(key, "F-057".into());
    let selected = TreeTarget::Study("synapse".into());
    let mut editor = Workbench::default();
    editor.reconcile(&w, &first.nav);
    editor.open(page.clone(), None);
    editor.segment.select(selected.clone());
    first.remember_workbench(&w, &editor);

    let mut restarted = Studio::default();
    restarted.restore(&first.saved_value());
    let w = open_manifest(&mut restarted, seed());
    let mut editor = Workbench::default();
    editor.reconcile(&w, &restarted.nav);
    restarted.resume_workbench(&w, &mut editor);
    assert_eq!(editor.segment.page(), Some(&page));
    assert_eq!(editor.segment.selection(), Some(&selected));
}

#[test]
fn changed_source_preserves_the_saved_scope_and_reports_it_unavailable() {
    let mut first = Studio::default();
    let w = open_manifest(&mut first, seed());
    let key = ClaimKey::new(&w.view.experiments["seed-grid"]);
    let mut editor = Workbench::default();
    editor.open(Page::Claim(key), None);
    first.remember_workbench(&w, &editor);
    let prefs = first.saved_value();

    let mut restarted = Studio::default();
    restarted.restore(&prefs);
    let mut changed = seed();
    changed
        .receipt
        .versions
        .get_mut("seed-data")
        .unwrap()
        .revision = "replacement".into();
    let w = open_manifest(&mut restarted, changed);
    let mut editor = Workbench::default();
    restarted.resume_workbench(&w, &mut editor);
    assert_eq!(editor.segment.page().map(Page::kind), Some(PageKind::Start));
    assert!(restarted.message.contains("unavailable revision"));
    restarted.remember_workbench(&w, &editor);
    assert_eq!(restarted.saved_value()["resume"], prefs["resume"]);

    let restored = open_manifest(&mut restarted, seed());
    editor.reconcile(&restored, &restarted.nav);
    restarted.resume_workbench(&restored, &mut editor);
    assert_eq!(editor.segment.page().map(Page::kind), Some(PageKind::Claim));
}

#[test]
fn restarted_window_opens_the_saved_card_and_start_links_back_to_it() {
    use crate::{solution::testkit, PulseApp};
    use egui_kittest::{kittest::Queryable, Harness};

    let temp = tempfile::tempdir().unwrap();
    let synapse = temp.path().join("synapse");
    std::fs::create_dir(&synapse).unwrap();
    for file in ["expected.json", "manifest.json", "synapse.csv"] {
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../fixtures/synapse")
                .join(file),
            synapse.join(file),
        )
        .unwrap();
    }
    let mut first = Studio::default();
    let w = open_manifest(&mut first, load_seed(Some(&synapse)));
    let key = ClaimKey::new(&w.view.experiments["seed-grid"]);
    let mut editor = Workbench::default();
    editor.open(Page::Claim(key.clone()), None);
    editor.segment.select(TreeTarget::Claim(key));
    first.remember_workbench(&w, &editor);
    let receipt_file = temp.path().join("confirmed.json");
    w.save(&receipt_file, false).unwrap();
    first.prefs.visits.insert(
        first.opened_from.visit_key(&w.manifest),
        Visit::from_snapshot(receipt_file.to_str().unwrap().into(), &w).unwrap(),
    );
    let state = temp.path().join("window.json");
    let mut previous_app = PulseApp::with_state(None, Some(state.clone()));
    first.active = true;
    previous_app.model.solution = first;
    previous_app.save_now();
    std::fs::write(synapse.join("expected.json"), "{}\n").unwrap();

    let app = PulseApp::with_state(None, Some(state.clone()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 960.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    testkit::settle(&mut h);
    let foot = h.ctx.content_rect().bottom() - status_bar::height();
    // The status line says it too; the page says it once.
    let on_page = h
        .query_all_by_label("Claim C-017, version 2")
        .filter(|node| node.rect().center().y < foot);
    assert_eq!(on_page.count(), 1);
    h.get_by_label("Claim · SEED");
    let studio = &mut h.state_mut().model.solution;
    let start = Page::Workspace(PageKind::Start, studio.nav.current.clone());
    studio.workbench.open(start, None);
    h.run();
    h.get_by_label("Since confirmed visit");
    h.get_by_label("Changed sources and affected projects · 1 / 1");
    testkit::click(&mut h, "synapse-data · Changed files · 1");
    h.get_by_label("expected.json");
    testkit::click(&mut h, "Continue where you left off · C-017@2");
    let foot = h.ctx.content_rect().bottom() - status_bar::height();
    let on_page = h
        .query_all_by_label("Claim C-017, version 2")
        .filter(|node| node.rect().center().y < foot);
    assert_eq!(on_page.count(), 1);
    let git = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    assert!(
        !PulseApp::with_state(Some(git), Some(state))
            .model
            .solution
            .active
    );
}

#[test]
fn receipt_preview_keeps_the_last_live_launch() {
    let mut studio = Studio {
        active: true,
        ..Default::default()
    };
    open_manifest(&mut studio, seed());
    let live = studio.saved_value()["last_live"].clone();
    assert!(!live.is_null());
    studio.install_focus(
        Box::new(seed()),
        OpenedFrom::Receipt(PathBuf::from("some-receipt.json")),
        Comparison::Previous(None),
        None,
    );
    assert_eq!(studio.saved_value()["last_live"], live);
    studio.active = false;
    assert!(studio.saved_value()["last_live"].is_null());
}

#[test]
fn retained_compare_resumes_and_rejects_replaced_or_missing_receipts() {
    const DOC: &str = "lab-01/latency/papers/claims/C-0013.md";

    fn finish(studio: &mut Studio) {
        let ctx = egui::Context::default();
        for _ in 0..400 {
            studio.poll(&ctx);
            if studio.pending.is_none() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("comparison worker did not finish");
    }

    let temp = tempfile::tempdir().unwrap();
    let archive = temp.path().join("archive.json");
    let mut first = Studio::default();
    let w = open_manifest(&mut first, crate::solution::testkit::workspace());
    w.save(&archive, true).unwrap();
    first.nav.apply(&w, Navigate::Document(DOC.into())).unwrap();
    first.compare_archive(&w, archive.display().to_string());
    finish(&mut first);
    let location = first.nav.current.clone();
    let page = Page::Workspace(PageKind::Compare, location.clone());
    let mut wb = Workbench::default();
    wb.open(page.clone(), None);
    wb.remember_comparison(&location, first.comparison.as_ref().unwrap());
    first.remember_workbench(&w, &wb);
    let prefs = first.saved_value();

    let start = || {
        let mut restarted = Studio::default();
        restarted.restore(&prefs);
        let w = open_manifest(&mut restarted, crate::solution::testkit::workspace());
        let mut wb = Workbench::default();
        restarted.resume_workbench(&w, &mut wb);
        restarted.workbench = wb;
        restarted
    };
    let mut reopened = start();
    assert!(reopened.pending.is_some());
    assert_eq!(reopened.workbench.segment.page(), Some(&page));
    finish(&mut reopened);
    assert!(reopened
        .comparison
        .as_ref()
        .is_some_and(|c| c.matches(&location)));
    assert_eq!(reopened.workbench.segment.page(), Some(&page));

    let mut switched = start();
    switched.workbench.open(
        Page::Workspace(PageKind::Help, switched.nav.current.clone()),
        None,
    );
    finish(&mut switched);
    assert!(switched.comparison.is_none());
    assert_eq!(
        switched.workbench.segment.page().map(Page::kind),
        Some(PageKind::Help)
    );

    let mut altered = Receipt::read(&archive).unwrap();
    altered.selected = Some(DOC.into());
    std::fs::write(&archive, serde_json::to_vec(&altered).unwrap()).unwrap();
    assert_eq!(Receipt::read(&archive).unwrap().session, altered.session);
    let mut reopened = start();
    finish(&mut reopened);
    assert!(reopened.comparison.is_none());
    assert!(reopened.message.contains("archive changed"));
    assert_eq!(
        reopened.workbench.segment.page().map(Page::kind),
        Some(PageKind::Start)
    );

    std::fs::remove_file(archive).unwrap();
    let mut reopened = start();
    finish(&mut reopened);
    assert!(reopened.comparison.is_none());
    assert_eq!(
        reopened.workbench.segment.page().map(Page::kind),
        Some(PageKind::Start)
    );
}

#[test]
fn start_shows_the_first_steps_of_help_and_links_to_the_help_page() {
    use crate::{solution::testkit, PulseApp};
    use egui_kittest::{kittest::Queryable, Harness};

    let temp = tempfile::tempdir().unwrap();
    let state = temp.path().join("window.json");
    let mut first = Studio::default();
    open_manifest(&mut first, seed());
    first.active = true;
    let mut previous_app = PulseApp::with_state(None, Some(state.clone()));
    previous_app.model.solution = first;
    previous_app.save_now();

    let app = PulseApp::with_state(None, Some(state));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 960.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    testkit::settle(&mut h);
    let studio = &mut h.state_mut().model.solution;
    let start = Page::Workspace(PageKind::Start, studio.nav.current.clone());
    studio.workbench.open(start, None);
    h.run();
    // The list of the parts of the page names the card too.
    assert!(h.query_all_by_label("First steps").next().is_some());
    for (question, answer) in super::super::help_page::first_steps(Lang(false)) {
        h.get_by_label(question);
        h.get_by_label(answer);
    }
    h.get_by_label("Open help").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(
        h.state()
            .model
            .solution
            .workbench
            .segment
            .page()
            .map(Page::kind),
        Some(PageKind::Help)
    );
    assert!(h
        .query_all_by_label("What do these words mean?")
        .next()
        .is_some());
}

/// The lab as the window meets it: with what is saved for it, else its first view.
fn first_frame(studio: &mut Studio, w: Workspace) -> (Arc<SolutionView>, Workbench) {
    let w = open_manifest(studio, w);
    let mut editor = Workbench::default();
    editor.reconcile(&w, &studio.nav);
    studio.resume_workbench(&w, &mut editor);
    (w, editor)
}

fn kinds(editor: &Workbench) -> Vec<PageKind> {
    editor.tabs.iter().map(Page::kind).collect()
}

/// The page of one experiment's rule; its title names the experiment.
fn formula(w: &SolutionView, experiment: &str) -> Page {
    Page::Workspace(
        PageKind::Formula,
        Location {
            node: w.view.experiments[experiment].node.clone(),
            experiment: Some(ExperimentFocus {
                id: experiment.into(),
                ..Default::default()
            }),
            ..Default::default()
        },
    )
}

#[test]
fn start_stays_after_reopening() {
    let mut first = Studio::default();
    let (w, mut editor) = first_frame(&mut first, seed());
    let key = ClaimKey::new(&w.view.experiments["seed-grid"]);
    let page = Page::Finding(key, "F-057".into());
    editor.open(page.clone(), None);
    first.remember_workbench(&w, &editor);

    let mut restarted = Studio::default();
    restarted.restore(&first.saved_value());
    let (_, editor) = first_frame(&mut restarted, seed());
    assert_eq!(kinds(&editor), [PageKind::Start, PageKind::Finding]);
    assert_eq!(editor.segment.page(), Some(&page));
}

#[test]
fn a_lab_without_experiments_opens_start_only() {
    let mut studio = Studio::default();
    let (_, editor) = first_frame(&mut studio, records());
    assert_eq!(kinds(&editor), [PageKind::Start]);
    assert_eq!(editor.segment.page().map(Page::kind), Some(PageKind::Start));
    assert!(!editor.segment.can_step(false));
}

#[test]
fn continue_offers_the_claim_tab() {
    let mut studio = Studio::default();
    let (w, mut editor) = first_frame(&mut studio, seed());
    let claim = editor.segment.page().cloned().unwrap();
    assert_eq!(claim.kind(), PageKind::Claim);
    // Moving to another project empties the history of pages; the tabs stay.
    studio
        .nav
        .apply(&w, Navigate::Node("synapse".into()))
        .unwrap();
    editor.reconcile(&w, &studio.nav);
    let start = Page::Workspace(PageKind::Start, studio.nav.current.clone());
    editor.open(start, None);
    assert_eq!(editor.resumable_page(&w, &studio.nav.current), Some(claim));
}

/// The window after a restart that keeps what `studio` saved, with the Start tab in front.
fn restarted_on_start(
    temp: &Path,
    mut studio: Studio,
) -> egui_kittest::Harness<'static, crate::PulseApp> {
    use crate::{solution::testkit, PulseApp};

    let state = temp.join("window.json");
    let mut previous_app = PulseApp::with_state(None, Some(state.clone()));
    studio.active = true;
    previous_app.model.solution = studio;
    previous_app.save_now();
    let app = PulseApp::with_state(None, Some(state));
    let mut h = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1440., 960.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    testkit::settle(&mut h);
    testkit::click(&mut h, "Tab · Start");
    h
}

#[test]
fn start_lists_the_pages_opened_newest_first() {
    use egui_kittest::kittest::Queryable;

    let mut studio = Studio::default();
    let (w, mut editor) = first_frame(&mut studio, seed());
    let grid = formula(&w, "seed-grid");
    let budget = formula(&w, "synapse-budget");
    for page in [&grid, &budget, &grid] {
        editor.open(page.clone(), None);
        studio.remember_workbench(&w, &editor);
    }
    assert_eq!(studio.recent_pages(&w), [grid, budget]);

    let temp = tempfile::tempdir().unwrap();
    let h = restarted_on_start(temp.path(), studio);
    // "Recent" lies under "Where you left off", which names the last page too; one link each there.
    let top = |label: &'static str| {
        let head = h
            .query_all_by_label("Recent")
            .map(|node| node.rect().top())
            .fold(0.0, f32::max);
        let links: Vec<_> = h
            .query_all_by_role_and_label(egui::accesskit::Role::Link, label)
            .map(|node| node.rect().top())
            .filter(|top| *top > head)
            .collect();
        assert_eq!(links.len(), 1, "{label}");
        links[0]
    };
    assert!(top("Formula · seed-grid") < top("Formula · synapse-budget"));
}

#[test]
fn the_recent_list_survives_a_restart_and_a_click_opens_the_page() {
    use crate::solution::testkit;
    use egui_kittest::kittest::Queryable;

    let mut studio = Studio::default();
    let (w, mut editor) = first_frame(&mut studio, seed());
    let grid = formula(&w, "seed-grid");
    for page in [grid.clone(), formula(&w, "synapse-budget")] {
        editor.open(page, None);
        studio.remember_workbench(&w, &editor);
    }

    let temp = tempfile::tempdir().unwrap();
    let mut h = restarted_on_start(temp.path(), studio);
    // The lowest of the links with this name is the one in "Recent".
    h.query_all_by_role_and_label(egui::accesskit::Role::Link, "Formula · seed-grid")
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap()
        .click();
    testkit::settle(&mut h);
    assert_eq!(
        h.state().model.solution.workbench.segment.page(),
        Some(&grid)
    );
    h.get_by_label("Δ = 100 × (observed / exp(s) − 1)");
}

#[test]
fn a_lab_never_opened_says_nothing_is_recorded() {
    use egui_kittest::kittest::Queryable;

    let mut studio = Studio::default();
    open_manifest(&mut studio, seed());
    let temp = tempfile::tempdir().unwrap();
    let h = restarted_on_start(temp.path(), studio);
    h.get_by_label("No page you opened yourself yet");
}

#[test]
fn a_page_whose_source_changed_is_not_listed() {
    let mut first = Studio::default();
    let (w, mut editor) = first_frame(&mut first, seed());
    let grid = formula(&w, "seed-grid");
    let budget = formula(&w, "synapse-budget");
    for page in [&grid, &budget] {
        editor.open(page.clone(), None);
        first.remember_workbench(&w, &editor);
    }

    let mut restarted = Studio::default();
    restarted.restore(&first.saved_value());
    let mut changed = seed();
    changed
        .receipt
        .versions
        .get_mut("seed-data")
        .unwrap()
        .revision = "replacement".into();
    let w = open_manifest(&mut restarted, changed);
    assert_eq!(restarted.recent_pages(&w), std::slice::from_ref(&budget));
    // The entry is not thrown away: with the source back the page is listed again.
    let w = open_manifest(&mut restarted, seed());
    assert_eq!(restarted.recent_pages(&w), [budget, grid]);
}

#[test]
fn a_page_the_window_opens_by_itself_is_not_listed_as_recent() {
    let mut studio = Studio::default();
    let (w, mut editor) = first_frame(&mut studio, seed());
    let claim = editor.segment.page().cloned().unwrap();
    studio.remember_workbench(&w, &editor);
    assert!(studio.recent_pages(&w).is_empty());

    let grid = formula(&w, "seed-grid");
    editor.open(grid.clone(), None);
    studio.remember_workbench(&w, &editor);
    assert_eq!(studio.recent_pages(&w), std::slice::from_ref(&grid));
    editor.open(claim.clone(), None);
    studio.remember_workbench(&w, &editor);
    assert_eq!(studio.recent_pages(&w), [claim, grid]);
}

#[test]
fn the_recent_list_keeps_the_eight_pages_opened_last() {
    use egui_kittest::kittest::Queryable;

    let mut studio = Studio::default();
    let (w, mut editor) = first_frame(&mut studio, seed());
    let claim = |id: &str| Page::Claim(ClaimKey::new(&w.view.experiments[id]));
    let at = |kind, node: &str| {
        Page::Workspace(
            kind,
            Location {
                node: node.into(),
                ..Default::default()
            },
        )
    };
    let entry = w.manifest.entry.clone();
    let mut pages = vec![
        formula(&w, "seed-grid"),
        formula(&w, "synapse-budget"),
        claim("seed-grid"),
        claim("synapse-budget"),
        at(PageKind::Lab, &entry),
        at(PageKind::Help, &entry),
        at(PageKind::Framework, &entry),
        at(PageKind::Project, "seed"),
        at(PageKind::Project, "synapse"),
    ];
    for page in &pages {
        editor.open(page.clone(), None);
        studio.remember_workbench(&w, &editor);
    }
    pages.remove(0);
    pages.reverse();
    assert_eq!(studio.recent_pages(&w), pages);

    let temp = tempfile::tempdir().unwrap();
    let h = restarted_on_start(temp.path(), studio);
    let link = |label: &'static str| h.query_by_role_and_label(egui::accesskit::Role::Link, label);
    assert!(link("Formula · synapse-budget").is_some());
    assert!(link("Formula · seed-grid").is_none());
}

#[test]
fn a_page_opened_in_another_lab_is_not_listed_here() {
    let other = || {
        let mut lab = seed();
        lab.manifest.solution_id = "another-solution".into();
        lab
    };
    let mut studio = Studio::default();
    let (w, mut editor) = first_frame(&mut studio, other());
    // Both labs read the same files, so only the lab tells the two entries apart.
    let there = formula(&w, "synapse-budget");
    editor.open(there.clone(), None);
    studio.remember_workbench(&w, &editor);

    let (w, mut editor) = first_frame(&mut studio, seed());
    assert!(studio.recent_pages(&w).is_empty());
    let here = formula(&w, "seed-grid");
    editor.open(here.clone(), None);
    studio.remember_workbench(&w, &editor);
    assert_eq!(studio.recent_pages(&w), [here]);

    let w = open_manifest(&mut studio, other());
    assert_eq!(studio.recent_pages(&w), [there]);
}

#[test]
fn start_shows_recent_between_where_you_left_off_and_first_steps() {
    use egui_kittest::kittest::{NodeT, Queryable};

    let mut studio = Studio::default();
    open_manifest(&mut studio, seed());
    let temp = tempfile::tempdir().unwrap();
    let h = restarted_on_start(temp.path(), studio);
    // "On this page" names the heads too, further left; the head of a card is the text on the page.
    let head = |title: &'static str| {
        h.query_all_by_label(title)
            .filter(|node| node.accesskit_node().role() == egui::accesskit::Role::Label)
            .map(|node| node.rect())
            .max_by(|a, b| a.left().total_cmp(&b.left()))
            .unwrap_or_else(|| panic!("no head {title}"))
    };
    let left_off = head("Where you left off");
    let recent = head("Recent");
    let first_steps = head("First steps");
    assert_eq!(left_off.left(), recent.left());
    assert_eq!(recent.left(), first_steps.left());
    assert!(left_off.top() < recent.top());
    assert!(recent.top() < first_steps.top());
}
