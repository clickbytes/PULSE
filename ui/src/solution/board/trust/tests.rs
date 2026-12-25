use super::*;
use pulse::{
    solution::{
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
    };
    store.execute("assess", &assess).unwrap();
    store.tasks().unwrap()
}

#[test]
fn each_demo_subject_answers_from_the_files_only() {
    let w = demo(|text| text);
    for (subject, expected) in [
        (point(), 6),
        (Subject::Finding(seed(&w), "F-057".into()), 6),
        (Subject::Finding(seed(&w), "F-042".into()), 6),
        (Subject::Claim(seed(&w)), 6),
        (Subject::Dataset("seed-grid".into()), 5),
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
