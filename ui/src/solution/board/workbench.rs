use super::*;
use crate::widgets::{record_title, reveal_focus};
use experiment::{history::HistoryProjection, Experiment};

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

pub(super) fn authored_scope(experiment: &Experiment) -> Option<&str> {
    let HistoryProjection::Available(record) = experiment.history.as_ref()? else {
        return None;
    };
    record
        .revision_history
        .iter()
        .find(|entry| entry.revision == experiment.evaluation.claim.revision)
        .map(|entry| entry.scope.as_str())
}

pub(super) fn claim(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    key: &ClaimKey,
) -> Option<(String, egui::Id)> {
    let Some(experiment) = key.resolve(w) else {
        ui.colored_label(theme::AMBER(), l.t("Claim unavailable", "Teza niedostępna"));
        return None;
    };
    ui.weak(project_name(w, &experiment.node));
    record_title(
        ui,
        &format!("{} {}", l.t("Claim", "Teza"), key.revision.alias),
    );
    ui.strong(format!(
        "{} {}",
        l.t("Revision", "Rewizja"),
        key.revision.revision
    ));
    ui.label(&experiment.evaluation.claim.text);
    let mut picked = None;
    card(ui, l.t("Declared findings", "Zadeklarowane wyniki"), |ui| {
        let mut relations = lineage::claim_findings(experiment).peekable();
        if relations.peek().is_none() {
            match experiment.history.as_ref() {
                Some(HistoryProjection::Unavailable { reason }) => {
                    ui.colored_label(
                        theme::AMBER(),
                        l.t(
                            "Declared history unavailable",
                            "Zadeklarowana historia jest niedostępna",
                        ),
                    );
                    ui.label(reason);
                }
                _ => {
                    ui.weak(l.t(
                        "No findings linked to this revision",
                        "Brak wyników powiązanych z tą rewizją",
                    ));
                }
            }
        }
        for relation in relations {
            ui.push_id((&relation.source, &relation.role), |ui| {
                ui.horizontal_wrapped(|ui| {
                    let link = reveal_focus(ui.link(&relation.source));
                    if link.clicked() {
                        picked = Some((relation.source.clone(), link.id));
                    }
                    ui.label(&relation.role);
                    ui.weak(&relation.qualification);
                });
            });
        }
    });
    picked
}

fn project_name<'a>(w: &'a SolutionView, id: &'a str) -> &'a str {
    w.manifest
        .nodes
        .iter()
        .find(|node| node.id == id)
        .map_or(id, |node| &node.name)
}
#[cfg(test)]
mod tests;
