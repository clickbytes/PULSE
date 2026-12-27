//! The head of a project page: the question, what is claimed, what waits for the person, how it
//! is tested and what it is built from. The declared records follow below it.
use super::page_sections::section;
use super::*;
use crate::icons::Icon;
use crate::solution::look::{
    self,
    columns::{columns, Width},
};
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
    question(ui, l, w, project, &mut choice);
    claimed(ui, l, w, project, &experiments, &mut choice);
    let said = only_points_wait(rows, project, &experiments);
    if said {
        data_says(ui, l, &experiments, &mut choice);
    }
    let gone = missing_folder::folder_missing(w, project);
    decisions(ui, l, rows, project, (said, gone), &mut choice);
    let halves = [Width::Share(1.0), Width::Share(1.0)];
    columns(ui, &halves, 18.0, |ui, column| {
        if column == 0 {
            tested(ui, l, w, project);
        } else {
            built_from(ui, l, w, project, &experiments, &mut choice);
            folders(ui, l, w, project, &mut choice);
            files(ui, l, w, project, &mut choice);
        }
    });
    if !said {
        for experiment in &experiments {
            if points_wait(rows, project, experiment) {
                continue;
            }
            ui.push_id(("over", &experiment.id), |ui| {
                over(ui, l, experiment, &mut choice)
            });
        }
    }
    choice
}

/// Whether every point over the limit is already a row of "Needs your decision".
fn points_wait(rows: &[problems::Row], project: &str, experiment: &Experiment) -> bool {
    let shown: BTreeSet<_> = rows
        .iter()
        .filter(|row| row.projects.contains(project))
        .filter(|row| row.family != problems::Family::Record)
        .take(DECISIONS)
        .map(|row| row.id.as_str())
        .collect();
    let samples = experiment.evaluation.samples.iter();
    samples
        .filter(|(_, sample)| sample.exceeds)
        .all(|(id, _)| shown.contains(format!("over:{}:{id}", experiment.id).as_str()))
}

/// Whether there are points over the limit and nothing else waits for a decision: the points
/// then stand for the decisions, each one a link.
fn only_points_wait(rows: &[problems::Row], project: &str, experiments: &[&Experiment]) -> bool {
    let points: BTreeSet<_> = experiments
        .iter()
        .flat_map(|experiment| {
            let samples = experiment.evaluation.samples.iter();
            samples
                .filter(|(_, sample)| sample.exceeds)
                .map(move |(id, _)| format!("over:{}:{id}", experiment.id))
        })
        .collect();
    !points.is_empty()
        && rows
            .iter()
            .filter(|row| row.projects.contains(project))
            .filter(|row| row.family != problems::Family::Record)
            .all(|row| points.contains(&row.id))
}

fn data_says(ui: &mut Ui, l: Lang, experiments: &[&Experiment], choice: &mut Option<Choice>) {
    let title = l.t("What the data says", "Co mówią dane");
    section(ui, title, Icon::Check);
    look::card(ui, Some(Icon::Check), title, None, |ui| {
        for experiment in experiments {
            ui.push_id(("says", &experiment.id), |ui| {
                if experiment.evaluation.samples.values().any(|s| s.exceeds) {
                    over_lines(ui, l, experiment, choice);
                }
            });
        }
    });
}

/// The folders of the project and whether each is here.
fn folders(ui: &mut Ui, l: Lang, w: &SolutionView, project: &str, choice: &mut Option<Choice>) {
    let Some(node) = w.manifest.nodes.iter().find(|node| node.id == project) else {
        return;
    };
    let mut shown = BTreeSet::new();
    for binding in &node.bindings {
        if !shown.insert((&binding.repo, &binding.root)) {
            continue;
        }
        let found = explorer::binding_availability(w, &binding.repo, &binding.root);
        let target =
            TreeTarget::Binding(project.into(), binding.repo.clone(), binding.root.clone());
        ui.push_id(("folder", &binding.repo, &binding.root), |ui| {
            look::row::line(
                ui,
                |ui| match explorer::open_page(w, &target) {
                    Some(page) => link(ui, &binding.repo, page, choice),
                    None => {
                        ui.label(&binding.repo);
                    }
                },
                |ui| match found {
                    Some(true) => {
                        ui.weak(l.t("found", "znaleziony"));
                    }
                    Some(false) => {
                        ui.colored_label(theme::AMBER(), l.t("not found", "nie znaleziono"));
                    }
                    None => {
                        ui.weak(l.t("not checked", "nie sprawdzono"));
                    }
                },
            );
        });
    }
}

fn heading(ui: &mut Ui, words: &str, icon: Icon) {
    section(ui, words, icon);
    look::label(ui, words);
}

fn exact(ui: &mut Ui, words: &str) {
    ui.add(egui::Label::new(egui::RichText::new(words).strong()).wrap());
}

pub(super) fn question(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    project: &str,
    choice: &mut Option<Choice>,
) {
    let mut asked = BTreeSet::new();
    for reference in &w.manifest.experiments {
        let note = reference.lineage.as_ref();
        let Some(question) = note.and_then(|note| note.question.as_ref()) else {
            continue;
        };
        if reference.node != project || !asked.insert(&question.text) {
            continue;
        }
        if asked.len() == 1 {
            heading(
                ui,
                l.t("The question", "Pytanie"),
                crate::icons::of(crate::icons::Thing::Question),
            );
        }
        exact(ui, &question.text);
        if let Some(words) = &question.summary {
            ui.weak(words);
        }
        let target = TreeTarget::Question(reference.id.clone());
        if let Some(page) = explorer::open_page(w, &target) {
            let words = format!("{} {}", l.t("Question", "Pytanie"), question.id);
            link(ui, &words, page, choice);
        }
    }
}

fn claimed(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    project: &str,
    experiments: &[&Experiment],
    choice: &mut Option<Choice>,
) {
    let unreadable = missing_folder::unreadable(w, project);
    if experiments.is_empty() && !unreadable {
        return;
    }
    heading(
        ui,
        l.t("What is claimed", "Co się twierdzi"),
        crate::icons::of(crate::icons::Thing::Claim),
    );
    if unreadable {
        ui.label(l.t(
            "PULSE cannot read the claim while the folder is missing.",
            "PULSE nie może odczytać tezy, gdy brakuje folderu.",
        ));
    }
    for experiment in experiments {
        ui.push_id(("claimed", &experiment.id), |ui| {
            let claim = &experiment.evaluation.claim;
            exact(ui, &claim.text);
            let words = format!(
                "{} {}, {} {}",
                l.t("Claim", "Teza"),
                claim.alias,
                l.t("version", "wersja"),
                claim.revision
            );
            let page = Page::Claim(workbench::ClaimKey::new(experiment));
            link(ui, &words, page, choice);
        });
    }
}

fn tested(ui: &mut Ui, l: Lang, w: &SolutionView, project: &str) {
    let mut first = true;
    for reference in &w.manifest.experiments {
        let note = reference.lineage.as_ref();
        let Some(protocol) = note.and_then(|note| note.protocol.as_ref()) else {
            continue;
        };
        if reference.node != project {
            continue;
        }
        if std::mem::take(&mut first) {
            heading(
                ui,
                l.t("How it is tested", "Jak się to sprawdza"),
                crate::icons::of(crate::icons::Thing::Experiment),
            );
        }
        exact(ui, &protocol.description);
        if let Some(words) = &reference.summary {
            ui.weak(words);
        }
    }
}

fn link(ui: &mut Ui, label: &str, page: Page, choice: &mut Option<Choice>) {
    let response = widgets::reveal_focus(ui.link(label));
    if response.clicked() {
        *choice = Some(Choice::Open(page, response.id));
    }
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
            let button = look::button(ui, &label, look::ButtonStyle::Soft);
            if button.clicked() {
                *choice = Some(Choice::Open(page, button.id));
            }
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
    card(ui, &over_words(l, exceeding.len()), |ui| {
        over_lines(ui, l, experiment, choice);
    });
}

/// How many points are over the limit, in words.
pub(super) fn over_words(l: Lang, count: usize) -> String {
    if l.0 {
        format!("Punkty ponad limitem: {count}")
    } else if count == 1 {
        "1 point is over the limit".to_owned()
    } else {
        format!("{count} points are over the limit")
    }
}

/// Each point over the limit as a link to it, and how many are within.
fn over_lines(ui: &mut Ui, l: Lang, experiment: &Experiment, choice: &mut Option<Choice>) {
    let samples = &experiment.evaluation.samples;
    let exceeding: Vec<_> = samples
        .iter()
        .filter(|(_, sample)| sample.exceeds)
        .collect();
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
                widgets::residuals::signed(sample.value, "%"),
                l.t("allowed", "dozwolone"),
                experiment.evaluation.threshold,
                "%"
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
    (said, gone): (bool, bool),
    choice: &mut Option<Choice>,
) {
    let (missing, waiting): (Vec<_>, Vec<_>) = rows
        .iter()
        .filter(|row| row.projects.contains(project))
        .partition(|row| row.family == problems::Family::Record);
    let show_all = |ui: &mut Ui, choice: &mut Option<Choice>| {
        let label = format!(
            "{}: {}",
            l.t(
                "Show all, with the pieces of missing information",
                "Pokaż wszystko, z brakującymi informacjami"
            ),
            missing.len()
        );
        if look::button(ui, &label, look::ButtonStyle::Link).clicked() {
            *choice = Some(Choice::Attention);
        }
    };
    // No empty card where the page already says why nothing is listed; the link stays.
    if said || (gone && waiting.is_empty()) {
        if !missing.is_empty() {
            show_all(ui, choice);
        }
        return;
    }
    let title = l.t("Needs your decision", "Wymaga Twojej decyzji");
    section(ui, title, Icon::Alert);
    look::card(ui, Some(Icon::Alert), title, Some(waiting.len()), |ui| {
        if waiting.is_empty() {
            ui.weak(l.t(
                "Nothing is waiting for your decision",
                "Nic nie czeka na Twoją decyzję",
            ));
        }
        for row in waiting.iter().take(DECISIONS) {
            ui.push_id(&row.id, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(theme::ACCENT_TEXT(), "◆");
                    match &row.page {
                        Ok(page) => link(ui, &row.title, page.clone(), choice),
                        Err(_) => {
                            ui.label(&row.title);
                        }
                    }
                });
                if !row.detail.is_empty() {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&row.detail)
                                .size(11.5)
                                .color(theme::TEXT_3()),
                        )
                        .truncate(),
                    );
                }
            });
            look::hairline(ui);
        }
        if waiting.len() > DECISIONS || !missing.is_empty() {
            show_all(ui, choice);
        }
    });
}

fn built_from(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    project: &str,
    experiments: &[&Experiment],
    choice: &mut Option<Choice>,
) {
    // The folders stand in this column, and keep its heading when nothing in them can be read.
    let bound = w
        .manifest
        .nodes
        .iter()
        .any(|node| node.id == project && !node.bindings.is_empty());
    if experiments.is_empty() && !bound {
        return;
    }
    let title = l.t("What it is built from", "Z czego jest zbudowany");
    heading(ui, title, crate::icons::of(crate::icons::Thing::Folder));
    let range = widgets::page(ui, l, "project-built-from", experiments.len());
    for experiment in &experiments[range] {
        ui.push_id(&experiment.id, |ui| {
            look::row::line(
                ui,
                |ui| {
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
                },
                |ui| {
                    ui.weak(l.t("found", "znaleziony"));
                },
            );
        });
    }
}
