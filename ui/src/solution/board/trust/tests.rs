use super::*;
use pulse::{
    solution::{
        experiment::history::HistoryProjection,
        staleness::{Sources, Staleness},
        Mapping, Workspace,
    },
    verification::{Action, Decision, FrozenSample, Outcome, Task, VerificationStore},
};
use std::{fs, path::Path};

const EN: Lang = Lang(false);

fn demo(manifest: impl FnOnce(String) -> String) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let text = fs::read_to_string(examples.join("history.solution.json")).unwrap();
    Workspace::load(manifest(text), &mapping).unwrap()
}

fn seed(w: &Workspace) -> ClaimKey {
    ClaimKey::new(&w.view.experiments["seed-grid"])
}

fn point() -> Subject {
    Subject::Point {
        experiment: "seed-grid".into(),
        view: "fine".into(),
        sample: "S013".into(),
    }
}

fn of(answers: &[Answer], question: Question) -> &Answer {
    answers
        .iter()
        .find(|answer| answer.question == question)
        .unwrap()
}

/// One accepted local finding on S013.
fn assessed(w: &Workspace) -> Vec<Task> {
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.db")).unwrap();
    let target = FrozenSample::from_experiment(w, "seed-grid", "fine", "S013").unwrap();
    let queue = Action::Queue {
        target: Box::new(target),
        requested_by: "Requester".into(),
    };
    let Outcome::Queued { task, attempt } = store.execute("queue", &queue).unwrap() else {
        panic!("not queued");
    };
    let run = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    store.execute("run", &run).unwrap();
    let propose = Action::Propose {
        task: task.clone(),
        attempt: attempt.clone(),
        author: "Author".into(),
    };
    let Outcome::Proposed { finding } = store.execute("propose", &propose).unwrap() else {
        panic!("not proposed");
    };
    let assess = Action::Assess {
        task,
        attempt,
        finding: finding.id,
        decision: Decision::Accept,
        reviewer: "Reviewer".into(),
        reason: "checked".into(),
        record: Default::default(),
    };
    store.execute("assess", &assess).unwrap();
    store.tasks().unwrap()
}

#[test]
fn each_demo_subject_answers_from_the_files_only() {
    let w = demo(|text| text);
    // The demo describes no columns, so "what was measured" is nowhere answered, and "was
    // anything left out" is answered only where a view leaves rows out (S013 and F-042).
    for (subject, expected) in [
        (point(), 5),
        (Subject::Finding(seed(&w), "F-057".into()), 4),
        (Subject::Finding(seed(&w), "F-042".into()), 5),
        (Subject::Claim(seed(&w)), 4),
        (Subject::Dataset("seed-grid".into()), 3),
    ] {
        let answers = collect(&w, None, None, &subject, EN);
        assert_eq!(answers.len(), 12, "{subject:?}");
        assert_eq!(answered(&answers), expected, "{subject:?}");
        assert_eq!(of(&answers, Question::Repeats).state, State::NotRecorded);
        assert_eq!(of(&answers, Question::JudgedBy).state, State::NotRecorded);
    }
}

#[test]
fn the_point_states_its_value_the_rewritten_claim_and_the_shared_data() {
    let w = demo(|text| text);
    let answers = collect(&w, None, None, &point(), EN);
    let count = &of(&answers, Question::Count).value;
    assert!(count.contains("s = 0.0125") && count.ends_with("points in view fine: 17"));
    let decided = of(&answers, Question::Decided);
    assert_eq!(decided.state, State::Look);
    for step in ["R-009", "R-014", "R-019", "R-023"] {
        assert!(decided.value.contains(step), "{step}");
    }
    let size = &of(&answers, Question::Size).value;
    assert!(
        size.contains("over the limit 0.2%") && size.contains("uncertainty is not written down")
    );
    assert!(of(&answers, Question::LeftOut)
        .value
        .contains("is in view fine, not in coarse"));
    assert!(of(&answers, Question::Separate).value.contains("F-057"));
    assert!(of(&answers, Question::Identity)
        .value
        .contains("made-up test data"));
}

#[test]
fn a_selected_point_replaces_its_data_set_and_other_rows_ask_nothing() {
    let w = demo(|text| text);
    let focus = ExperimentFocus {
        id: "seed-grid".into(),
        view: "fine".into(),
        sample: Some("S013".into()),
        rank: Some(13),
    };
    let dataset = TreeTarget::Dataset("seed-grid".into());
    assert_eq!(subject(&w, &dataset, Some(&focus)), Some(point()));
    assert_eq!(
        subject(&w, &dataset, None),
        Some(Subject::Dataset("seed-grid".into()))
    );
    assert_eq!(subject(&w, &TreeTarget::Lab, Some(&focus)), None);
}

#[test]
fn judgement_and_currency_come_from_the_local_records() {
    let w = demo(|text| text);
    let tasks = assessed(&w);
    let changed = demo(|text| text.replace("SEED + SYNAPSE", "SEED and SYNAPSE"));
    let staleness = Staleness::project(&Sources {
        current: &changed,
        prior: None,
        tasks: &tasks,
        journal: None,
    })
    .unwrap();
    let answers = collect(&changed, Some(&tasks), Some(&staleness), &point(), EN);
    let judged = of(&answers, Question::JudgedBy);
    assert_eq!(judged.state, State::Answered);
    assert!(judged.value.starts_with("Reviewer:"));
    let current = of(&answers, Question::Current);
    assert_eq!(current.state, State::Look);
    assert!(current.value.contains("the lab description file changed"));
    assert!(!current.value.contains("the data file"));
}

#[test]
fn what_no_record_holds_is_not_answered() {
    let w = demo(|text| text);
    let ask = |subject: Subject| collect(&w, None, None, &subject, EN);
    let all = ask(Subject::Finding(seed(&w), "F-057".into()));
    let left = of(&all, Question::LeftOut);
    assert_eq!(left.state, State::NotRecorded);
    assert!(left.value.contains("17 of 17") && left.value.contains("not written down"));
    let coarse = ask(Subject::Finding(seed(&w), "F-042".into()));
    let left = of(&coarse, Question::LeftOut);
    assert_eq!(left.state, State::Look);
    assert!(left.value.contains("Rows outside view coarse: 8 of 17"));
    let identity = of(&coarse, Question::Identity);
    assert_eq!(identity.state, State::NotRecorded);
    assert!(identity.value.contains("D-031") && identity.value.contains("not written down"));
}

#[test]
fn a_described_data_file_says_what_was_measured() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let temp = tempfile::tempdir().unwrap();
    for entry in fs::read_dir(root.join("fixtures/seed")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), temp.path().join(entry.file_name())).unwrap();
    }
    let descriptor = serde_json::json!({
        "pulse": "data-v1", "name": "seed", "title": "Exponential samples",
        "path": "seed.csv", "format": "csv",
        "schema": {"fields": [
            {"name": "id", "type": "string"},
            {"name": "s", "type": "number", "title": "Argument"},
            {"name": "observed", "type": "number", "title": "Computed value"},
            {"name": "grid", "type": "string"}
        ], "missingValues": [""]}
    });
    fs::write(
        temp.path().join("seed.csv.data.json"),
        descriptor.to_string(),
    )
    .unwrap();
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for (repository, entry) in &mut mapping {
        entry.path = if repository == "seed-data" {
            temp.path().to_owned()
        } else {
            root.join(&entry.path)
        };
    }
    let text = fs::read_to_string(examples.join("history.solution.json")).unwrap();
    let w = Workspace::load(text, &mapping).unwrap();
    let answers = collect(&w, None, None, &point(), EN);
    let identity = of(&answers, Question::Identity);
    assert_eq!(identity.state, State::Answered, "{}", identity.value);
    assert!(identity.value.contains("observed: Computed value"));
}

#[test]
fn without_a_result_step_the_order_is_not_written_down() {
    let mut w = demo(|text| text);
    let experiment = w.view.experiments.get_mut("seed-grid").unwrap();
    let Some(HistoryProjection::Available(record)) = &mut experiment.history else {
        panic!("no history");
    };
    record
        .milestones
        .retain(|step| !matches!(step.status.as_str(), "Supported" | "Contested"));
    let answers = collect(&w, None, None, &point(), EN);
    let decided = of(&answers, Question::Decided);
    assert_eq!(decided.state, State::NotRecorded);
    assert!(decided.value.contains("no result step"));
}

#[test]
fn the_data_file_is_searched_in_every_history() {
    let w = demo(|text| {
        let mut solution: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut study = solution["nodes"][1].clone();
        study["id"] = "replication".into();
        solution["nodes"].as_array_mut().unwrap().push(study);
        let children = solution["nodes"][0]["children"].as_array_mut().unwrap();
        children.push("replication".into());
        let mut experiment = solution["experiments"][0].clone();
        experiment["id"] = "replicated-grid".into();
        experiment["node"] = "replication".into();
        solution["experiments"]
            .as_array_mut()
            .unwrap()
            .push(experiment);
        solution.to_string()
    });
    let answers = collect(&w, None, None, &point(), EN);
    let separate = &of(&answers, Question::Separate).value;
    assert!(
        separate.contains("F-057, F-057 (replicated-grid)"),
        "{separate}"
    );
}

#[test]
fn a_step_before_the_results_that_sets_nothing_does_not_count() {
    let mut w = demo(|text| text);
    let decided = |w: &Workspace| {
        of(&collect(w, None, None, &point(), EN), Question::Decided)
            .value
            .clone()
    };
    let unset = "No step before it is written as setting the rule or the range.";
    assert!(!decided(&w).contains(unset));
    let experiment = w.view.experiments.get_mut("seed-grid").unwrap();
    let Some(HistoryProjection::Available(record)) = &mut experiment.history else {
        panic!("no history");
    };
    record.milestones.retain(|step| step.status != "Formalized");
    assert!(decided(&w).contains(unset));
}
