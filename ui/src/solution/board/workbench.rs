use super::*;
use experiment::{
    history::{ClaimScopeRevision, HistoryProjection, ScopeCover},
    Experiment,
};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(in crate::solution) struct ClaimKey {
    pub node: String,
    pub experiment: String,
    revision: ExperimentRevision,
    contract_stamp: String,
}

impl ClaimKey {
    pub(super) fn new(experiment: &Experiment) -> Self {
        let claim = &experiment.evaluation.claim;
        Self {
            node: experiment.node.clone(),
            experiment: experiment.id.clone(),
            revision: ExperimentRevision {
                alias: claim.alias.clone(),
                revision: claim.revision,
            },
            contract_stamp: experiment.manifest.hash.clone(),
        }
    }

    pub(in crate::solution) fn label(&self) -> String {
        format!("{}@{}", self.revision.alias, self.revision.revision)
    }

    pub(in crate::solution) fn resolve<'a>(&self, w: &'a SolutionView) -> Option<&'a Experiment> {
        let experiment = w.view.experiments.get(&self.experiment)?;
        (experiment.node == self.node
            && experiment.manifest.hash == self.contract_stamp
            && experiment.evaluation.claim.alias == self.revision.alias
            && experiment.evaluation.claim.revision == self.revision.revision)
            .then_some(experiment)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(in crate::solution) enum TreeTarget {
    Study(String),
    Claim(ClaimKey),
    Group(String, String),
    Document(String),
    Question(String),
    Experiment(String),
    Run(ClaimKey, lineage::HistoryTarget),
    Finding(ClaimKey, String),
    Dataset(String),
    DeclaredData(String, String),
    View(String, String),
    Binding(String, String, String),
    Directory(String, String, String),
    File(String, String, String),
    Lab,
}

pub(super) fn details(ui: &mut Ui, l: Lang, w: &SolutionView, target: &TreeTarget) {
    super::explorer::details(ui, l, w, target, explorer::Surface::Preview);
}

/// What the history records of the loaded version of the claim.
fn authored_revision(experiment: &Experiment) -> Option<&ClaimScopeRevision> {
    let HistoryProjection::Available(record) = experiment.history.as_ref()? else {
        return None;
    };
    record
        .revision_history
        .iter()
        .find(|entry| entry.revision == experiment.evaluation.claim.revision)
}

pub(super) fn authored_scope(experiment: &Experiment) -> Option<&str> {
    authored_revision(experiment).map(|entry| entry.scope.as_str())
}

pub(super) fn authored_cover(experiment: &Experiment) -> Option<ScopeCover> {
    authored_revision(experiment)?.covers
}

#[cfg(test)]
mod tests;
