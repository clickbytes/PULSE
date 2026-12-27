use super::{
    evidence::{collect, Change},
    view::journal_note,
    *,
};
use crate::solution::board::review_queue::tests::{accept, proposed, staleness, Lab};
use crate::{solution::testkit, PulseApp};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::verification::{FrozenSample, Task, VerificationStore};

const EN: Lang = Lang(false);

fn key(ids: &(String, String, String)) -> ReviewKey {
    ReviewKey {
        node: "seed".into(),
        task: ids.0.clone(),
        attempt: ids.1.clone(),
        finding: ids.2.clone(),
        sample: "S013".into(),
    }
}

fn complete() -> Form {
    Form {
        reviewed: [ReviewedMaterial::RawData, ReviewedMaterial::Analysis].into(),
        meaning: Some(SignatureMeaning::Reviewed),
        mistake: Some(false),
        reason: " read the row ".into(),
        ..Default::default()
    }
}

#[test]
fn nothing_is_chosen_and_no_button_acts_until_everything_is() {
    let ids = ("t".into(), "a".into(), "f".into());
    let form = Form::default();
    assert_eq!(form.missing(EN, "").len(), 5);
    assert!(form.record().is_empty());
    assert_eq!(form.saves(EN), None, "no sentence with gaps in it");
    let missing = form.missing(EN, "Ada");
    for part in [
        "what your signature means",
        "what you looked at",
        "whether you found a mistake",
    ] {
        assert!(missing.contains(&part), "{missing:?}");
    }
    let reason_only = Form {
        reason: "because".into(),
        ..Default::default()
    };
    for decision in [Decision::Accept, Decision::Dismiss] {
        assert!(reason_only.action(&key(&ids), "Ada", decision).is_none());
    }
    assert!(complete()
        .action(&key(&ids), " ", Decision::Accept)
        .is_none());
}

#[test]
fn the_saved_record_holds_what_the_sentence_says() {
    let ids = ("t".into(), "a".into(), "f".into());
    let form = complete();
    assert_eq!(
        form.saves(EN).as_deref().unwrap_or_default(),
        "Clicking a button saves: you checked the original data, the calculation, found no mistake, together with your reason, your name and your choice of button."
    );
    let Some(Action::Assess {
        reviewer,
        reason,
        record,
        ..
    }) = form.action(&key(&ids), " Ada ", Decision::Dismiss)
    else {
        panic!("expected an assessment");
    };
    assert_eq!(
        (reviewer.as_str(), reason.as_str()),
        ("Ada", "read the row")
    );
    assert_eq!(record.result, Some(ReviewResult::NoIssuesFound));
    let mistaken = Form {
        mistake: Some(true),
        ..form
    };
    assert_eq!(
        mistaken.record().result,
        Some(ReviewResult::IssuesFound {
            issues: vec!["read the row".into()]
        })
    );
}

#[test]
fn a_value_within_its_limit_is_not_said_to_speak_for_the_claim() {
    assert_eq!(
        button_word(EN, Decision::Accept, true),
        "Count this result against the claim"
    );
    assert_eq!(
        button_word(EN, Decision::Accept, false),
        "Count this result"
    );
}

#[test]
fn the_card_shows_the_row_the_history_file_and_the_check() {
    let lab = Lab::new();
    let w = lab.load();
    let mut store = lab.store();
    let ids = proposed(&mut store, &w);
    let tasks = store.tasks().unwrap();
    let stale = staleness(&w, &tasks);
    let card = collect(&w, &tasks, Some(&stale), &key(&ids), EN).unwrap();
    assert!(card.over && card.outdated.is_none() && card.judged.is_none());
    assert!(card.title.starts_with("Point S013: 0.34"), "{}", card.title);
    assert!(card
        .changes
        .iter()
        .any(|line| line.text.contains("are the same now")));
    assert!(card.declared.iter().any(|result| result.finding == "F-057"));
    assert_eq!(card.original.matches, Some(true));
    assert!(card.original.header.contains("17 rows"));
    let row = card.original.rows.iter().find(|row| row.here).unwrap();
    assert!(row.text.contains("measured 1.01602 "), "{}", row.text);
    assert!(row.exact.contains("1.0160212182758726"), "{}", row.exact);
    assert!(card.original.rows.iter().all(|row| row.page.is_some()));
    assert!(card
        .log
        .iter()
        .any(|entry| entry.text.starts_with("Step R-041")));
    let other = ReviewKey {
        finding: "finding:other".into(),
        ..key(&ids)
    };
    assert!(collect(&w, &tasks, Some(&stale), &other, EN).is_none());
}

#[test]
fn an_outdated_judgement_keeps_the_old_answer_next_to_the_new_one() {
    let lab = Lab::new();
    let mut store = lab.store();
    let ids = proposed(&mut store, &lab.load());
    accept(&mut store, &ids);
    lab.change_data();
    let w = lab.load();
    let tasks: Vec<Task> = store.tasks().unwrap();
    let stale = staleness(&w, &tasks);
    let card = collect(&w, &tasks, Some(&stale), &key(&ids), EN).unwrap();
    assert_eq!(
        card.outdated,
        Some(crate::solution::board::old_results::Cause::Data)
    );
    assert!(card.judged.is_some() && card.over);
    for (change, start) in [
        (Change::Removed, "When checked"),
        (Change::Added, "Calculated now"),
    ] {
        assert!(
            card.changes
                .iter()
                .any(|line| line.change == change && line.text.starts_with(start)),
            "{:?}",
            card.changes
        );
    }
    assert_eq!(card.original.matches, Some(false));
}

const COUNT: &str = "Count this result against the claim";
const FROZEN: &str = "measured 1.01602 ";

#[test]
fn after_the_data_changed_the_judgement_shows_and_stores_what_was_checked() {
    let lab = Lab::new();
    let ids = proposed(&mut lab.store(), &lab.load());
    lab.change_data();
    let w = lab.load();
    let database = lab.database();

    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(w), false);
    studio.checks.path = database.display().to_string();
    studio.loaded_tasks(database.display().to_string(), lab.store().tasks().unwrap());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 1400.))
        .with_max_steps(20)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    testkit::settle(&mut h);
    let actor = egui::Id::unique(crate::solution::board::review_queue::ACTOR);
    h.ctx
        .data_mut(|data| data.insert_temp(actor, "Ada".to_string()));
    h.state_mut()
        .model
        .solution
        .workbench
        .open(Page::Review(key(&ids)), None);
    h.run();

    // The saved inputs are on screen next to the choice of what was looked at.
    assert!(h.query_all_by_label_contains(FROZEN).next().is_some());
    testkit::click(&mut h, "Original data");
    h.get_by_label("Saved with the check");
    assert!(h.query_all_by_label_contains(FROZEN).count() >= 2);
    assert!(h
        .query_all_by_label_contains("measured 1.0125")
        .next()
        .is_some());

    testkit::click(&mut h, "the original data");
    testkit::click(&mut h, "I checked it");
    testkit::click(&mut h, "No mistake found");
    h.query_all_by_label("Why? (required)")
        .last()
        .unwrap()
        .focus();
    h.run();
    h.event(egui::Event::Text("read the saved row".into()));
    h.run();

    // While another action runs the button says so instead of dropping the click.
    let (_running, waiting) = std::sync::mpsc::channel();
    h.state_mut().model.solution.pending = Some(waiting);
    h.step();
    assert!(h.get_by_label(COUNT).accesskit_node().is_disabled());
    h.get_by_label("Wait: another action is still running.");
    h.state_mut().model.solution.pending = None;
    h.step();

    testkit::click(&mut h, COUNT);
    let tasks = VerificationStore::open(&database).unwrap().tasks().unwrap();
    let attempt = &tasks[0].attempts[0];
    let record = &attempt.assessment.as_ref().unwrap().record;
    assert!(record
        .reviewed
        .as_ref()
        .unwrap()
        .contains(&ReviewedMaterial::RawData));
    let value = attempt.observation.as_ref().unwrap().value.unwrap();
    assert!(value > 0.3, "the frozen point is the judged one: {value}");
}

#[test]
fn a_saved_point_is_not_shown_as_added() {
    let lab = Lab::new();
    let w = lab.load();
    let mut store = lab.store();
    let ids = proposed(&mut store, &w);
    let tasks = store.tasks().unwrap();
    let stale = staleness(&w, &tasks);
    let card = collect(&w, &tasks, Some(&stale), &key(&ids), EN).unwrap();
    let point = card
        .changes
        .iter()
        .find(|line| line.text.starts_with("Point S013"))
        .unwrap();
    assert_eq!(point.change, Change::Checked);
}

#[test]
fn a_study_that_did_not_load_is_not_said_to_have_removed_the_claim() {
    let lab = Lab::new();
    let mut store = lab.store();
    let ids = proposed(&mut store, &lab.load());
    lab.break_study();
    let w = lab.load();
    assert!(!w.view.experiments.contains_key("seed-grid"));
    let tasks = store.tasks().unwrap();
    let card = collect(&w, &tasks, None, &key(&ids), EN).unwrap();
    assert!(card
        .changes
        .iter()
        .any(|line| line.change == Change::Unknown && line.text.contains("is not loaded now")));
    assert!(card
        .changes
        .iter()
        .all(|line| line.change != Change::Removed));
    assert!(card.frozen.unwrap().contains(FROZEN));
    assert!(card.frozen_exact.contains("1.0160212182758726"));
}

#[test]
fn without_a_comparison_a_file_is_not_said_to_be_the_one_read() {
    let root = tempfile::tempdir().unwrap();
    let mut w = testkit::workspace();
    let mut store = VerificationStore::open(&root.path().join("checks.sqlite")).unwrap();
    let document = "lab-01/latency/papers/claims/C-0013.md";
    let target = FrozenSample::from_workspace(&w, document, "A-02").unwrap();
    testkit::seed_target(&mut store, target);
    let tasks = store.tasks().unwrap();
    let attempt = &tasks[0].attempts[0];
    let key = ReviewKey {
        node: w.view.documents[document].node.clone(),
        task: tasks[0].id.clone(),
        attempt: attempt.id.clone(),
        finding: attempt.finding.as_ref().unwrap().id.clone(),
        sample: "A-02".into(),
    };
    let card = collect(&w, &tasks, None, &key, EN).unwrap();
    assert_eq!(card.original.matches, None);
    assert!(card.original.rows.iter().any(|row| row.here));

    let series = w.view.documents[document].measurement.clone().unwrap();
    w.view
        .series
        .get_mut(&series)
        .unwrap()
        .samples
        .remove("A-02");
    let card = collect(&w, &tasks, None, &key, EN).unwrap();
    assert!(card.original.rows.is_empty());
    assert_eq!(
        card.original.problem.as_deref(),
        Some("Point A-02 is not in the current data.")
    );
    assert!(card.frozen.is_some());
}

#[test]
fn an_empty_journal_says_only_what_was_searched() {
    assert!(journal_note(EN, false).starts_with("No review journal is loaded"));
    assert!(journal_note(EN, true).contains("a document or study of this project"));
}
