//! The map of one claim: data, run, result and claim, one line per declared result.
use super::{workbench::ClaimKey, *};
use pulse::solution::experiment::Experiment;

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

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui, experiment: &Experiment) {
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
    ui.strong(key.label());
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
    for path in paths {
        ui.separator();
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
                ui.label(&path.role);
                ui.weak(&path.qualification);
                ui.weak("→");
                claim_compare::link(b, ui, &claim_label, Page::Claim(key.clone()));
            });
        });
    }
}
