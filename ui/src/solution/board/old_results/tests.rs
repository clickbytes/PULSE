use super::*;
use pulse::{
    solution::{digest, staleness::Sources, Local, Mapping, Provider, Workspace},
    verification::{Action, CheckResult, Decision, Outcome, VerificationStore},
};
use std::{fs, path::Path};
use tempfile::TempDir;

const EN: Lang = Lang(false);

/// Temporary copies of the two fixture folders and a check database beside them.
struct Lab {
    root: TempDir,
    mapping: Mapping,
    manifest: String,
    commands: u32,
}

impl Lab {
    fn new() -> Self {
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let root = tempfile::tempdir().unwrap();
        let mut mapping = Mapping::new();
        for name in ["seed", "synapse"] {
            let folder = root.path().join(name);
            fs::create_dir_all(&folder).unwrap();
            for file in [format!("{name}.csv"), "manifest.json".into()] {
                let source = repository.join("fixtures").join(name).join(&file);
                fs::copy(source, folder.join(file)).unwrap();
            }
            let local = Local {
                provider: Provider::Folder,
                path: folder,
            };
            mapping.insert(format!("{name}-data"), local);
        }
        let manifest = repository.join("docs/examples/experiments/research.solution.json");
        Self {
            root,
            mapping,
            manifest: fs::read_to_string(manifest).unwrap(),
            commands: 0,
        }
    }

    fn load(&self) -> Workspace {
        Workspace::load(self.manifest.clone(), &self.mapping).unwrap()
    }

    /// S013 moves inside the limit, and the rule file records the new content.
    fn change_s013(&self) {
        let folder = self.root.path().join("seed");
        let old = fs::read_to_string(folder.join("seed.csv")).unwrap();
        let csv = old.replace("1.0160212182758726", "1.0125");
        assert_ne!(old, csv);
        let mut rules: serde_json::Value =
            serde_json::from_slice(&fs::read(folder.join("manifest.json")).unwrap()).unwrap();
        rules["dataset"]["sha256"] = digest(csv.as_bytes()).into();
        rules["dataset"]["revision"] = 2.into();
        fs::write(folder.join("seed.csv"), csv).unwrap();
        fs::write(folder.join("manifest.json"), rules.to_string()).unwrap();
    }

    fn store(&self) -> VerificationStore {
        VerificationStore::open(&self.root.path().join("checks.sqlite")).unwrap()
    }

    fn act(&mut self, action: Action) -> Outcome {
        self.commands += 1;
        let id = format!("command-{}", self.commands);
        self.store().execute(&id, &action).unwrap()
    }

    fn queue(&mut self, target: FrozenSample) -> (String, String) {
        let queue = Action::Queue {
            target: Box::new(target),
            requested_by: "analyst".into(),
        };
        let Outcome::Queued { task, attempt } = self.act(queue) else {
            panic!("expected a queued check");
        };
        (task, attempt)
    }

    fn judge(&mut self, task: &str, attempt: &str) {
        let (task, attempt) = (task.to_owned(), attempt.to_owned());
        self.act(Action::Run {
            task: task.clone(),
            attempt: attempt.clone(),
        });
        let propose = Action::Propose {
            task: task.clone(),
            attempt: attempt.clone(),
            author: "analyst".into(),
        };
        let Outcome::Proposed { finding } = self.act(propose) else {
            panic!("expected a finding");
        };
        self.act(Action::Assess {
            task,
            attempt,
            finding: finding.id,
            decision: Decision::Accept,
            reviewer: "reviewer".into(),
            reason: "checked the frozen point".into(),
            record: Default::default(),
        });
    }

    fn s013(&self) -> FrozenSample {
        FrozenSample::from_experiment(&self.load(), "seed-grid", "fine", "S013").unwrap()
    }

    fn read(&self) -> (Workspace, Vec<Task>, Staleness) {
        let w = self.load();
        let tasks = self.store().tasks().unwrap();
        let staleness = Staleness::project(&Sources {
            current: &w,
            prior: None,
            tasks: &tasks,
            journal: None,
        })
        .unwrap();
        (w, tasks, staleness)
    }
}

fn stale_rows(w: &Workspace, tasks: &[Task], staleness: &Staleness) -> Vec<problems::Row> {
    problems::collect(w, Some(tasks), Some(staleness), EN)
        .into_iter()
        .filter(|row| row.id.starts_with("stale:"))
        .collect()
}

fn act<'a>(row: &'a problems::Row, id: &str) -> &'a std::result::Result<problems::Act, String> {
    &row.actions
        .iter()
        .find(|offer| offer.id == id)
        .unwrap_or_else(|| panic!("no action {id} on {}", row.id))
        .act
}

#[test]
fn unchanged_data_is_not_listed() {
    let mut lab = Lab::new();
    let (task, attempt) = lab.queue(lab.s013());
    lab.judge(&task, &attempt);
    let (w, tasks, staleness) = lab.read();
    assert_eq!(count(&staleness), 0);
    assert!(stale_rows(&w, &tasks, &staleness).is_empty());
}

#[test]
fn a_changed_measurement_keeps_the_saved_answer_beside_the_new_one() {
    let mut lab = Lab::new();
    let (task, attempt) = lab.queue(lab.s013());
    lab.judge(&task, &attempt);
    lab.change_s013();
    let (w, tasks, staleness) = lab.read();

    let cards = cards(&staleness);
    assert_eq!(cards.len(), 1);
    let card = &cards[0];
    assert_eq!(card.owner, Owner::Task(&task));
    assert_eq!(card.cause, Cause::Data);
    // The check, the proposed finding and the judgement.
    assert_eq!(card.items.len(), 3);
    assert_eq!(card.differs(), Some(true));
    assert_eq!(card.saved().unwrap().result, CheckResult::AboveThreshold);
    assert_eq!(outdated(Some(&staleness), &task), Some(Cause::Data));
    assert_eq!(outdated(None, &task), None);
    let Recomputed::Computed { observation } = &card.items[0].recomputed else {
        panic!("the changed point can still be calculated");
    };
    assert_eq!(observation.result, CheckResult::AtOrBelowThreshold);

    let files: Vec<_> = card.inputs().map(|state| shown(EN, state)).collect();
    let data = files
        .iter()
        .find(|file| file.name == "Data file: seed-data/seed.csv")
        .unwrap();
    let version = |label: &str| {
        let found = data.versions.iter().find(|(name, _)| *name == label);
        found.unwrap().1.clone()
    };
    assert_ne!(version("Saved content"), version("Content now"));
    assert_ne!(version("Saved version"), version("Version now"));

    let rows = stale_rows(&w, &tasks, &staleness);
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.family, problems::Family::Decision);
    assert!(row.title.contains("S013"), "{}", row.title);
    assert!(row
        .title
        .ends_with(": the data changed after this judgement"));
    let Ok(Page::Workspace(PageKind::Data, location)) = &row.page else {
        panic!("expected the current measurement, got {:?}", row.page);
    };
    let focus = location.experiment.as_ref().unwrap();
    assert_eq!(focus.sample.as_deref(), Some("S013"));
    let Ok(problems::Act::Queue(point)) = act(row, "again") else {
        panic!("a check of the current data is offered");
    };
    assert_eq!(point.freeze(&w).unwrap(), lab.s013());
    assert!(matches!(
        act(row, "old"),
        Ok(problems::Act::OldResult(id)) if *id == task
    ));
}

#[test]
fn one_row_per_task_until_the_current_data_is_judged() {
    let mut lab = Lab::new();
    let (task, attempt) = lab.queue(lab.s013());
    lab.judge(&task, &attempt);
    let retry = Action::Retry {
        task: task.clone(),
        attempt,
        requested_by: "analyst".into(),
    };
    let Outcome::Queued { attempt, .. } = lab.act(retry) else {
        panic!("expected a second attempt");
    };
    lab.judge(&task, &attempt);
    lab.change_s013();
    let (w, tasks, staleness) = lab.read();
    assert_eq!(stale_rows(&w, &tasks, &staleness).len(), 1);

    let (again, attempt) = lab.queue(lab.s013());
    let (w, tasks, staleness) = lab.read();
    let rows = stale_rows(&w, &tasks, &staleness);
    assert_eq!(rows.len(), 1);
    let reason = act(&rows[0], "again").as_ref().unwrap_err();
    assert!(reason.contains(&again), "{reason}");

    lab.judge(&again, &attempt);
    let (w, tasks, staleness) = lab.read();
    assert!(stale_rows(&w, &tasks, &staleness).is_empty());
    // The old result stays listed as out of date.
    assert_eq!(count(&staleness), 1);
}

#[test]
fn a_waiting_check_of_changed_data_says_so_and_opens_no_point() {
    let mut lab = Lab::new();
    let (task, attempt) = lab.queue(lab.s013());
    lab.act(Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    });
    lab.act(Action::Propose {
        task,
        attempt,
        author: "analyst".into(),
    });
    lab.change_s013();
    let (w, tasks, staleness) = lab.read();
    let rows = problems::collect(&w, Some(&tasks), Some(&staleness), EN);
    let waiting = rows
        .iter()
        .find(|row| row.id.starts_with("assess:"))
        .unwrap();
    assert!(
        waiting.detail.ends_with(headline(EN, Cause::Data)),
        "{}",
        waiting.detail
    );
    assert!(waiting.page.is_err());
}

#[test]
fn a_renamed_project_is_not_told_as_a_change_of_data() {
    let mut lab = Lab::new();
    let (task, attempt) = lab.queue(lab.s013());
    lab.judge(&task, &attempt);
    lab.manifest = lab.manifest.replace("SEED + SYNAPSE", "Two rules");
    let (w, tasks, staleness) = lab.read();
    let cards = cards(&staleness);
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].cause, Cause::Description);
    assert_eq!(cards[0].differs(), Some(false));
    assert!(!headline(EN, cards[0].cause).contains("data"));
    assert_eq!(outdated(Some(&staleness), &task), None);
    assert!(stale_rows(&w, &tasks, &staleness).is_empty());
}

#[test]
fn a_removed_data_file_offers_no_new_check() {
    let mut lab = Lab::new();
    let (task, attempt) = lab.queue(lab.s013());
    lab.judge(&task, &attempt);
    fs::remove_file(lab.root.path().join("seed/seed.csv")).unwrap();
    let (w, tasks, staleness) = lab.read();
    let cards = cards(&staleness);
    assert_eq!(cards[0].cause, Cause::Missing);
    assert_eq!(cards[0].differs(), None);
    let rows = stale_rows(&w, &tasks, &staleness);
    assert_eq!(rows.len(), 1);
    assert!(act(&rows[0], "again").is_err());
    assert!(rows[0].page.is_err());
}
