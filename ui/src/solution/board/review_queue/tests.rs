use super::*;
use pulse::{
    solution::{digest, staleness::Sources, Mapping, Workspace},
    verification::{Decision, Outcome, VerificationStore},
};
use std::{fs, path::Path};

const EN: Lang = Lang(false);
const DECLARED: &str = "declared:seed-grid:F-057";

/// The demo lab on private copies of its two folders, with a check database next to them.
pub(in crate::solution::board) struct Lab {
    root: tempfile::TempDir,
    map: Mapping,
    manifest: String,
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

impl Lab {
    pub fn new() -> Self {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let examples = checkout.join("docs/examples/experiments");
        let root = tempfile::tempdir().unwrap();
        let mut map: Mapping =
            serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
        for (name, source) in &mut map {
            let target = root.path().join(name);
            copy(&checkout.join(&source.path), &target);
            source.path = target;
        }
        let manifest = fs::read_to_string(examples.join("history.solution.json")).unwrap();
        Self {
            root,
            map,
            manifest,
        }
    }

    pub fn database(&self) -> std::path::PathBuf {
        self.root.path().join("checks.sqlite")
    }

    /// The same rules written differently: other bytes, the same data.
    pub fn rewrite_rules(&self) {
        let file = self.map["seed-data"].path.join("manifest.json");
        let rules: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        fs::write(file, rules.to_string()).unwrap();
    }

    /// The rules now name other data than the folder holds, so the study does not load.
    pub fn break_study(&self) {
        let file = self.map["seed-data"].path.join("manifest.json");
        let mut rules: serde_json::Value =
            serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        rules["dataset"]["sha256"] = "0".repeat(64).into();
        fs::write(file, rules.to_string()).unwrap();
    }

    pub fn load(&self) -> Workspace {
        Workspace::load(self.manifest.clone(), &self.map).unwrap()
    }

    /// Point S013 moves within the limit; the bundle names the new file.
    pub fn change_data(&self) {
        let folder = &self.map["seed-data"].path;
        let data = fs::read_to_string(folder.join("seed.csv"))
            .unwrap()
            .replace("1.0160212182758726", "1.0125");
        fs::write(folder.join("seed.csv"), &data).unwrap();
        let mut bundle: serde_json::Value =
            serde_json::from_slice(&fs::read(folder.join("manifest.json")).unwrap()).unwrap();
        bundle["dataset"]["sha256"] = digest(data.as_bytes()).into();
        fs::write(folder.join("manifest.json"), bundle.to_string()).unwrap();
    }

    pub fn store(&self) -> VerificationStore {
        VerificationStore::open(&self.root.path().join("checks.sqlite")).unwrap()
    }
}

/// A run check of S013 with a proposed finding: task, attempt and finding.
pub(in crate::solution::board) fn proposed(
    store: &mut VerificationStore,
    w: &Workspace,
) -> (String, String, String) {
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
    (task, attempt, finding.id)
}

pub(in crate::solution::board) fn accept(
    store: &mut VerificationStore,
    (task, attempt, finding): &(String, String, String),
) {
    let assess = Action::Assess {
        task: task.clone(),
        attempt: attempt.clone(),
        finding: finding.clone(),
        decision: Decision::Accept,
        reviewer: "Reviewer".into(),
        reason: "read the row".into(),
        record: Default::default(),
    };
    store.execute("assess", &assess).unwrap();
}

pub(in crate::solution::board) fn staleness(w: &Workspace, tasks: &[Task]) -> Staleness {
    Staleness::project(&Sources {
        current: w,
        prior: None,
        tasks,
        journal: None,
    })
    .unwrap()
}

fn everything(w: &Workspace) -> BTreeSet<String> {
    w.manifest
        .nodes
        .iter()
        .map(|node| node.id.clone())
        .collect()
}

fn read(w: &Workspace, tasks: Option<&[Task]>) -> Vec<Item> {
    let staleness = tasks.map(|tasks| staleness(w, tasks));
    collect(w, tasks, staleness.as_ref(), &everything(w), EN)
}

fn item<'a>(items: &'a [Item], id: &str) -> Option<&'a Item> {
    items.iter().find(|item| item.id == id)
}

#[test]
fn a_declared_disagreement_is_listed_but_is_not_judgeable() {
    let w = Lab::new().load();
    let without = read(&w, None);
    let found = item(&without, DECLARED).unwrap();
    assert_eq!(found.kind, Kind::Unchecked);
    assert!(found.queue.is_none());
    assert!(found
        .note
        .as_ref()
        .unwrap()
        .contains("no local check database"));
    assert_eq!(judgeable(&without), 0);

    let empty = read(&w, Some(&[]));
    assert_eq!(
        item(&empty, DECLARED).unwrap().queue,
        Some(Target {
            experiment: "seed-grid".into(),
            view: "fine".into(),
            sample: "S013".into(),
        })
    );
    assert_eq!(judgeable(&empty), 0);
}

#[test]
fn a_proposed_finding_waits_until_it_is_judged() {
    let lab = Lab::new();
    let w = lab.load();
    let mut store = lab.store();
    let ids = proposed(&mut store, &w);
    let tasks = store.tasks().unwrap();
    let items = read(&w, Some(&tasks));
    assert_eq!(judgeable(&items), 1);
    assert_eq!(items[0].kind, Kind::Proposed);
    let Some(Page::Review(key)) = &items[0].page else {
        panic!("expected a review card, got {:?}", items[0].page);
    };
    assert_eq!(
        (&key.task, &key.attempt, &key.finding),
        (&ids.0, &ids.1, &ids.2)
    );
    assert_eq!(key.sample, "S013");
    assert!(item(&items, DECLARED).is_none());

    accept(&mut store, &ids);
    let tasks = store.tasks().unwrap();
    assert_eq!(judgeable(&read(&w, Some(&tasks))), 0);
}

#[test]
fn a_changed_data_file_puts_the_judgement_back_in_the_queue() {
    let lab = Lab::new();
    let mut store = lab.store();
    let ids = proposed(&mut store, &lab.load());
    accept(&mut store, &ids);
    lab.change_data();
    let w = lab.load();
    let tasks = store.tasks().unwrap();
    assert_eq!(
        old_results::outdated(Some(&staleness(&w, &tasks)), &ids.0),
        Some(old_results::Cause::Data)
    );
    let items = read(&w, Some(&tasks));
    assert_eq!(judgeable(&items), 1);
    assert_eq!(items[0].kind, Kind::Outdated);
    assert_eq!(
        items[0].title,
        "Point S013: the data changed after this judgement"
    );
}

#[test]
fn a_rewritten_rule_file_is_not_called_a_change_of_the_data() {
    let lab = Lab::new();
    let mut store = lab.store();
    let ids = proposed(&mut store, &lab.load());
    accept(&mut store, &ids);
    lab.rewrite_rules();
    let w = lab.load();
    let tasks = store.tasks().unwrap();
    let items = read(&w, Some(&tasks));
    let old = items
        .iter()
        .find(|item| item.kind == Kind::Outdated)
        .unwrap();
    assert_eq!(
        old.title,
        "Point S013: the rule file changed after this judgement"
    );
}

#[test]
fn a_queued_check_keeps_the_declared_result_in_the_list() {
    let lab = Lab::new();
    let w = lab.load();
    let mut store = lab.store();
    let target = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
    let queue = Action::Queue {
        target: Box::new(target),
        requested_by: "Requester".into(),
    };
    store.execute("queue", &queue).unwrap();
    let tasks = store.tasks().unwrap();
    let items = read(&w, Some(&tasks));
    let queued = item(&items, DECLARED).unwrap();
    assert!(
        queued.title.ends_with(" · check queued"),
        "{}",
        queued.title
    );
    assert!(queued.queue.is_none());
    assert_eq!(judgeable(&items), 0);
}

#[test]
fn an_outdated_judgement_stays_after_a_retry() {
    let lab = Lab::new();
    let mut store = lab.store();
    let ids = proposed(&mut store, &lab.load());
    accept(&mut store, &ids);
    lab.change_data();
    let retry = Action::Retry {
        task: ids.0.clone(),
        attempt: ids.1.clone(),
        requested_by: "Requester".into(),
    };
    store.execute("retry", &retry).unwrap();
    let w = lab.load();
    let tasks = store.tasks().unwrap();
    let items = read(&w, Some(&tasks));
    assert_eq!(judgeable(&items), 1);
    assert_eq!(items[0].kind, Kind::Outdated);
}

#[test]
fn a_judgement_under_another_view_does_not_hide_the_outdated_one() {
    let lab = Lab::new();
    let mut store = lab.store();
    let mut judge = |w: &Workspace, view: &str| {
        let target = FrozenSample::from_experiment(w, "seed-grid", view, "S000").unwrap();
        let queue = Action::Queue {
            target: Box::new(target),
            requested_by: "Requester".into(),
        };
        let Outcome::Queued { task, attempt } =
            store.execute(&format!("queue-{view}"), &queue).unwrap()
        else {
            panic!("not queued");
        };
        let run = Action::Run {
            task: task.clone(),
            attempt: attempt.clone(),
        };
        store.execute(&format!("run-{view}"), &run).unwrap();
        let propose = Action::Propose {
            task: task.clone(),
            attempt: attempt.clone(),
            author: "Author".into(),
        };
        let Outcome::Proposed { finding } =
            store.execute(&format!("propose-{view}"), &propose).unwrap()
        else {
            panic!("not proposed");
        };
        let assess = Action::Assess {
            task,
            attempt,
            finding: finding.id,
            decision: Decision::Accept,
            reviewer: "Reviewer".into(),
            reason: "read the row".into(),
            record: Default::default(),
        };
        store.execute(&format!("assess-{view}"), &assess).unwrap();
    };
    judge(&lab.load(), "fine");
    lab.change_data();
    judge(&lab.load(), "coarse");
    let w = lab.load();
    let tasks = lab.store().tasks().unwrap();
    let items = read(&w, Some(&tasks));
    let old: Vec<_> = items
        .iter()
        .filter(|item| item.kind == Kind::Outdated)
        .collect();
    assert_eq!(old.len(), 1, "{items:?}");
}

#[test]
fn a_kept_list_is_built_again_only_when_its_key_changes() {
    let mut h = egui_kittest::Harness::builder().build_ui_state(
        |ui, (key, built): &mut (u8, usize)| {
            let value = kept(ui, egui::Id::unique("kept-test"), *key, || {
                *built += 1;
                *built
            });
            ui.label(value.to_string());
        },
        (1, 0),
    );
    h.run();
    h.run();
    assert_eq!(h.state().1, 1);
    h.state_mut().0 = 2;
    h.run();
    assert_eq!(h.state().1, 2);
}
