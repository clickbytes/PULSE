use super::*;
use pulse::{
    solution::{staleness::Sources, Mapping, Workspace},
    verification::{Action, FrozenSample, Outcome, VerificationStore},
};
use std::{fs, path::Path};

fn demo() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

fn seed(w: &Workspace) -> ClaimKey {
    ClaimKey::new(&w.view.experiments["seed-grid"])
}

#[test]
fn coarse_and_fine_results_share_the_nine_coarse_points() {
    let w = demo();
    for (finding, other) in [("F-057", "F-042"), ("F-042", "F-057")] {
        let compared = compare(&w, None, &seed(&w), finding).unwrap();
        assert_eq!(compared.others.len(), 1);
        assert_eq!(compared.others[0].finding, other);
        assert_eq!(compared.others[0].shared, 9);
        assert!(compared.others[0].declared);
        assert!(compared.local.is_empty());
    }
    assert_eq!(
        sentence(Lang(false), 9),
        "These two results use the same data: 9 shared points; they do not confirm each other separately."
    );
    assert!(compare(&w, None, &seed(&w), "F-000").is_none());
}

#[test]
fn two_local_checks_on_one_point_are_not_separate() {
    let w = demo();
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.db")).unwrap();
    for name in ["first", "second"] {
        let target = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
        let queue = Action::Queue {
            target: Box::new(target),
            requested_by: "Requester".into(),
        };
        let Outcome::Queued { task, attempt } = store.execute(name, &queue).unwrap() else {
            panic!("not queued");
        };
        let run = Action::Run {
            task: task.clone(),
            attempt: attempt.clone(),
        };
        store.execute(&format!("run-{name}"), &run).unwrap();
        let propose = Action::Propose {
            task,
            attempt,
            author: "Author".into(),
        };
        store.execute(&format!("propose-{name}"), &propose).unwrap();
    }
    let tasks = store.tasks().unwrap();
    let staleness = Staleness::project(&Sources {
        current: &w,
        prior: None,
        tasks: &tasks,
        journal: None,
    })
    .unwrap();
    let compared = compare(&w, Some(&staleness), &seed(&w), "F-057").unwrap();
    assert_eq!(compared.local, [("S013".to_string(), 2)]);
}
