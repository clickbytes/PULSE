use crate::solution::{pins, widgets::Lang};
use pulse::{
    command::Location,
    git::Result,
    verification::{Decision, FrozenSample, Task},
    view::SolutionView,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Weak},
};

#[derive(Default)]
pub(in crate::solution) struct Tasks {
    records: Vec<Task>,
    by_id: BTreeMap<String, usize>,
    accepted: Vec<usize>,
    assessed_accepts: Vec<(usize, usize)>,
}

impl Tasks {
    pub(super) fn new(records: Vec<Task>) -> Self {
        let mut by_id = BTreeMap::new();
        let mut assessed_accepts = Vec::new();
        for (index, task) in records.iter().enumerate() {
            by_id.insert(task.id.clone(), index);
            assessed_accepts.extend(task.attempts.iter().enumerate().filter_map(|(attempt, a)| {
                a.assessment
                    .as_ref()
                    .is_some_and(|a| a.decision == Decision::Accept)
                    .then_some((index, attempt))
            }));
        }
        let mut tasks = Self {
            records,
            by_id,
            accepted: Vec::new(),
            assessed_accepts,
        };
        tasks.accepted = tasks
            .assessed_accepts()
            .iter()
            .filter_map(|&(task, attempt)| {
                (attempt + 1 == tasks.records[task].attempts.len()).then_some(task)
            })
            .collect();
        tasks
    }

    pub(in crate::solution) fn all(&self) -> &[Task] {
        &self.records
    }

    pub(in crate::solution) fn get(&self, id: &str) -> Option<&Task> {
        self.by_id.get(id).map(|&index| &self.records[index])
    }

    pub(in crate::solution) fn accepted(&self) -> &[usize] {
        &self.accepted
    }

    pub(in crate::solution) fn assessed_accepts(&self) -> &[(usize, usize)] {
        &self.assessed_accepts
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct NoteKey {
    task: String,
    attempt: String,
    finding: String,
    target_hash: String,
}

impl NoteKey {
    pub(super) fn new(task: &Task, attempt: &str, finding: &str) -> Self {
        Self {
            task: task.id.clone(),
            attempt: attempt.to_owned(),
            finding: finding.to_owned(),
            target_hash: task.target.hash().to_owned(),
        }
    }

    pub(super) fn still_pending(&self, tasks: &Tasks) -> bool {
        tasks.get(&self.task).is_some_and(|task| {
            task.target.hash() == self.target_hash
                && task.attempts.last().is_some_and(|attempt| {
                    attempt.id == self.attempt
                        && attempt.assessment.is_none()
                        && attempt
                            .finding
                            .as_ref()
                            .is_some_and(|finding| finding.id == self.finding)
                })
        })
    }
}

/// Presentation cache only. A weak pointer binds results to an immutable workspace without
/// keeping an old workspace alive. Frozen input digests identify verified task targets.
#[derive(Default)]
pub(in crate::solution) struct TargetMatches {
    workspace: Weak<SolutionView>,
    results: BTreeMap<String, bool>,
}

impl TargetMatches {
    pub(in crate::solution) fn exact(
        &mut self,
        w: &Arc<SolutionView>,
        target: &FrozenSample,
    ) -> bool {
        if !same_workspace(&self.workspace, w) {
            self.workspace = Arc::downgrade(w);
            self.results.clear();
        }
        if let Some(result) = self.results.get(target.hash()) {
            return *result;
        }
        let exact = target.matches_workspace(w);
        self.results.insert(target.hash().to_owned(), exact);
        exact
    }
}

#[derive(Default)]
pub(super) struct ActiveTarget {
    workspace: Weak<SolutionView>,
    location: Option<Location>,
    polish: bool,
    result: Option<Result<FrozenSample>>,
}

impl ActiveTarget {
    pub(super) fn get(
        &mut self,
        w: &Arc<SolutionView>,
        l: Lang,
        location: &Location,
    ) -> Option<&Result<FrozenSample>> {
        if !same_workspace(&self.workspace, w)
            || self.location.as_ref() != Some(location)
            || self.polish != l.0
        {
            self.workspace = Arc::downgrade(w);
            self.location = Some(location.clone());
            self.polish = l.0;
            self.result = pins::target(w, location, l);
        }
        self.result.as_ref()
    }
}

fn same_workspace(old: &Weak<SolutionView>, current: &Arc<SolutionView>) -> bool {
    std::ptr::eq(old.as_ptr(), Arc::as_ptr(current))
}
