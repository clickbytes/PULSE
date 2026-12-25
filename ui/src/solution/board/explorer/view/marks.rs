//! The signs at the right of a row. What waits for a decision is what Needs attention lists, so the
//! count of a project is the number of its rows there.
use super::*;
use crate::solution::board::problems::{Family, Row as Problem};
use crate::solution::look::tree::Mark;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub(in crate::solution::board) struct Attention {
    projects: BTreeMap<String, usize>,
    experiments: BTreeSet<String>,
    documents: BTreeSet<String>,
}

impl Attention {
    pub(in crate::solution::board) fn new(rows: &[Problem]) -> Self {
        let mut found = Self::default();
        for row in rows.iter().filter(|row| row.family == Family::Decision) {
            for project in &row.projects {
                *found.projects.entry(project.clone()).or_default() += 1;
            }
            match &row.page {
                Ok(Page::Workspace(_, location)) => {
                    if let Some(experiment) = &location.experiment {
                        found.experiments.insert(experiment.id.clone());
                    }
                    if let Some(document) = &location.document {
                        found.documents.insert(document.clone());
                    }
                }
                Ok(Page::Finding(key, _)) => {
                    found.experiments.insert(key.experiment.clone());
                }
                _ => {}
            }
        }
        found
    }

    fn waits(&self, w: &SolutionView, target: &TreeTarget) -> bool {
        match target {
            TreeTarget::Claim(key) => self.experiments.contains(&key.experiment),
            TreeTarget::Finding(key, finding) => {
                self.experiments.contains(&key.experiment)
                    && key.resolve(w).is_some_and(|experiment| {
                        lineage::claim_findings(experiment).any(|relation| {
                            relation.role == "challenges" && relation.source == *finding
                        })
                    })
            }
            TreeTarget::Document(key) => self.documents.contains(key),
            _ => false,
        }
    }

    pub(super) fn marks(
        &self,
        w: &SolutionView,
        target: &TreeTarget,
        signal: Option<signals::Signal>,
    ) -> Vec<Mark> {
        let decision = |count| Mark {
            sign: Sign::Tension,
            ink: Ink::Claim,
            count,
        };
        let count = match target {
            TreeTarget::Study(project) => self.projects.get(project).copied(),
            _ => None,
        };
        let mut marks = Vec::new();
        if let Some(count) = count {
            marks.push(decision(Some(count)));
        } else if self.waits(w, target) {
            marks.push(decision(None));
        }
        let over = match target {
            TreeTarget::View(id, name) => w
                .view
                .experiments
                .get(id)
                .and_then(|experiment| experiment.evaluation.views.get(name))
                .map(|view| view.exceedances.len())
                .filter(|count| *count > 0),
            _ => None,
        };
        if let Some(signal) = signal {
            // A decision already says that something here is over its limit.
            if marks.is_empty() || signal != signals::Signal::Exceedance {
                let (sign, ink) = signal.mark();
                marks.push(Mark {
                    sign,
                    ink,
                    count: over,
                });
            }
        }
        marks
    }
}
