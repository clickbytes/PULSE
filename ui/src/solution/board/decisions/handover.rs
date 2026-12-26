//! "Ready to hand over?": what in this read still stands open, project by project.
use super::*;
use crate::icons::Icon;
use experiment::Experiment;

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let (l, w) = (b.l, b.w);
    let mut projects: Vec<(&String, Vec<&Experiment>)> = Vec::new();
    for experiment in w.view.experiments.values() {
        if !b.scope.contains(&experiment.node) {
            continue;
        }
        match projects
            .iter_mut()
            .find(|(node, _)| **node == experiment.node)
        {
            Some((_, members)) => members.push(experiment),
            None => projects.push((&experiment.node, vec![experiment])),
        }
    }
    if projects.is_empty() {
        return;
    }
    let tasks = b.tasks.map(|tasks| tasks.all());
    let rows = problems::cached(ui, w, tasks, b.staleness, l);
    let range = widgets::page(ui, l, "handover", projects.len());
    for (node, experiments) in &projects[range] {
        let claims: Vec<_> = experiments
            .iter()
            .map(|experiment| {
                let claim = &experiment.evaluation.claim;
                format!(
                    "{} {}, {} {}",
                    l.t("claim", "teza"),
                    claim.alias,
                    l.t("version", "wersja"),
                    claim.revision
                )
            })
            .collect();
        let of = |family| {
            rows.iter()
                .filter(|row| row.family == family && row.projects.contains(*node))
                .collect::<Vec<_>>()
        };
        let decisions = of(problems::Family::Decision);
        let gaps = of(problems::Family::Record);
        let open = !decisions.is_empty() || !gaps.is_empty();
        ui.push_id(("handover", node), |ui| {
            let head = format!(
                "{} · {} · {}",
                l.t("Ready to hand over?", "Gotowe do przekazania?"),
                b.title(node),
                claims.join(", ")
            );
            let (words, ink) = if open {
                (l.t("not ready", "niegotowe"), look::Ink::Amber)
            } else {
                (
                    l.t("nothing open found", "nie znaleziono otwartych spraw"),
                    look::Ink::Muted,
                )
            };
            item(
                ui,
                Icon::Queue,
                look::Ink::Muted,
                Some((words, ink)),
                |ui| {
                    ui.strong(head);
                },
            );
            if !decisions.is_empty() {
                let words = match decisions.len() {
                    1 => l
                        .t("1 thing needs your decision", "1 sprawa do twojej decyzji")
                        .to_owned(),
                    n if l.0 => format!("Spraw do twojej decyzji: {n}"),
                    n => format!("{n} things need your decision"),
                };
                item(ui, Icon::Alert, look::Ink::Amber, None, |ui| {
                    ui.label(words);
                });
            }
            if !gaps.is_empty() {
                let titles: Vec<_> = gaps.iter().map(|row| row.title.as_str()).collect();
                item(ui, Icon::Alert, look::Ink::Amber, None, |ui| {
                    ui.label(format!(
                        "{}: {}",
                        l.t(
                            "Gaps in the record that stay open",
                            "Braki w zapisie, które zostają"
                        ),
                        gaps.len()
                    ))
                    .on_hover_text(titles.join("\n"));
                });
            }
            described(ui, l, experiments);
            if !open {
                ui.weak(l.t(
                    "That does not show the claim holds.",
                    "To nie dowodzi, że teza jest prawdziwa.",
                ));
            }
            if !decisions.is_empty() {
                ui.label(l.t("Waiting for your decision", "Czeka na twoją decyzję"));
            }
            let waits = l.t("needs your decision", "wymaga twojej decyzji");
            for row in &decisions {
                let pill = Some((waits, look::Ink::Claim));
                item(ui, Icon::Alert, look::Ink::Amber, pill, |ui| {
                    match &row.page {
                        Ok(page) => b.utility_link(ui, Panel::Decisions, &row.title, page.clone()),
                        Err(_) => {
                            ui.label(&row.title);
                        }
                    }
                });
            }
        });
    }
}

/// A row of the list: a sign, the words, and a pill at the right.
fn item(
    ui: &mut Ui,
    icon: Icon,
    ink: look::Ink,
    pill: Option<(&str, look::Ink)>,
    words: impl FnOnce(&mut Ui),
) {
    look::row::line(
        ui,
        |ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(15.0, 15.0), egui::Sense::hover());
            if matches!(icon, Icon::Alert) {
                look::sign::sign(ui, rect, look::sign::Sign::Warning, ink.color());
            } else {
                crate::icons::paint(ui, icon, rect, ink.color());
            }
            words(ui);
        },
        |ui| {
            if let Some((words, ink)) = pill {
                look::pill(ui, words, ink);
            }
        },
    );
}

/// The results the history file names, whose runs PULSE did not see.
fn described(ui: &mut Ui, l: Lang, experiments: &[&Experiment]) {
    let results: Vec<&str> = experiments
        .iter()
        .flat_map(|experiment| lineage::experiment_runs(experiment))
        .map(|(run, _)| run.finding.as_str())
        .collect();
    if results.is_empty() {
        return;
    }
    let line = format!(
        "{}: {}. {}",
        l.t("Results in the history file", "Wyniki w pliku historii"),
        results.join(", "),
        l.t(
            "Their runs are only described.",
            "Ich przebiegi są tylko opisane."
        )
    );
    item(ui, Icon::History, look::Ink::Muted, None, |ui| {
        ui.label(line);
        let words = l.t("only described", "tylko opisane");
        look::origin(ui, look::Origin::Declared, words);
    });
}
