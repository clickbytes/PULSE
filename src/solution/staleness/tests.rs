use super::*;
use crate::{
    solution::{
        digest,
        relations::{EntityKind, EvidenceRole},
        timeline::ReviewChange,
        Local, Mapping, Provider,
    },
    verification::{Action, CheckResult, Decision, Outcome, VerificationStore},
};
use std::{fs, path::PathBuf};
use tempfile::TempDir;

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const REPLICATION: &str = "lab-01/replication/model/study/claims/C-0013.md";
const MEASUREMENT: &str = "measurements/series/a/latency.samples.json";
const SERIES: &str = "series/a/latency.samples.json";
const RAW: &str = include_str!("../../../docs/examples/solution/research.solution.json");
const MAP: &str = include_str!("../../../docs/examples/solution/local.json");
const EXPERIMENTS: &str = include_str!("../../../docs/examples/experiments/research.solution.json");

struct Lab {
    root: TempDir,
    map: Mapping,
}

impl Lab {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let mut map: Mapping = serde_json::from_str(MAP).unwrap();
        for (repository, path) in [
            ("papers", "claims/C-0013.md"),
            ("papers", "questions/Q-0001.md"),
            ("model", "study/claims/C-0013.md"),
            ("measurements", SERIES),
        ] {
            let target = root.path().join(repository).join(path);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::copy(map[repository].path.join(path), target).unwrap();
        }
        for (repository, local) in &mut map {
            local.path = root.path().join(repository);
        }
        Self { root, map }
    }

    fn load(&self) -> Workspace {
        Workspace::load(RAW.into(), &self.map).unwrap()
    }

    fn series(&self) -> PathBuf {
        self.root.path().join("measurements").join(SERIES)
    }

    fn add_unrelated_file(&self) {
        fs::write(self.series().with_file_name("note.txt"), "unrelated").unwrap();
    }

    fn change_sample(&self) {
        let text = fs::read_to_string(self.series()).unwrap();
        fs::write(self.series(), text.replace("18.4", "25.0")).unwrap();
    }

    fn store(&self) -> VerificationStore {
        VerificationStore::open(&self.root.path().join("checks.sqlite")).unwrap()
    }
}

fn accepted(
    store: &mut VerificationStore,
    workspace: &Workspace,
    id: &str,
    document: &str,
    sample: &str,
) -> String {
    let target = FrozenSample::from_workspace(workspace, document, sample).unwrap();
    let queue = Action::Queue {
        target: Box::new(target),
        requested_by: "analyst".into(),
    };
    let Outcome::Queued { task, attempt } = store.execute(id, &queue).unwrap() else {
        panic!("expected a queued task");
    };
    let run = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    store.execute(&format!("{id}-run"), &run).unwrap();
    let propose = Action::Propose {
        task: task.clone(),
        attempt: attempt.clone(),
        author: "analyst".into(),
    };
    let Outcome::Proposed { finding } = store.execute(&format!("{id}-propose"), &propose).unwrap()
    else {
        panic!("expected a finding");
    };
    let assess = Action::Assess {
        task: task.clone(),
        attempt,
        finding: finding.id,
        decision: Decision::Accept,
        reviewer: "reviewer".into(),
        reason: "checked the frozen sample".into(),
        record: Default::default(),
    };
    store.execute(&format!("{id}-assess"), &assess).unwrap();
    task
}

fn project(current: &Workspace, tasks: &[Task]) -> Staleness {
    Staleness::project(&Sources {
        current,
        prior: None,
        tasks,
        journal: None,
    })
    .unwrap()
}

/// One accepted A-02 check, then the files changed by `change`.
fn after(change: impl FnOnce(&mut Lab)) -> Staleness {
    let mut lab = Lab::new();
    let mut store = lab.store();
    accepted(&mut store, &lab.load(), "one", CLAIM, "A-02");
    change(&mut lab);
    project(&lab.load(), &store.tasks().unwrap())
}

fn only_input(report: &Staleness) -> &InputState {
    assert_eq!(report.affected.len(), 3, "{report:#?}");
    let first = &report.affected[0].inputs;
    assert_eq!(first.len(), 1, "{first:#?}");
    assert!(report.affected.iter().all(|item| &item.inputs == first));
    &first[0]
}

fn measurement_input() -> InputRef {
    InputRef::File {
        role: FileRole::Measurement,
        repository: "measurements".into(),
        path: SERIES.into(),
    }
}

#[test]
fn unchanged_inputs_affect_nothing() {
    assert!(after(|_| {}).affected.is_empty());
}

#[test]
fn changed_bytes_keep_the_recorded_answer_next_to_the_new_one() {
    let report = after(|lab| lab.change_sample());
    let state = only_input(&report);
    assert_eq!(state.input, measurement_input());
    let InputChange::Changed { before, after } = &state.change else {
        panic!("{state:#?}");
    };
    assert_ne!(before.hash, after.hash);
    assert_ne!(before.revision, after.revision);
    for item in &report.affected {
        assert_eq!(item.freshness, Freshness::Changed);
        assert_eq!(item.study.as_deref(), Some("latency"));
        assert_eq!(item.recorded.observation().unwrap().value, Some(18.4));
        let Recomputed::Computed { observation } = &item.recomputed else {
            panic!("{item:#?}");
        };
        assert_eq!(observation.value, Some(25.0));
        assert_eq!(observation.result, CheckResult::AboveThreshold);
        assert_eq!(item.answer_differs(), Some(true));
    }
    assert!(matches!(report.affected[0].subject, Subject::Check { .. }));
    assert!(matches!(
        report.affected[1].subject,
        Subject::Finding { .. }
    ));
    let Recorded::Assessment { assessment, .. } = &report.affected[2].recorded else {
        panic!("{report:#?}");
    };
    assert_eq!(assessment.decision, Decision::Accept);
    assert_eq!(assessment.reason, "checked the frozen sample");
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(
        json["affected"][0]["inputs"][0]["change"]["state"],
        "changed"
    );
}

#[test]
fn a_moved_revision_with_equal_bytes_is_not_a_change() {
    let report = after(|lab| lab.add_unrelated_file());
    let state = only_input(&report);
    let InputChange::SameBytes { before, after } = &state.change else {
        panic!("{state:#?}");
    };
    assert_eq!(before.hash, after.hash);
    assert_ne!(before.revision, after.revision);
    assert_eq!(report.affected[0].freshness, Freshness::SameBytes);
    assert_eq!(report.affected[0].answer_differs(), Some(false));
}

#[test]
fn a_removed_file_and_an_unmapped_folder_are_missing_inputs() {
    let removed = after(|lab| {
        lab.add_unrelated_file();
        fs::remove_file(lab.series()).unwrap();
    });
    let unmapped = after(|lab| {
        lab.map.remove("measurements");
    });
    for (report, file_absent) in [(&removed, true), (&unmapped, false)] {
        let InputChange::Missing { before, absent } = &only_input(report).change else {
            panic!("{report:#?}");
        };
        assert!(before.hash.is_some());
        assert_eq!(*absent == Absent::FileAbsent, file_absent, "{absent:?}");
        assert!(matches!(
            report.affected[0].recomputed,
            Recomputed::Unavailable { .. }
        ));
        assert_eq!(report.affected[0].answer_differs(), None);
    }
}

#[test]
fn a_renamed_study_changes_the_manifest_and_no_data() {
    let lab = Lab::new();
    let mut store = lab.store();
    accepted(&mut store, &lab.load(), "one", CLAIM, "A-02");
    let renamed = RAW.replace("Replikacja", "Second look");
    let current = Workspace::load(renamed, &lab.map).unwrap();
    let report = project(&current, &store.tasks().unwrap());
    let state = only_input(&report);
    assert_eq!(state.input, InputRef::SolutionManifest);
    assert_eq!(report.affected[0].answer_differs(), Some(false));
}

#[test]
fn journal_reviews_need_earlier_bytes_to_tell_a_move_from_a_change() {
    let lab = Lab::new();
    let before = lab.load();
    let endpoint = |kind, key| {
        before
            .relationships
            .endpoints(kind, key)
            .next()
            .unwrap()
            .clone()
    };
    let journal = ReviewJournal {
        lab_id: before.manifest.lab_id.clone(),
        solution_id: before.manifest.solution_id.clone(),
        events: vec![ReviewEvent {
            id: "review-1".into(),
            sequence: 1,
            occurred_at: 1,
            author: "analyst".into(),
            reviewer: "editor".into(),
            claim: endpoint(EntityKind::Document, CLAIM),
            change: ReviewChange::Record {
                role: EvidenceRole::Supports,
                basis: vec![endpoint(EntityKind::Measurement, MEASUREMENT)],
                reason: "observed".into(),
            },
        }],
    };
    let review = |current: &Workspace, prior: Option<&Receipt>, tasks: &[Task]| {
        Staleness::project(&Sources {
            current,
            prior,
            tasks,
            journal: Some((&journal, 1)),
        })
        .unwrap()
        .affected
        .into_iter()
        .find(|item| matches!(item.subject, Subject::Review { .. }))
    };
    assert_eq!(review(&before, None, &[]), None);

    let mut store = lab.store();
    accepted(&mut store, &before, "one", CLAIM, "A-02");
    let tasks = store.tasks().unwrap();
    lab.add_unrelated_file();
    let moved = lab.load();
    let untold = review(&moved, None, &[]).unwrap();
    assert!(matches!(
        &untold.inputs[..],
        [InputState {
            input: InputRef::Endpoint { basis: true, .. },
            change: InputChange::Unknown {
                unknown: Unknown::EarlierContentNotRecorded,
                ..
            },
        }]
    ));
    for told in [
        review(&moved, Some(&before.receipt), &[]),
        review(&moved, None, &tasks),
    ] {
        let told = told.unwrap();
        assert_eq!(told.freshness, Freshness::SameBytes);
        assert_eq!(told.recomputed, Recomputed::NotComputed);
    }

    lab.change_sample();
    let changed = review(&lab.load(), Some(&before.receipt), &[]).unwrap();
    assert_eq!(changed.freshness, Freshness::Changed);
}

#[test]
fn findings_on_the_same_point_or_file_are_listed_together() {
    let lab = Lab::new();
    let workspace = lab.load();
    let mut store = lab.store();
    let first = accepted(&mut store, &workspace, "one", CLAIM, "A-02");
    let second = accepted(&mut store, &workspace, "two", REPLICATION, "A-02");
    let third = accepted(&mut store, &workspace, "three", CLAIM, "A-04");
    let shared = shared_inputs(&store.tasks().unwrap());
    let tasks = |wanted: fn(&SharedKey) -> bool| {
        let mut ids: Vec<_> = shared
            .iter()
            .filter(|group| wanted(&group.key))
            .flat_map(|group| group.findings.iter().map(|finding| finding.task.clone()))
            .collect();
        ids.sort();
        ids
    };
    assert_eq!(shared.len(), 2, "{shared:#?}");
    let mut point = vec![first.clone(), second.clone()];
    point.sort();
    assert_eq!(
        tasks(|key| matches!(key, SharedKey::Point { sample, .. } if sample == "A-02")),
        point
    );
    let mut file = vec![first, second, third];
    file.sort();
    assert_eq!(tasks(|key| matches!(key, SharedKey::Data { .. })), file);
}

/// Seed and SYNAPSE copies with one run check of point S013 and another of a SYNAPSE point.
#[test]
fn an_experiment_check_names_the_bundle_and_dataset_that_changed() {
    let root = tempfile::tempdir().unwrap();
    let mut map = Mapping::new();
    for name in ["seed", "synapse"] {
        let path = root.path().join(name);
        fs::create_dir_all(&path).unwrap();
        for file in [format!("{name}.csv"), "manifest.json".into()] {
            let source = PathBuf::from("fixtures").join(name).join(&file);
            fs::copy(source, path.join(file)).unwrap();
        }
        map.insert(
            format!("{name}-data"),
            Local {
                provider: Provider::Folder,
                path,
            },
        );
    }
    let load = || Workspace::load(EXPERIMENTS.into(), &map).unwrap();
    let workspace = load();
    let mut store = VerificationStore::open(&root.path().join("checks.sqlite")).unwrap();
    let target = FrozenSample::from_experiment(&workspace, "seed-grid", "fine", "S013").unwrap();
    let queue = Action::Queue {
        target: Box::new(target),
        requested_by: "analyst".into(),
    };
    store.execute("one", &queue).unwrap();

    let folder = root.path().join("seed");
    let csv = fs::read_to_string(folder.join("seed.csv"))
        .unwrap()
        .replace("1.0160212182758726", "1.0125");
    let mut bundle: serde_json::Value =
        serde_json::from_slice(&fs::read(folder.join("manifest.json")).unwrap()).unwrap();
    bundle["dataset"]["sha256"] = digest(csv.as_bytes()).into();
    bundle["dataset"]["revision"] = 2.into();
    fs::write(folder.join("seed.csv"), csv).unwrap();
    fs::write(folder.join("manifest.json"), bundle.to_string()).unwrap();

    let report = project(&load(), &store.tasks().unwrap());
    assert_eq!(report.affected.len(), 1, "{report:#?}");
    let item = &report.affected[0];
    assert_eq!(item.study.as_deref(), Some("seed"));
    assert_eq!(item.recorded.observation(), None);
    assert!(matches!(item.recomputed, Recomputed::Computed { .. }));
    let roles: Vec<_> = item
        .inputs
        .iter()
        .map(|state| match (&state.input, &state.change) {
            (InputRef::File { role, .. }, InputChange::Changed { .. }) => *role,
            _ => panic!("{state:#?}"),
        })
        .collect();
    assert_eq!(roles, [FileRole::RuleManifest, FileRole::Dataset]);
}
