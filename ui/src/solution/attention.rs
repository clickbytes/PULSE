//! What needs attention, computed once per reading of the sources and of the check database.
use super::*;
use checks::state::Tasks;
use pulse::solution::staleness::{Sources, Staleness};
use std::sync::Weak;

#[derive(Default)]
pub(super) struct Attention {
    workspace: Weak<SolutionView>,
    reading: u64,
    staleness: Option<Staleness>,
    counts: (usize, usize),
}

impl Attention {
    pub fn update(
        &mut self,
        w: &Arc<SolutionView>,
        reading: u64,
        tasks: Option<&Tasks>,
    ) -> Result<()> {
        if self.workspace.as_ptr() == Arc::as_ptr(w) && self.reading == reading {
            return Ok(());
        }
        let tasks = tasks.map(Tasks::all);
        self.workspace = Arc::downgrade(w);
        self.reading = reading;
        let staleness = tasks
            .map(|tasks| {
                Staleness::project(&Sources {
                    current: w,
                    prior: None,
                    tasks,
                    journal: None,
                })
            })
            .transpose();
        let (staleness, outcome) = match staleness {
            Ok(staleness) => (staleness, Ok(())),
            Err(e) => (None, Err(e)),
        };
        self.staleness = staleness;
        self.counts = board::attention_counts(w, tasks, self.staleness.as_ref());
        outcome
    }

    pub fn staleness(&self) -> Option<&Staleness> {
        self.staleness.as_ref()
    }

    /// Record issues, then items that need a decision.
    pub fn counts(&self) -> (usize, usize) {
        self.counts
    }
}
