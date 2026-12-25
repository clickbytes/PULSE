use super::*;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::verification::Action;
use pulse::{
    solution::{staleness::Sources, Mapping, Workspace},
    verification::{FrozenSample, Outcome, VerificationStore},
};
use std::{fs, path::Path};

const EN: Lang = Lang(false);
const HISTORY: &str = "docs/examples/experiments/history.solution.json";

fn load(folder: &str, manifest: impl FnOnce(String) -> String, without: &[&str]) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let folder = root.join(folder);
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(folder.parent().unwrap().join("local.json")).unwrap())
            .unwrap();
    for name in without {
        mapping.remove(*name);
    }
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(manifest(fs::read_to_string(folder).unwrap()), &mapping).unwrap()
}

fn everything(w: &Workspace) -> BTreeSet<String> {
    w.manifest
        .nodes
        .iter()
        .map(|node| node.id.clone())
        .collect()
}

fn read(w: &Workspace, tasks: Option<&[Task]>, scope: &BTreeSet<String>) -> Vec<Row> {
    let staleness = tasks.map(|tasks| {
        Staleness::project(&Sources {
            current: w,
            prior: None,
            tasks,
            journal: None,
        })
        .unwrap()
    });
    collect(w, tasks, scope, staleness.as_ref())
}

fn view<'a>(rows: &'a [Row], experiment: &str, view: &str) -> &'a Row {
    rows.iter()
        .find(|row| {
            row.local.is_none() && row.group == experiment && row.view.as_deref() == Some(view)
        })
        .unwrap()
}

fn of_task<'a>(rows: &'a [Row], id: &str) -> &'a Row {
    rows.iter()
        .find(|row| row.local.as_ref().is_some_and(|local| local.task == id))
        .unwrap()
}

fn focus(page: &Page) -> &ExperimentFocus {
    match page {
        Page::Workspace(PageKind::Data, location) => location.experiment.as_ref().unwrap(),
        other => panic!("not a measurement page: {other:?}"),
    }
}

fn run_ids(row: &Row) -> Vec<&str> {
    row.runs.iter().map(|(id, _)| id.as_str()).collect()
}

fn queue(store: &mut VerificationStore, id: &str, target: FrozenSample) -> (String, String) {
    let action = Action::Queue {
        target: Box::new(target),
        requested_by: "Requester".into(),
    };
    match store.execute(id, &action).unwrap() {
        Outcome::Queued { task, attempt } => (task, attempt),
        other => panic!("not queued: {other:?}"),
    }
}

fn run(store: &mut VerificationStore, id: &str, (task, attempt): &(String, String)) {
    let action = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    store.execute(id, &action).unwrap();
}

fn propose(store: &mut VerificationStore, id: &str, (task, attempt): &(String, String)) -> String {
    let action = Action::Propose {
        task: task.clone(),
        attempt: attempt.clone(),
        author: "Author".into(),
    };
    match store.execute(id, &action).unwrap() {
        Outcome::Proposed { finding } => finding.id,
        other => panic!("not proposed: {other:?}"),
    }
}

fn assess(store: &mut VerificationStore, id: &str, ids: &(String, String), decision: Decision) {
    let finding = propose(store, &format!("propose-{id}"), ids);
    let (task, attempt) = ids.clone();
    let action = Action::Assess {
        task,
        attempt,
        finding,
        decision,
        reviewer: "Reviewer".into(),
        reason: "checked the sample".into(),
        record: Default::default(),
    };
    store.execute(id, &action).unwrap();
}

#[test]
fn coarse_and_fine_views_state_coverage_worst_point_and_run() {
    let w = load(HISTORY, |text| text, &[]);
    let rows = read(&w, None, &everything(&w));
    assert!(rows.iter().all(|row| row.local.is_none() && !row.outdated));

    let coarse = view(&rows, "seed-grid", "coarse");
    assert_eq!(coarse.status, Status::Within);
    assert_eq!(
        (coarse.checked, coarse.total, coarse.over),
        (9, Some(17), 0)
    );
    assert!((coarse.value.unwrap().abs() - 0.16).abs() < 0.01);
    assert_eq!(coarse.coverage(EN), "checked at 9 of 17 points");
    assert!(coarse
        .result(EN)
        .starts_with("no checked point over the limit"));
    assert_eq!(
        coarse.limit_text(EN).unwrap(),
        "compare with exp(s) · limit: difference at most 0.2 % either way"
    );
    assert_eq!(run_ids(coarse), ["RUN-031"]);

    let fine = view(&rows, "seed-grid", "fine");
    assert_eq!(fine.status, Status::Over);
    assert_eq!((fine.checked, fine.total, fine.over), (17, Some(17), 1));
    assert_eq!(fine.sample.as_deref(), Some("S013"));
    assert!((fine.value.unwrap().abs() - 0.34).abs() < 0.01);
    let point = focus(fine.open.as_ref().unwrap());
    assert_eq!(point.view, "fine");
    assert_eq!(point.sample.as_deref(), Some("S013"));
    assert_eq!(point.rank, Some(13));
    assert_eq!(run_ids(fine), ["RUN-041"]);

    let budget = view(&rows, "synapse-budget", "all");
    assert_eq!(budget.status, Status::Over);
    assert_eq!((budget.checked, budget.total, budget.over), (3, None, 1));
    assert_eq!(budget.sample.as_deref(), Some("S002"));
    assert_eq!(budget.value, Some(4.));
    assert!(budget.runs.is_empty());
}

#[test]
fn unloaded_experiment_cannot_be_calculated_and_scope_filters_rows() {
    let w = load(HISTORY, |text| text, &["synapse-data"]);
    let rows = read(&w, None, &everything(&w));
    let missing = rows
        .iter()
        .find(|row| row.group == "synapse-budget")
        .unwrap();
    assert_eq!(missing.status, Status::Unavailable);
    assert!(missing.problem.is_some() && missing.open.is_none());

    let seed = read(&w, None, &["seed".to_string()].into());
    assert!(!seed.is_empty() && seed.iter().all(|row| row.node == "seed"));
}

#[test]
fn every_task_stage_has_its_own_state() {
    let w = load(HISTORY, |text| text, &[]);
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.db")).unwrap();
    let pin = |experiment: &str, view: &str, sample: &str| {
        FrozenSample::from_experiment(&w, experiment, view, sample).unwrap()
    };

    let queued = queue(&mut store, "queued", pin("seed-grid", "fine", "S013"));
    let ran = queue(&mut store, "ran", pin("synapse-budget", "all", "S002"));
    run(&mut store, "run-ran", &ran);
    let proposed = queue(&mut store, "proposed", pin("seed-grid", "fine", "S013"));
    run(&mut store, "run-proposed", &proposed);
    propose(&mut store, "propose-proposed", &proposed);
    let accepted = queue(&mut store, "accepted", pin("seed-grid", "coarse", "S000"));
    run(&mut store, "run-accepted", &accepted);
    assess(&mut store, "accepted-by", &accepted, Decision::Accept);
    let rejected = queue(&mut store, "rejected", pin("seed-grid", "fine", "S013"));
    run(&mut store, "run-rejected", &rejected);
    assess(&mut store, "rejected-by", &rejected, Decision::Dismiss);

    let tasks = store.tasks().unwrap();
    let rows = read(&w, Some(&tasks), &everything(&w));
    assert_eq!(rows.iter().filter(|row| row.local.is_some()).count(), 5);

    let row = of_task(&rows, &queued.0);
    assert_eq!(row.status, Status::NotRun);
    assert_eq!((row.checked, row.total, row.value), (0, Some(17), None));
    assert_eq!(row.result(EN), "No result yet");
    assert_eq!(focus(row.open.as_ref().unwrap()).rank, Some(13));
    assert_eq!(run_ids(row), ["RUN-041"]);

    let row = of_task(&rows, &ran.0);
    assert_eq!(row.status, Status::Over);
    assert_eq!(row.local.as_ref().unwrap().stage, Stage::Ran);
    assert_eq!(row.coverage(EN), "points checked: 1 · 3 points in the file");

    let row = of_task(&rows, &proposed.0);
    assert_eq!(row.status, Status::Over);
    assert!(row.waiting());
    assert!(row.result(EN).ends_with("over the limit"));

    let row = of_task(&rows, &accepted.0);
    assert_eq!(row.status, Status::Within);
    assert!(row.source(EN).ends_with("finding accepted by Reviewer"));

    let row = of_task(&rows, &rejected.0);
    assert_eq!(row.status, Status::Over);
    assert!(row.source(EN).ends_with("finding rejected by Reviewer"));
}

#[test]
fn record_sample_without_a_value_cannot_be_calculated() {
    let w = load(
        "docs/examples/solution/research.solution.json",
        |text| text,
        &[],
    );
    let record = "lab-01/latency/papers/claims/C-0013.md";
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.db")).unwrap();
    let missing = queue(
        &mut store,
        "missing",
        FrozenSample::from_workspace(&w, record, "A-03").unwrap(),
    );
    run(&mut store, "run-missing", &missing);

    let tasks = store.tasks().unwrap();
    let rows = read(&w, Some(&tasks), &everything(&w));
    let row = of_task(&rows, &missing.0);
    assert_eq!(row.status, Status::Unavailable);
    assert_eq!((row.checked, row.total, row.value), (0, None, None));
    assert_eq!(row.file_points, Some(4));
    assert!(matches!(
        &row.open,
        Some(Page::Workspace(PageKind::Data, location))
            if location.document.as_deref() == Some(record)
                && location.sample.as_deref() == Some("A-03")
    ));
}

#[test]
fn task_with_other_pinned_inputs_is_out_of_date_and_not_linked() {
    let w = load(HISTORY, |text| text, &[]);
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.db")).unwrap();
    let old = queue(
        &mut store,
        "old",
        FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap(),
    );
    let tasks = store.tasks().unwrap();

    let changed = load(
        HISTORY,
        |text| text.replace("SEED + SYNAPSE", "SEED and SYNAPSE"),
        &[],
    );
    let rows = read(&changed, Some(&tasks), &everything(&changed));
    let row = of_task(&rows, &old.0);
    assert!(row.outdated);
    assert_eq!(row.status, Status::NotRun);
    assert!(row.open.is_none() && row.runs.is_empty());
}

#[test]
fn an_out_of_date_check_is_counted_only_as_that() {
    let rows = [
        Row {
            status: Status::Within,
            outdated: true,
            ..Row::default()
        },
        Row {
            status: Status::Over,
            ..Row::default()
        },
    ];
    assert_eq!(
        tally(EN, rows.iter()),
        "1 × Over the limit · 1 × Out of date"
    );
}

/// The checked point of the fine view over its limit, queued and run.
fn run_over_point(w: &Workspace, store: &mut VerificationStore, id: &str) {
    let target = FrozenSample::from_experiment(w, "seed-grid", "fine", "S013").unwrap();
    let ids = queue(store, id, target);
    run(store, &format!("run-{id}"), &ids);
}

fn renamed() -> Workspace {
    let rename = |text: String| text.replace("SEED + SYNAPSE", "SEED and SYNAPSE");
    load(HISTORY, rename, &[])
}

#[test]
fn an_out_of_date_check_is_not_counted_as_within_or_over() {
    let w = load(HISTORY, |text| text, &[]);
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.db")).unwrap();
    run_over_point(&w, &mut store, "old");
    let tasks = store.tasks().unwrap();

    let files = read(&w, None, &everything(&w));
    let before = read(&w, Some(&tasks), &everything(&w));
    let changed = renamed();
    let after = read(&changed, Some(&tasks), &everything(&changed));
    assert_eq!(over_now(&before), over_now(&files) + 1);
    assert_eq!(over_now(&after), over_now(&files));
    assert_eq!(
        counted_words(EN, &after),
        format!("{}, 1 out of date", counted_words(EN, &files))
    );
}

#[test]
fn the_checks_badge_counts_what_its_panel_lists_over_the_limit() {
    use crate::solution::{board::problems::Made, testkit};
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("checks.db");
    let mut store = VerificationStore::open(&file).unwrap();
    let w = load(HISTORY, |text| text, &[]);
    run_over_point(&w, &mut store, "old");
    let changed = renamed();
    run_over_point(&changed, &mut store, "current");
    let tasks = store.tasks().unwrap();
    let files = read(&changed, None, &everything(&changed));

    let mut app = crate::PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(changed), false);
    studio.checks.path = file.display().to_string();
    studio.loaded_tasks(studio.checks.path.clone(), tasks);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(20)
        .build_ui_state(|ui, app: &mut crate::PulseApp| app.draw(ui), app);
    testkit::settle(&mut h);
    testkit::click(&mut h, "Panel tab · Check results");

    // The panel: the files, then one local check that counts and one that is out of date.
    h.get_by_label_contains(&format!(
        "Recomputed from the files: {} · Local check database: 1 × Over the limit · 1 × Out of date",
        tally(EN, files.iter())
    ));
    let badge = h.ctx.data(|data| {
        data.get_temp::<((Made, BTreeSet<String>), std::sync::Arc<usize>)>(egui::Id::unique(
            "checks-over-count",
        ))
    });
    assert_eq!(*badge.unwrap().1, over_now(&files) + 1);
}

#[test]
fn a_proposed_finding_keeps_its_result_and_is_counted_over_the_limit() {
    let w = load(HISTORY, |text| text, &[]);
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.db")).unwrap();
    let target = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
    let proposed = queue(&mut store, "proposed", target);
    run(&mut store, "run-proposed", &proposed);
    propose(&mut store, "propose-proposed", &proposed);

    let tasks = store.tasks().unwrap();
    let rows = read(&w, Some(&tasks), &everything(&w));
    let row = of_task(&rows, &proposed.0);
    assert_eq!((row.status, row.waiting()), (Status::Over, true));
    assert_eq!(
        tally(EN, [row].into_iter()),
        "1 × Over the limit · of these waiting for your decision: 1"
    );
}

#[test]
fn without_a_declared_grid_the_rows_of_the_file_are_not_a_total() {
    let w = load(HISTORY, |text| text, &[]);
    let rows = read(&w, None, &everything(&w));
    let budget = view(&rows, "synapse-budget", "all");
    assert_eq!((budget.total, budget.file_points), (None, Some(3)));
    assert_eq!(
        budget.coverage(EN),
        "points checked: 3 · 3 points in the file"
    );
    let fine = view(&rows, "seed-grid", "fine");
    assert_eq!(fine.coverage(EN), "checked at 17 of 17 points");
}

#[test]
fn focus_stays_on_its_row_when_the_queue_is_reordered() {
    let rows = ["first", "second"].map(|group| Row {
        group: group.into(),
        ..Row::default()
    });
    let mut h = Harness::builder().build_ui_state(
        move |ui, reversed: &mut bool| {
            let mut order: Vec<&Row> = rows.iter().collect();
            if *reversed {
                order.reverse();
            }
            for row in order {
                row_scope(ui, Panel::Results, row, |ui| {
                    let _ = ui.button(row.group.as_str());
                });
            }
        },
        false,
    );
    h.get_by_label("second").focus();
    h.run();
    *h.state_mut() = true;
    h.run();
    h.run();
    assert!(h.get_by_label("second").is_focused());
}

#[test]
fn rows_that_share_a_run_name_their_links_apart() {
    let w = load(HISTORY, |text| text, &[]);
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.db")).unwrap();
    let pin = || FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
    let first = queue(&mut store, "first", pin());
    let second = queue(&mut store, "second", pin());

    let tasks = store.tasks().unwrap();
    let rows = read(&w, Some(&tasks), &everything(&w));
    let labels: BTreeSet<String> = [
        view(&rows, "seed-grid", "fine"),
        of_task(&rows, &first.0),
        of_task(&rows, &second.0),
    ]
    .map(|row| row.run_label(EN, "RUN-041"))
    .into();
    assert_eq!(labels.len(), 3, "{labels:?}");
}

#[test]
fn a_check_the_projection_does_not_list_is_current() {
    let w = load(HISTORY, |text| text, &[]);
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.db")).unwrap();
    let target = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
    let old = queue(&mut store, "old", target);
    let tasks = store.tasks().unwrap();

    let changed = load(
        HISTORY,
        |text| text.replace("SEED + SYNAPSE", "SEED and SYNAPSE"),
        &[],
    );
    let nothing_listed = Staleness::default();
    let rows = collect(
        &changed,
        Some(&tasks),
        &everything(&changed),
        Some(&nothing_listed),
    );
    let row = of_task(&rows, &old.0);
    assert!(!row.outdated && row.open.is_some());
}

/// The demo window without a check database, so that no check has anything to do.
fn window() -> Harness<'static, crate::PulseApp> {
    let mut app = crate::PulseApp::new(None);
    app.model.solution.active = true;
    app.model
        .solution
        .install(Box::new(load(HISTORY, |text| text, &[])), false);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(20)
        .build_ui_state(|ui, app: &mut crate::PulseApp| app.draw(ui), app);
    crate::solution::testkit::settle(&mut h);
    h
}

/// Enter on the one control with this in its name; it works on a line that is scrolled out too.
fn enter(h: &mut Harness<'_, crate::PulseApp>, name: &str) {
    h.get_by_label_contains(name).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    crate::solution::testkit::settle(h);
}

const FINE: &str = "View fine · each point against the limit · Over the limit · seed-grid";
const BODY: &str = "Recomputed by PULSE from";

fn bodies(h: &Harness<'_, crate::PulseApp>) -> usize {
    h.query_all_by_label_contains(BODY).count()
}

fn chosen(h: &Harness<'_, crate::PulseApp>, name: &str) -> bool {
    use egui_kittest::kittest::NodeT;
    h.get_by_label(name).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

#[test]
fn the_left_panel_starts_with_one_line_per_check_and_nothing_under_them() {
    let w = load(HISTORY, |text| text, &[]);
    let mut h = window();
    crate::solution::testkit::click(&mut h, "Checks panel");
    for row in read(&w, None, &everything(&w)) {
        let name = format!(
            "{} · {} · {}",
            row.subject(EN),
            row.status.word(EN),
            row.group
        );
        assert_eq!(h.query_all_by_label(&name).count(), 1, "{name}");
    }
    assert_eq!(bodies(&h), 0);
}

#[test]
fn a_click_on_a_line_shows_what_is_under_it_and_a_second_one_folds_it() {
    let mut h = window();
    crate::solution::testkit::click(&mut h, "Checks panel");
    enter(&mut h, FINE);
    assert_eq!(bodies(&h), 1);
    assert!(chosen(&h, FINE));
    enter(&mut h, FINE);
    assert_eq!(bodies(&h), 0);
    assert!(!chosen(&h, FINE));
}

#[test]
fn folding_a_project_hides_its_checks_and_keeps_the_chosen_one() {
    let mut h = window();
    crate::solution::testkit::click(&mut h, "Checks panel");
    enter(&mut h, FINE);
    enter(&mut h, "Project SEED");
    assert!(h.query_by_label(FINE).is_none());
    assert_eq!(bodies(&h), 0);
    enter(&mut h, "Project SEED");
    assert!(chosen(&h, FINE));
    assert_eq!(bodies(&h), 1);
}

#[test]
fn check_results_are_lines_without_column_headings() {
    let w = load(HISTORY, |text| text, &[]);
    let mut h = window();
    crate::solution::testkit::click(&mut h, "Panel tab · Check results");
    assert!(h.query_by_label("What was checked").is_none());
    assert!(h.query_by_label("When").is_none());
    for row in read(&w, None, &everything(&w)) {
        let name = format!(
            "{} · {} · Recomputed at this read",
            row.subject(EN),
            row.status.word(EN)
        );
        assert_eq!(h.query_all_by_label_contains(&name).count(), 1, "{name}");
    }
    // The first line is picked; the coarse view is within its limit and stands further down.
    let coverage = "checked at 9 of 17 points";
    assert!(h.query_by_label(coverage).is_none());
    enter(
        &mut h,
        "View coarse · each point against the limit · Within the limit · Recomputed",
    );
    h.get_by_label(coverage);
}
