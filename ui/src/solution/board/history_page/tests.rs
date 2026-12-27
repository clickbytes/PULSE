use super::*;
use pulse::{
    command::ExperimentFocus,
    solution::{experiment::history::HistoryProjection, Mapping, Workspace},
    verification::{Assessment, Attempt, FrozenSample},
};
use std::path::Path;

fn demo() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

fn record(w: &Workspace) -> &AuthoredHistory {
    versions::declared(&w.view.experiments["seed-grid"]).unwrap()
}

fn index(axis: &Axis, step: &str) -> usize {
    axis.steps.iter().position(|row| row.id == step).unwrap()
}

fn at(axis: &Axis, step: &str) -> At {
    state(axis, index(axis, step)).unwrap()
}

fn findings(rows: &[Counted]) -> Vec<&str> {
    rows.iter()
        .map(|row| row.relation.finding.as_str())
        .collect()
}

/// A check of an earlier version of the claim, with its own wording.
fn earlier_check() -> Task {
    let mut w = demo();
    let claim = &mut w
        .view
        .experiments
        .get_mut("seed-grid")
        .unwrap()
        .evaluation
        .claim;
    claim.revision = 1;
    claim.text = "Sampled points stay close to exp(s).".into();
    Task {
        id: "earlier".into(),
        target: FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap(),
        attempts: Vec::new(),
    }
}

#[test]
fn steps_keep_the_order_and_the_changes_of_the_file() {
    let w = demo();
    let axis = axis(record(&w));
    let ids: Vec<_> = axis.steps.iter().map(|step| step.id.as_str()).collect();
    assert_eq!(
        ids,
        ["R-003", "R-005", "R-009", "R-014", "R-019", "R-023", "R-031", "R-041"]
    );
    let begins = &axis.steps[index(&axis, "R-023")].begins;
    assert_eq!(begins.len(), 1);
    assert_eq!(begins[0].revision, 2);
    let run = &axis.steps[index(&axis, "R-041")].runs[0];
    assert_eq!(
        (run.run.as_str(), run.finding.as_str()),
        ("RUN-041", "F-057")
    );
    assert_eq!(run.shared_with.as_deref(), Some("RUN-031"));
    assert_eq!(axis.tests.len(), 1);
    assert_eq!(axis.tests[0].target, "H-03");
}

#[test]
fn a_chosen_step_reads_nothing_listed_after_it() {
    let w = demo();
    let axis = axis(record(&w));
    let early = at(&axis, "R-009");
    assert_eq!(early.status, "Preliminary");
    assert!(early.version.is_none());
    assert!(early.supporting.is_empty() && early.disagreeing.is_empty());

    let first = at(&axis, "R-019").version.unwrap();
    assert_eq!((first.revision, first.since.as_str()), (1, "R-014"));
    assert_eq!(first.scope, "sampled points");

    let before_last = at(&axis, "R-031");
    assert_eq!(before_last.version.unwrap().revision, 2);
    assert_eq!(findings(&before_last.supporting), ["F-042"]);
    assert!(before_last.disagreeing.is_empty());

    let last = at(&axis, "R-041");
    assert_eq!(findings(&last.supporting), ["F-042"]);
    assert_eq!(findings(&last.disagreeing), ["F-057"]);
    assert!(state(&axis, axis.steps.len()).is_none());
}

#[test]
fn comparison_with_now_lists_only_what_came_later() {
    let w = demo();
    let axis = axis(record(&w));
    let delta = since_then(&axis, index(&axis, "R-031")).unwrap();
    assert_eq!(findings(&delta.added), ["F-057"]);
    assert!(delta.dropped.is_empty());
    assert_eq!(delta.later_steps, ["R-041"]);
    let now = since_then(&axis, index(&axis, "R-041")).unwrap();
    assert!(now.added.is_empty() && now.later_steps.is_empty());
}

#[test]
fn a_result_of_another_version_is_not_counted() {
    let mut w = demo();
    let experiment = w.view.experiments.get_mut("seed-grid").unwrap();
    let Some(HistoryProjection::Available(record)) = experiment.history.as_mut() else {
        panic!("demo history");
    };
    for relation in &mut record.relations {
        if relation.source == "F-042" {
            relation.target = "C-017@1".into();
        }
    }
    let axis = axis(record);
    let last = at(&axis, "R-041");
    assert!(last.supporting.is_empty());
    assert_eq!(last.elsewhere.len(), 1);
    assert_eq!(last.elsewhere[0].0, 1);
}

#[test]
fn earlier_wording_comes_only_from_a_saved_check() {
    let w = demo();
    let experiment = &w.view.experiments["seed-grid"];
    assert_eq!(
        wording(&w, experiment, &[], 2),
        std::slice::from_ref(&experiment.evaluation.claim.text)
    );
    assert!(wording(&w, experiment, &[], 1).is_empty());
    assert_eq!(
        wording(&w, experiment, &[earlier_check()], 1),
        ["Sampled points stay close to exp(s)."]
    );
}

#[test]
fn judgements_name_their_version_and_no_step() {
    let w = demo();
    let experiment = &w.view.experiments["seed-grid"];
    let mut task = earlier_check();
    assert!(judged(&w, experiment, std::slice::from_ref(&task)).is_empty());
    task.attempts.push(Attempt {
        id: "a1".into(),
        requested_by: "Ada".into(),
        observation: None,
        finding: None,
        assessment: Some(Assessment {
            id: "s1".into(),
            finding: "f1".into(),
            decision: Decision::Dismiss,
            reviewer: "Bo".into(),
            reason: "Wrong grid.".into(),
            record: Default::default(),
        }),
    });
    let rows = judged(&w, experiment, std::slice::from_ref(&task));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].revision, 1);
    assert_eq!(rows[0].decision, Decision::Dismiss);
}

#[test]
fn a_node_with_one_history_opens_it() {
    let w = demo();
    let mut loc = Location {
        node: "lab".into(),
        ..Default::default()
    };
    assert_eq!(here(&w, "lab").len(), 2);
    assert_eq!(subject(&w, &loc).unwrap().id, "seed-grid");
    loc.node = "synapse".into();
    assert!(subject(&w, &loc).is_none());
    loc.experiment = Some(ExperimentFocus {
        id: "synapse-budget".into(),
        ..Default::default()
    });
    assert_eq!(subject(&w, &loc).unwrap().id, "synapse-budget");
    loc.experiment = Some(ExperimentFocus {
        id: "gone".into(),
        ..Default::default()
    });
    assert!(subject(&w, &loc).is_none());
}

#[test]
fn the_header_and_the_journal_say_no_more_than_was_read() {
    let w = demo();
    let l = Lang(false);
    let experiment = &w.view.experiments["seed-grid"];
    let header = super::view::claim_now(l, experiment);
    assert!(header.starts_with("Version 2 · the text in the files now: "));
    assert!(header.ends_with(&experiment.evaluation.claim.text));
    assert!(super::view::earlier_hint(l).contains("are all listed"));
    let nothing = super::judgements::nothing_listed(l, true);
    assert!(nothing.contains("withdrawn entries are not searched"));
    assert!(super::judgements::nothing_listed(l, false).starts_with("No review journal is loaded"));
}

#[test]
fn a_claim_tests_its_hypothesis_and_is_not_tested_by_it() {
    let w = demo();
    let axis = axis(record(&w));
    let row = &axis.tests[0];
    assert!(view::without_step(Lang(false), row)
        .starts_with("Written down without a step: C-017@2 tests H-03 · "));
    assert!(view::without_step(Lang(true), row)
        .starts_with("Zapisane bez etapu: C-017@2 sprawdza H-03 · "));
}
