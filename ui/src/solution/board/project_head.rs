//! The head of a project page: what is over its limit, what waits for the person, and what the
//! project is built from. The declared records follow below it.
use super::*;
use pulse::{
    command::{ExperimentFocus, Location},
    rules::SampleInput,
    solution::experiment::Experiment,
};

#[cfg(test)]
mod tests;

/// Items waiting for a decision that are listed before the rest is left to the panel.
const DECISIONS: usize = 5;

#[allow(clippy::large_enum_variant)] // one value per frame; boxing buys nothing
pub(super) enum Choice {
    Open(Page, egui::Id),
    Attention,
}

pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    rows: &[problems::Row],
    project: &str,
) -> Option<Choice> {
    let experiments: Vec<_> = w
        .view
        .experiments
        .values()
        .filter(|experiment| experiment.node == project)
        .collect();
    let mut choice = None;
    for experiment in &experiments {
        disputed(ui, l, experiment);
    }
    for experiment in &experiments {
        ui.push_id(("over", &experiment.id), |ui| {
            over(ui, l, experiment, &mut choice)
        });
    }
    decisions(ui, l, rows, project, &mut choice);
    built_from(ui, l, w, &experiments, &mut choice);
    files(ui, l, w, project, &mut choice);
    choice
}

fn link(ui: &mut Ui, label: &str, page: Page, choice: &mut Option<Choice>) {
    let response = widgets::reveal_focus(ui.link(label));
    if response.clicked() {
        *choice = Some(Choice::Open(page, response.id));
    }
}

/// The claim's state in words, only where a declared result challenges it.
fn disputed(ui: &mut Ui, l: Lang, experiment: &Experiment) {
    if lineage::claim_findings(experiment).all(|relation| relation.role != "challenges") {
        return;
    }
    let claim = &experiment.evaluation.claim;
    ui.colored_label(
        theme::AMBER(),
        format!(
            "{}, {} {}: {}",
            claim.alias,
            l.t("version", "wersja"),
            claim.revision,
            l.t("a result disagrees", "jeden wynik się nie zgadza")
        ),
    );
}

fn files(ui: &mut Ui, l: Lang, w: &SolutionView, project: &str, choice: &mut Option<Choice>) {
    let Some(node) = w.manifest.nodes.iter().find(|node| node.id == project) else {
        return;
    };
    let mut shown = BTreeSet::new();
    for binding in &node.bindings {
        if !shown.insert((&binding.repo, &binding.root)) {
            continue;
        }
        let target =
            TreeTarget::Binding(project.into(), binding.repo.clone(), binding.root.clone());
        if let Some(page) = explorer::open_page(w, &target) {
            let label = format!("{}: {}", l.t("Show its files", "Pokaż pliki"), binding.repo);
            link(ui, &label, page, choice);
        }
    }
}

fn over(ui: &mut Ui, l: Lang, experiment: &Experiment, choice: &mut Option<Choice>) {
    let samples = &experiment.evaluation.samples;
    let exceeding: Vec<_> = samples
        .iter()
        .filter(|(_, sample)| sample.exceeds)
        .collect();
    if exceeding.is_empty() {
        return;
    }
    let title = if l.0 {
        format!("Punkty ponad limitem: {}", exceeding.len())
    } else if exceeding.len() == 1 {
        "1 point is over the limit".to_owned()
    } else {
        format!("{} points are over the limit", exceeding.len())
    };
    card(ui, &title, |ui| {
        ui.label(&experiment.evaluation.claim.text);
        let range = widgets::page(ui, l, "project-over", exceeding.len());
        for (id, sample) in &exceeding[range] {
            let line = match sample.input {
                SampleInput::Budget {
                    latency_ms,
                    limit_ms,
                } => format!(
                    "{id}: {} {latency_ms} ms, {} {limit_ms} ms",
                    l.t("took", "trwało"),
                    l.t("allowed", "dozwolone")
                ),
                SampleInput::Exponential { .. } => format!(
                    "{id}: {} {}, {} {} {}",
                    l.t("differs by", "różni się o"),
                    widgets::residuals::signed(sample.value, experiment.evaluation.method.unit()),
                    l.t("allowed", "dozwolone"),
                    experiment.evaluation.threshold,
                    experiment.evaluation.method.unit()
                ),
            };
            match point(experiment, id) {
                Some(page) => link(ui, &line, page, choice),
                None => {
                    ui.label(line);
                }
            }
        }
        let within = samples.len() - exceeding.len();
        ui.weak(format!(
            "{}: {within}",
            l.t(
                "Other points within the limit",
                "Pozostałe punkty w granicach"
            )
        ));
    });
}

/// The data page at one point, in the widest view that holds it.
fn point(experiment: &Experiment, sample: &str) -> Option<Page> {
    let (view, rank) = experiment
        .evaluation
        .views
        .iter()
        .filter_map(|(name, view)| {
            let rank = view.ids.iter().position(|id| id == sample)?;
            Some((view.ids.len(), name, rank))
        })
        .max_by_key(|(size, ..)| *size)
        .map(|(_, name, rank)| (name, rank))?;
    Some(Page::Workspace(
        PageKind::Data,
        Location {
            node: experiment.node.clone(),
            experiment: Some(ExperimentFocus {
                id: experiment.id.clone(),
                view: view.clone(),
                sample: Some(sample.to_owned()),
                rank: Some(rank),
            }),
            ..Default::default()
        },
    ))
}

fn decisions(
    ui: &mut Ui,
    l: Lang,
    rows: &[problems::Row],
    project: &str,
    choice: &mut Option<Choice>,
) {
    let (missing, waiting): (Vec<_>, Vec<_>) = rows
        .iter()
        .filter(|row| row.projects.contains(project))
        .partition(|row| row.family == problems::Family::Record);
    card(
        ui,
        l.t("Needs your decision", "Wymaga Twojej decyzji"),
        |ui| {
            if waiting.is_empty() {
                ui.weak(l.t(
                    "Nothing is waiting for your decision",
                    "Nic nie czeka na Twoją decyzję",
                ));
            }
            for row in waiting.iter().take(DECISIONS) {
                ui.push_id(&row.id, |ui| match &row.page {
                    Ok(page) => link(ui, &row.title, page.clone(), choice),
                    Err(_) => {
                        ui.label(&row.title);
                    }
                });
            }
            if waiting.len() > DECISIONS || !missing.is_empty() {
                let label = format!(
                    "{}: {}",
                    l.t(
                        "Show all, with the pieces of missing information",
                        "Pokaż wszystko, z brakującymi informacjami"
                    ),
                    missing.len()
                );
                if widgets::reveal_focus(ui.button(label)).clicked() {
                    *choice = Some(Choice::Attention);
                }
            }
        },
    );
}

fn built_from(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    experiments: &[&Experiment],
    choice: &mut Option<Choice>,
) {
    if experiments.is_empty() {
        return;
    }
    card(
        ui,
        l.t("What it is built from", "Z czego jest zbudowany"),
        |ui| {
            let range = widgets::page(ui, l, "project-built-from", experiments.len());
            for experiment in &experiments[range] {
                ui.push_id(&experiment.id, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let label = format!(
                            "{} · {}: {}",
                            experiment.dataset.path,
                            l.t("points", "punkty"),
                            experiment.evaluation.samples.len()
                        );
                        let target = TreeTarget::Dataset(experiment.id.clone());
                        match explorer::open_page(w, &target) {
                            Some(page) => link(ui, &label, page, choice),
                            None => {
                                ui.label(label);
                            }
                        }
                        ui.weak(format!(
                            "{} · {}",
                            experiment.repo,
                            l.t("folder found", "folder znaleziony")
                        ));
                    });
                });
            }
        },
    );
}
