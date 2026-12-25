//! The map of one claim: data, run, result and claim, one line per declared result.
use super::page_sections;
use super::{workbench::ClaimKey, *};
use crate::solution::look;
use pulse::solution::experiment::Experiment;

mod picture;
#[cfg(test)]
mod tests;

#[derive(Debug)]
pub(super) struct Path {
    pub finding: String,
    pub role: String,
    pub qualification: String,
    /// The run, the points it looked at and its page.
    pub run: Option<(String, usize, Page)>,
}

pub(super) fn paths(experiment: &Experiment) -> Vec<Path> {
    let key = ClaimKey::new(experiment);
    lineage::claim_findings(experiment)
        .map(|relation| {
            let run = lineage::experiment_runs(experiment)
                .find(|(run, _)| run.finding == relation.source)
                .and_then(|(run, target)| {
                    let view = experiment.evaluation.views.get(&run.view)?;
                    Some((
                        run.id.clone(),
                        view.ids.len(),
                        Page::Run(key.clone(), target),
                    ))
                });
            Path {
                finding: relation.source.clone(),
                role: relation.role.clone(),
                qualification: relation.qualification.clone(),
                run,
            }
        })
        .collect()
}

/// How a result stands to the claim, in the words of the window's language.
fn role_words(l: Lang, role: &str) -> &str {
    match role {
        "supports" => l.t("supports", "wspiera"),
        "challenges" => l.t("challenges", "podważa"),
        other => other,
    }
}

/// The maps of every claim at a project, or in the whole lab. Returns how many were drawn.
pub(super) fn show_scope(b: &mut Board<'_>, ui: &mut Ui, node: &str) -> usize {
    let w = b.w;
    let lab = w
        .manifest
        .nodes
        .iter()
        .any(|held| held.id == node && held.kind == Kind::Group);
    let found: Vec<_> = w
        .view
        .experiments
        .values()
        .filter(|experiment| lab || experiment.node == node)
        .collect();
    for experiment in &found {
        // With several maps on one page each says whose it is.
        let whose = w
            .manifest
            .nodes
            .iter()
            .find(|held| found.len() > 1 && held.id == experiment.node)
            .map_or_else(String::new, |held| format!(" · {}", held.name));
        ui.push_id(("map-of", &experiment.id), |ui| {
            draw(b, ui, experiment, &whose)
        });
    }
    found.len()
}

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui, experiment: &Experiment) {
    draw(b, ui, experiment, "");
}

fn draw(b: &mut Board<'_>, ui: &mut Ui, experiment: &Experiment, whose: &str) {
    let l = b.l;
    let w = b.w;
    let key = ClaimKey::new(experiment);
    let claim = &experiment.evaluation.claim;
    let claim_label = format!(
        "{} {}, {} {}",
        l.t("Claim", "Teza"),
        claim.alias,
        l.t("version", "wersja"),
        claim.revision
    );
    page_sections::section(
        ui,
        &format!("{}{whose}", l.t("Map of connections", "Mapa powiązań")),
        crate::icons::Icon::Relations,
    );
    ui.strong(format!("{}{whose}", key.label()));
    let data = explorer::open_page(w, &TreeTarget::Dataset(experiment.id.clone()));
    let data_label = format!(
        "{} {}",
        l.t("Data set", "Zbiór danych"),
        experiment.evaluation.dataset.alias
    );
    let paths = paths(experiment);
    if paths.is_empty() {
        ui.label(l.t(
            "No declared findings for this revision.",
            "Brak zadeklarowanych wyników dla tej rewizji.",
        ));
        return;
    }
    ui.weak(l.t(
        "These links are only described in the history file.",
        "Te powiązania są tylko opisane w pliku historii.",
    ));
    // More results than this would be drawn over one another.
    if paths.len() <= 3 {
        picture::draw(b, ui, experiment, &paths);
    }
    // The claim page offers the history on the same condition: the experiment has one.
    if experiment.history.is_some() {
        let words = l.t("History of this claim", "Historia tej tezy");
        let response = look::button_with_icon(
            ui,
            crate::icons::Icon::Clock,
            words,
            look::ButtonStyle::Soft,
        );
        if response.clicked() {
            let location = claim_compare::location(experiment);
            let page = Page::Workspace(PageKind::History, location);
            b.page_out = Some((page, response.id));
        }
    }
    page_sections::section(
        ui,
        &format!("{}{whose}", l.t("Summary", "Podsumowanie")),
        crate::icons::Icon::Evidence,
    );
    look::label(ui, &format!("{}{whose}", l.t("Summary", "Podsumowanie")));
    for path in paths {
        look::hairline(ui);
        ui.push_id(("map-path", &path.finding), |ui| {
            ui.horizontal_wrapped(|ui| {
                if let Some(page) = &data {
                    claim_compare::link(b, ui, &data_label, page.clone());
                    ui.weak("→");
                }
                if let Some((run, points, page)) = &path.run {
                    let label = format!("{} {run}", l.t("Run", "Przebieg"));
                    claim_compare::link(b, ui, &label, page.clone());
                    ui.weak(format!("{points} {} →", l.t("points", "punktów")));
                }
                let response = widgets::reveal_focus(ui.link(&path.finding));
                if response.clicked() {
                    b.page_out = Some((
                        Page::Finding(key.clone(), path.finding.clone()),
                        response.id,
                    ));
                }
                ui.label(role_words(l, &path.role));
                ui.weak(&path.qualification);
                ui.weak("→");
                claim_compare::link(b, ui, &claim_label, Page::Claim(key.clone()));
            });
        });
    }
}
