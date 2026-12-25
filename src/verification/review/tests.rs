use super::*;
use crate::{
    solution::{Mapping, Workspace},
    verification::{Action, Assessment, Decision, FrozenSample, Outcome, VerificationStore},
};
use tempfile::TempDir;

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const STORED: &str = r#"{"id":"assessment:a","finding":"finding:p","decision":"accept","reviewer":"reader","reason":"checked"}"#;

struct Open {
    _dir: TempDir,
    store: VerificationStore,
    task: String,
    attempt: String,
    finding: String,
}

/// A store with one proposed finding that nobody has assessed.
fn proposed() -> Open {
    let map: Mapping =
        serde_json::from_str(include_str!("../../../docs/examples/solution/local.json")).unwrap();
    let raw = include_str!("../../../docs/examples/solution/research.solution.json");
    let workspace = Workspace::load(raw.into(), &map).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&dir.path().join("checks.sqlite")).unwrap();
    let queue = Action::Queue {
        target: Box::new(FrozenSample::from_workspace(&workspace, CLAIM, "A-02").unwrap()),
        requested_by: "analyst".into(),
    };
    let Outcome::Queued { task, attempt } = store.execute("queue", &queue).unwrap() else {
        panic!("expected a queued task");
    };
    let run = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    store.execute("run", &run).unwrap();
    let propose = Action::Propose {
        task: task.clone(),
        attempt: attempt.clone(),
        author: "analyst".into(),
    };
    let Outcome::Proposed { finding } = store.execute("propose", &propose).unwrap() else {
        panic!("expected a finding");
    };
    Open {
        _dir: dir,
        store,
        task,
        attempt,
        finding: finding.id,
    }
}

impl Open {
    fn assess(&self, record: ReviewRecord) -> Action {
        Action::Assess {
            task: self.task.clone(),
            attempt: self.attempt.clone(),
            finding: self.finding.clone(),
            decision: Decision::Accept,
            reviewer: "reader".into(),
            reason: "checked".into(),
            record,
        }
    }

    fn assessment(&self) -> Option<Assessment> {
        self.store.task(&self.task).unwrap().unwrap().attempts[0]
            .assessment
            .clone()
    }

    fn version(&self) -> u32 {
        self.store
            .connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap()
    }
}

fn full() -> ReviewRecord {
    ReviewRecord {
        reviewed: Some([ReviewedMaterial::Analysis, ReviewedMaterial::RawData].into()),
        meaning: Some(SignatureMeaning::Reviewed),
        result: Some(ReviewResult::IssuesFound {
            issues: vec!["unit not written".into()],
        }),
    }
}

#[test]
fn a_record_saved_without_the_fields_reads_and_serialises_unchanged() {
    let read: Assessment = serde_json::from_str(STORED).unwrap();
    assert!(read.record.is_empty());
    assert_eq!(serde_json::to_string(&read).unwrap(), STORED);
    let action = Action::Assess {
        task: "t".into(),
        attempt: "a".into(),
        finding: "f".into(),
        decision: Decision::Dismiss,
        reviewer: "r".into(),
        reason: "why".into(),
        record: ReviewRecord::default(),
    };
    assert_eq!(
        serde_json::to_string(&action).unwrap(),
        r#"{"kind":"assess","task":"t","attempt":"a","finding":"f","decision":"dismiss","reviewer":"r","reason":"why"}"#
    );
}

#[test]
fn an_unknown_value_is_an_error_and_never_an_absent_field() {
    for field in [
        r#""meaning":"signed""#,
        r#""reviewed":["rumour"]"#,
        r#""result":{"kind":"fine"}"#,
    ] {
        let text = format!("{},{field}}}", &STORED[..STORED.len() - 1]);
        assert!(serde_json::from_str::<Assessment>(&text).is_err(), "{text}");
    }
}

#[test]
fn the_fields_round_trip_replay_and_mark_the_store() {
    let mut open = proposed();
    let action = open.assess(full());
    let outcome = open.store.execute("accept", &action).unwrap();
    assert_eq!(open.assessment().unwrap().record, full());
    assert_eq!(open.version(), STORE_VERSION);
    assert_eq!(open.store.execute("accept", &action).unwrap(), outcome);
}

#[test]
fn an_assessment_without_the_fields_leaves_the_store_version() {
    let mut open = proposed();
    let action = open.assess(ReviewRecord::default());
    open.store.execute("accept", &action).unwrap();
    assert!(open.assessment().unwrap().record.is_empty());
    assert_eq!(open.version(), 3);
}

#[test]
fn a_repeated_command_id_with_other_fields_is_refused() {
    for (first, second) in [
        (ReviewRecord::default(), full()),
        (full(), ReviewRecord::default()),
        (
            full(),
            ReviewRecord {
                meaning: Some(SignatureMeaning::Approved),
                ..full()
            },
        ),
    ] {
        let mut open = proposed();
        let action = open.assess(first.clone());
        open.store.execute("accept", &action).unwrap();
        let other = open.assess(second);
        let error = open.store.execute("accept", &other).unwrap_err();
        assert_eq!(error.0, "conflicting verification command ID");
        assert_eq!(open.assessment().unwrap().record, first);
    }
}

#[test]
fn empty_values_are_refused_and_nothing_is_recorded() {
    let mut open = proposed();
    for record in [
        ReviewRecord {
            reviewed: Some(Default::default()),
            ..Default::default()
        },
        ReviewRecord {
            result: Some(ReviewResult::IssuesFound { issues: Vec::new() }),
            ..Default::default()
        },
        ReviewRecord {
            result: Some(ReviewResult::IssuesFound {
                issues: vec![" ".into()],
            }),
            ..Default::default()
        },
    ] {
        let action = open.assess(record);
        assert!(open.store.execute("accept", &action).is_err());
    }
    assert_eq!(open.assessment(), None);
    assert_eq!(open.version(), 3);
}
