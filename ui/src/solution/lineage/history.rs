use super::*;
use crate::solution::look::{self, Ink};
use experiment::{
    history::{AuthoredHistory, AuthoredRelation, AuthoredRun, HistoryProjection},
    Experiment,
};
use widgets::{card, disclosure, excerpt, page, show_item};

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::solution) struct HistoryTarget {
    pub node: String,
    pub experiment: String,
    pub run: String,
    repo: String,
    contract_digest: String,
    dataset_digest: String,
    history_digest: String,
    claim: pulse::solution::ExperimentRevision,
}

impl HistoryTarget {
    fn new(experiment: &Experiment, record: &AuthoredHistory, run: &str) -> Self {
        Self {
            node: experiment.node.clone(),
            experiment: experiment.id.clone(),
            run: run.into(),
            repo: experiment.repo.clone(),
            contract_digest: record.provenance.contract.sha256.clone(),
            dataset_digest: record.provenance.dataset.sha256.clone(),
            history_digest: record.provenance.history.sha256.clone(),
            claim: pulse::solution::ExperimentRevision {
                alias: experiment.evaluation.claim.alias.clone(),
                revision: experiment.evaluation.claim.revision,
            },
        }
    }

    fn matches(&self, experiment: &Experiment, record: &AuthoredHistory) -> bool {
        self.node == experiment.node
            && self.experiment == experiment.id
            && self.repo == experiment.repo
            && self.contract_digest == record.provenance.contract.sha256
            && self.dataset_digest == record.provenance.dataset.sha256
            && self.history_digest == record.provenance.history.sha256
            && self.claim.alias == experiment.evaluation.claim.alias
            && self.claim.revision == experiment.evaluation.claim.revision
    }

    pub(in crate::solution) fn declared_run<'a>(
        &self,
        experiment: &'a Experiment,
    ) -> Option<(&'a AuthoredHistory, &'a AuthoredRun)> {
        let record = declared_history(experiment)?;
        if !self.matches(experiment, record) {
            return None;
        }
        let run = record.runs.iter().find(|run| run.id == self.run)?;
        Some((record, run))
    }

    pub(in crate::solution) fn focus(&self, experiment: &Experiment) -> Option<ExperimentFocus> {
        let (_, run) = self.declared_run(experiment)?;
        run_focus(experiment, run).map(|(_, focus)| focus)
    }
}

pub(in crate::solution) struct Pick {
    pub target: HistoryTarget,
    pub focus: ExperimentFocus,
}

fn declared_history(experiment: &Experiment) -> Option<&AuthoredHistory> {
    match experiment.history.as_ref()? {
        HistoryProjection::Available(record) => Some(record),
        HistoryProjection::Unavailable { .. } => None,
    }
}

fn claim_identity(experiment: &Experiment) -> String {
    let claim = &experiment.evaluation.claim;
    format!("{}@{}", claim.alias, claim.revision)
}

pub(in crate::solution) fn claim_findings(
    experiment: &Experiment,
) -> impl Iterator<Item = &AuthoredRelation> {
    let claim = claim_identity(experiment);
    declared_history(experiment)
        .into_iter()
        .flat_map(|record| record.runs.iter().map(move |run| (record, run)))
        .filter_map(move |(record, run)| {
            record
                .relations
                .iter()
                .find(|relation| relation.source == run.finding && relation.target == claim)
        })
}

pub(in crate::solution) fn experiment_runs(
    experiment: &Experiment,
) -> impl Iterator<Item = (&AuthoredRun, HistoryTarget)> {
    declared_history(experiment)
        .into_iter()
        .flat_map(move |record| {
            record
                .runs
                .iter()
                .map(move |run| (run, HistoryTarget::new(experiment, record, &run.id)))
        })
}

/// The code of a result, what it is and which claim it speaks about.
fn finding_head(ui: &mut Ui, l: Lang, experiment: &Experiment, finding: &str) {
    let ink = if super::disagrees(experiment, finding) {
        Ink::Conflict
    } else {
        Ink::Finding
    };
    let relations = declared_history(experiment)
        .into_iter()
        .flat_map(|record| &record.relations)
        .filter(|relation| relation.source == finding);
    look::row::strip_with_end(
        ui,
        |ui| {
            look::token(ui, finding, ink);
            ui.weak(l.t("Result in the history file", "Wynik z pliku historii"));
        },
        |ui| {
            for relation in relations {
                let (words, ink) = match relation.role.as_str() {
                    "supports" => (l.t("supports claim", "wspiera tezę"), Ink::Green),
                    "challenges" => (
                        l.t("disagrees with claim", "nie zgadza się z tezą"),
                        Ink::Rose,
                    ),
                    other => (other, Ink::Muted),
                };
                let words = match relation.target.split_once('@') {
                    Some((alias, revision)) => {
                        format!("{words} {alias}, {} {revision}", l.t("version", "wersja"))
                    }
                    None => format!("{words} {}", relation.target),
                };
                look::pill(ui, &words, ink);
            }
        },
    );
}

/// A title and a sentence worked out from the run's view; nothing when the files lack the view.
pub(in crate::solution) fn finding_words(
    ui: &mut Ui,
    l: Lang,
    experiment: &Experiment,
    run: &AuthoredRun,
) {
    let evaluation = &experiment.evaluation;
    let Some(view) = evaluation.views.get(&run.view) else {
        return;
    };
    let over = view
        .ids
        .iter()
        .filter_map(|id| evaluation.samples.get(id))
        .filter(|sample| sample.exceeds)
        .count();
    let judged = run
        .sample
        .as_ref()
        .and_then(|id| Some((id, evaluation.samples.get(id)?)));
    let what = match judged {
        Some((id, sample)) if sample.exceeds => {
            format!("{id} {}", l.t("over the limit", "ponad granicą"))
        }
        _ if over == 0 => l
            .t(
                "no point over the limit",
                "żaden punkt nie jest ponad granicą",
            )
            .to_owned(),
        _ => format!(
            "{}: {over}",
            l.t("points over the limit", "punkty ponad granicą")
        ),
    };
    let title = format!("{} {}: {what}", l.t("View", "Widok"), run.view);
    ui.label(look::text(title, 17.0, true).color(theme::TEXT()));
    let Some((id, sample)) = judged else {
        return;
    };
    // The same words as the row of this point under "Needs attention".
    let sentence = if sample.exceeds {
        let rule = (evaluation.method, evaluation.threshold);
        crate::solution::board::problems::sample_title(l, id, sample, rule)
    } else {
        let unit = match evaluation.method {
            pulse::rules::Method::ExpV1 => "%",
            pulse::rules::Method::BudgetV1 => " ms",
        };
        format!(
            "{} {id}: {} {}, {} {}{unit}.",
            l.t("Point", "Punkt"),
            l.t("difference", "różnica"),
            widgets::residuals::signed(sample.value, unit),
            l.t("limit", "granica"),
            evaluation.threshold
        )
    };
    ui.label(sentence);
}

pub(in crate::solution) fn finding_page(
    ui: &mut Ui,
    l: Lang,
    experiment: &Experiment,
    finding: &str,
    restore_focus: bool,
) -> Option<HistoryTarget> {
    finding_head(ui, l, experiment, finding);
    let Some((record, run)) = declared_history(experiment).and_then(|record| {
        let run = record.runs.iter().find(|run| run.finding == finding)?;
        Some((record, run))
    }) else {
        look::notice(
            ui,
            Ink::Amber,
            "",
            l.t("Finding unavailable", "Wynik niedostępny"),
        );
        return None;
    };
    finding_words(ui, l, experiment, run);
    for relation in record
        .relations
        .iter()
        .filter(|relation| relation.source == finding)
    {
        let says = l.t("The history file says", "Plik historii podaje");
        ui.label(format!("{says}: “{}”", relation.qualification));
    }
    let words = format!("{} · {}", l.t("Open run", "Otwórz przebieg"), run.id);
    let action = look::button(ui, &words, look::ButtonStyle::Link);
    if restore_focus {
        action.request_focus();
        action.scroll_to_me(None);
    }
    action
        .clicked()
        .then(|| HistoryTarget::new(experiment, record, &run.id))
}

pub(in crate::solution) fn run_page(
    ui: &mut Ui,
    l: Lang,
    experiment: &Experiment,
    target: &HistoryTarget,
    restore_focus: bool,
) -> Option<ExperimentFocus> {
    let caption = l.t("Declared run", "Zadeklarowany przebieg");
    look::page_title(ui, caption, &target.run, |_| {});
    let Some((record, run)) = target.declared_run(experiment) else {
        look::notice(
            ui,
            Ink::Amber,
            "",
            l.t("Run unavailable", "Przebieg niedostępny"),
        );
        return None;
    };
    ui.label(format!("{} · {}", experiment.id, run.finding));
    if let Some(milestone) = record.milestones.iter().find(|row| row.id == run.at) {
        ui.label(format!("{} · {}", milestone.id, milestone.text));
    }
    shared_inputs(ui, l, run);
    ui.weak(format!(
        "{} / {}",
        experiment.repo, record.provenance.history.path
    ));
    run_destination(ui, l, experiment, run, restore_focus)
}

pub(in crate::solution) fn history(
    ui: &mut Ui,
    l: Lang,
    experiment: &Experiment,
    revision: &str,
    focus: Option<&HistoryTarget>,
) -> Option<Pick> {
    let history = experiment.history.as_ref()?;
    let digest = match history {
        HistoryProjection::Available(record) => record.provenance.history.sha256.as_str(),
        HistoryProjection::Unavailable { .. } => "",
    };
    let focus = focus.filter(|target| {
        declared_history(experiment).is_some_and(|record| target.matches(experiment, record))
    });
    ui.push_id(
        (
            "experiment-history",
            &experiment.node,
            &experiment.id,
            digest,
        ),
        |ui| {
            let open_id = ui.make_persistent_id("open");
            let mut open =
                focus.is_some() || ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or_default());
            if reveal_focus(ui.button(if open {
                l.t("Hide declared history", "Ukryj zadeklarowaną historię")
            } else {
                l.t("Show declared history", "Pokaż zadeklarowaną historię")
            }))
            .clicked()
            {
                open = !open;
            }
            ui.data_mut(|d| d.insert_temp(open_id, open));
            let mut selected = None;
            if open {
                card(
                    ui,
                    l.t(
                        "Declared experiment history",
                        "Zadeklarowana historia eksperymentu",
                    ),
                    |ui| match history {
                        HistoryProjection::Available(record) => {
                            selected = available(ui, l, experiment, revision, record, focus);
                        }
                        HistoryProjection::Unavailable { reason, .. } => {
                            ui.colored_label(
                                theme::AMBER(),
                                l.t(
                                    "Declared history unavailable",
                                    "Zadeklarowana historia jest niedostępna",
                                ),
                            );
                            ui.label(reason);
                        }
                    },
                );
            }
            selected
        },
    )
    .inner
}

fn available(
    ui: &mut Ui,
    l: Lang,
    experiment: &Experiment,
    revision: &str,
    record: &AuthoredHistory,
    focus: Option<&HistoryTarget>,
) -> Option<Pick> {
    let e = &experiment.evaluation;
    ui.strong(l.t("Synthetic history", "Historia syntetyczna"));
    ui.weak(l.t(
        "Listed milestones have no recorded dates. These are authored declarations and views of one verified dataset.",
        "Kamienie milowe nie mają zapisanych dat. To deklaracje autora i widoki jednego zweryfikowanego zbioru danych.",
    ));
    ui.label(format!(
        "{}/{} · {} · {}@{} · {}@{}",
        e.scope.lab,
        e.scope.project,
        record.artifact_experiment,
        record.claim,
        e.claim.revision,
        e.dataset.alias,
        e.dataset.revision,
    ));

    if disclosure(
        ui,
        "history-sources",
        l.t("History sources", "Źródła historii"),
    ) {
        ui.label(format!("{} · {}", experiment.node, experiment.repo));
        identifier(ui, l.t("Source revision", "Wersja źródła"), revision);
        for artifact in [
            &record.provenance.history,
            &record.provenance.contract,
            &record.provenance.dataset,
        ] {
            ui.push_id(&artifact.path, |ui| {
                ui.label(&artifact.path);
                identifier(ui, "SHA-256", &artifact.sha256);
                identifier(ui, l.t("Source stamp", "Skrót źródłowy"), &artifact.stamp);
                ui.weak(format!("{} B", artifact.bytes));
            });
        }
    }

    let page_key = "history-milestones";
    ui.strong(format!(
        "{} · {}",
        l.t(
            "Milestones in listed order",
            "Kamienie milowe w kolejności z pliku"
        ),
        record.milestones.len()
    ));
    if let Some(target) = focus {
        let rank = record
            .runs
            .iter()
            .find(|run| run.id == target.run)
            .and_then(|run| {
                record
                    .milestones
                    .iter()
                    .position(|milestone| milestone.id == run.at)
            });
        if let Some(rank) = rank {
            show_item(ui, page_key, rank);
        }
    }

    let mut selected = None;
    for milestone in &record.milestones[page(ui, l, page_key, record.milestones.len())] {
        ui.push_id(&milestone.id, |ui| {
            ui.strong(format!("{} · {}", milestone.id, milestone.status));
            excerpt(
                ui,
                &milestone.text,
                l.t("Show full milestone", "Pokaż cały kamień milowy"),
                l.t("Hide full milestone", "Zwiń kamień milowy"),
            );
            for revision in record
                .revision_history
                .iter()
                .filter(|rev| rev.from == milestone.id)
            {
                ui.label(format!(
                    "{} · {}@{} · {}",
                    l.t("Authored scope", "Zadeklarowany zakres"),
                    record.claim,
                    revision.revision,
                    revision.scope
                ));
                if revision.revision != e.claim.revision {
                    ui.weak(l.t(
                        "Exact statement for this revision is unavailable.",
                        "Dokładna treść tezy z tej rewizji jest niedostępna.",
                    ));
                }
            }
            for run in record.runs.iter().filter(|run| run.at == milestone.id) {
                ui.push_id(&run.id, |ui| {
                    let restore = focus.is_some_and(|target| target.run == run.id);
                    if let Some(next) = run_row(ui, l, experiment, run, restore) {
                        selected = Some(Pick {
                            target: HistoryTarget::new(experiment, record, &run.id),
                            focus: next,
                        });
                    }
                });
            }
        });
        ui.separator();
    }

    if disclosure(
        ui,
        "history-relations",
        l.t("Declared relations", "Zadeklarowane relacje"),
    ) {
        for relation in &record.relations[page(ui, l, "relations", record.relations.len())] {
            ui.label(format!(
                "{} · {} · {}",
                relation.source, relation.role, relation.target
            ));
            ui.weak(&relation.qualification);
            if relation.role == "tests" {
                ui.weak(l.t(
                    "The hypothesis target is unavailable in this history.",
                    "Cel hipotezy jest niedostępny w tej historii.",
                ));
            }
        }
    }
    selected
}

fn run_row(
    ui: &mut Ui,
    l: Lang,
    experiment: &Experiment,
    run: &AuthoredRun,
    restore_focus: bool,
) -> Option<ExperimentFocus> {
    ui.label(format!("{} · {} · {}", run.id, run.finding, run.view));
    shared_inputs(ui, l, run);
    run_destination(ui, l, experiment, run, restore_focus)
}

fn shared_inputs(ui: &mut Ui, l: Lang, run: &AuthoredRun) {
    if let Some(shared) = &run.shared_inputs {
        ui.weak(format!(
            "{} · {shared}",
            l.t("Declared shared inputs", "Zadeklarowane wspólne wejścia")
        ));
    }
}

fn run_destination(
    ui: &mut Ui,
    l: Lang,
    experiment: &Experiment,
    run: &AuthoredRun,
    restore_focus: bool,
) -> Option<ExperimentFocus> {
    let Some((view, focus)) = run_focus(experiment, run) else {
        unavailable_view(ui, l);
        return None;
    };
    ui.weak(
        if let (Some(n), Some(total)) = (
            view.coverage.grid_points_in_view,
            view.coverage.grid_points_declared,
        ) {
            format!(
                "{} · {n} / {total}",
                l.t("Verified view coverage", "Zweryfikowane pokrycie widoku")
            )
        } else {
            format!(
                "{} · {}",
                l.t("Verified view rows", "Zweryfikowane wiersze widoku"),
                view.coverage.samples
            )
        },
    );
    let label = if let Some(sample) = &run.sample {
        format!(
            "{} · {} · {sample}",
            l.t("Open sample", "Otwórz próbkę"),
            run.view
        )
    } else {
        format!("{} · {}", l.t("Open view", "Otwórz widok"), run.view)
    };
    let action = look::button(ui, &label, look::ButtonStyle::Soft);
    if restore_focus {
        action.request_focus();
        action.scroll_to_me(None);
    }
    action.clicked().then_some(focus)
}

fn run_focus<'a>(
    experiment: &'a Experiment,
    run: &AuthoredRun,
) -> Option<(&'a pulse::rules::View, ExperimentFocus)> {
    let e = &experiment.evaluation;
    let view = e.views.get(&run.view)?;
    let rank = match &run.sample {
        Some(id) => {
            e.samples.get(id)?;
            Some(view.ids.iter().position(|candidate| candidate == id)?)
        }
        None => None,
    };
    Some((
        view,
        ExperimentFocus {
            id: experiment.id.clone(),
            view: run.view.clone(),
            sample: run.sample.clone(),
            rank,
        },
    ))
}

fn unavailable_view(ui: &mut Ui, l: Lang) {
    ui.colored_label(
        theme::AMBER(),
        l.t(
            "Exact view or sample unavailable",
            "Dokładny widok lub próbka są niedostępne",
        ),
    );
}
