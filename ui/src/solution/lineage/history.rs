use super::*;
use experiment::{
    history::{AuthoredHistory, AuthoredRun, HistoryProjection},
    Experiment,
};
use widgets::{card, disclosure, excerpt, page, show_item};

#[derive(Clone)]
pub(in crate::solution) struct HistoryTarget {
    experiment: String,
    run: String,
}

pub(in crate::solution) struct Pick {
    pub target: HistoryTarget,
    pub focus: ExperimentFocus,
}

pub(in crate::solution) fn history(
    ui: &mut Ui,
    l: Lang,
    experiment: &Experiment,
    revision: &str,
    focus: Option<&HistoryTarget>,
) -> Option<Pick> {
    let history = experiment.history.as_ref()?;
    let focus = focus.filter(|target| target.experiment == experiment.id);
    let digest = match history {
        HistoryProjection::Available(record) => record.provenance.history.sha256.as_str(),
        HistoryProjection::Unavailable { .. } => "",
    };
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
                        HistoryProjection::Unavailable { reason } => {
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
            selected.map(|(run, focus)| Pick {
                target: HistoryTarget {
                    experiment: experiment.id.clone(),
                    run,
                },
                focus,
            })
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
) -> Option<(String, ExperimentFocus)> {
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
                        selected = Some((run.id.clone(), next));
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
    if let Some(shared) = &run.shared_inputs {
        ui.weak(format!(
            "{} · {shared}",
            l.t("Declared shared inputs", "Zadeklarowane wspólne wejścia")
        ));
    }

    let Some(view) = experiment.evaluation.views.get(&run.view) else {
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
    let action = reveal_focus(ui.button(label));
    if restore_focus {
        action.request_focus();
        action.scroll_to_me(None);
    }
    if !action.clicked() {
        return None;
    }
    let rank = run
        .sample
        .as_ref()
        .and_then(|id| view.ids.iter().position(|candidate| candidate == id));
    if run.sample.is_some() && rank.is_none() {
        unavailable_view(ui, l);
        return None;
    }
    Some(ExperimentFocus {
        id: experiment.id.clone(),
        view: run.view.clone(),
        sample: run.sample.clone(),
        rank,
    })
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
