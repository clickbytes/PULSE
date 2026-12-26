//! The map of one claim: experiment, data, run, result, claim and tested hypothesis, one line
//! per declared result.
use super::page_sections;
use super::{workbench::ClaimKey, *};
use crate::solution::look;
use pulse::solution::experiment::{history::AuthoredRelation, Experiment};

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

/// The relations of the history file that say what this version of the claim tests.
pub(super) fn test_relations<'a>(
    experiment: &'a Experiment,
) -> impl Iterator<Item = &'a AuthoredRelation> + 'a {
    let claim = ClaimKey::new(experiment).label();
    claim_compare::declared(experiment)
        .into_iter()
        .flat_map(|record| &record.relations)
        .filter(move |relation| relation.role == "tests" && relation.source == claim)
}

/// What the history file says that this version of the claim tests, each once.
pub(super) fn tested(experiment: &Experiment) -> Vec<&str> {
    let mut found = Vec::new();
    for relation in test_relations(experiment) {
        let target = relation.target.as_str();
        if !found.contains(&target) {
            found.push(target);
        }
    }
    found
}

/// The key of the record in the project of this experiment that writes down `id`.
pub(super) fn written<'a>(
    w: &'a SolutionView,
    experiment: &Experiment,
    id: &str,
) -> Option<&'a str> {
    w.view
        .documents
        .iter()
        .find(|(_, doc)| doc.node == experiment.node && doc.id == id)
        .map(|(key, _)| key.as_str())
}

/// The page of what the claim tests; a hypothesis the history only names has none. The drawing
/// and the summary both ask this.
pub(super) fn tested_page(w: &SolutionView, experiment: &Experiment, id: &str) -> Option<Page> {
    let record = written(w, experiment, id)?;
    explorer::open_page(w, &TreeTarget::Document(record.to_owned()))
}

/// The name the history file gives the experiment, or else the lab's.
fn experiment_id(experiment: &Experiment) -> &str {
    claim_compare::declared(experiment).map_or(&experiment.id, |record| &record.artifact_experiment)
}

/// The lines of the summary that are not about one result: the experiment behind the runs and
/// what the claim tests. A map with many results has no picture, so they are said here.
fn around(
    b: &mut Board<'_>,
    ui: &mut Ui,
    experiment: &Experiment,
    paths: &[Path],
    claim_label: &str,
) {
    let l = b.l;
    let w = b.w;
    let runs: Vec<&str> = paths
        .iter()
        .filter_map(|path| path.run.as_ref().map(|(id, _, _)| id.as_str()))
        .collect();
    if !runs.is_empty() {
        look::hairline(ui);
        ui.push_id("map-experiment", |ui| {
            ui.horizontal_wrapped(|ui| {
                let words = format!(
                    "{} {}",
                    l.t("Experiment", "Eksperyment"),
                    experiment_id(experiment)
                );
                let target = TreeTarget::Experiment(experiment.id.clone());
                match explorer::open_page(w, &target) {
                    Some(page) => claim_compare::link(b, ui, &words, page),
                    None => {
                        ui.label(words);
                    }
                }
                ui.label(l.t("describes", "opisuje"));
                ui.weak("→");
                ui.weak(runs.join(", "));
            });
        });
    }
    let key = ClaimKey::new(experiment);
    for target in tested(experiment) {
        look::hairline(ui);
        ui.push_id(("map-tests", target), |ui| {
            ui.horizontal_wrapped(|ui| {
                claim_compare::link(b, ui, claim_label, Page::Claim(key.clone()));
                ui.label(l.t("tests", "testuje"));
                ui.weak("→");
                let words = format!("{} {target}", l.t("Hypothesis", "Hipoteza"));
                match tested_page(w, experiment, target) {
                    Some(page) => claim_compare::link(b, ui, &words, page),
                    None => {
                        ui.label(words);
                        ui.weak(l.t("not written down", "nie zapisana"));
                    }
                }
            });
        });
    }
}

/// Why a hypothesis the history only names opens nothing.
pub(super) fn unwritten(l: Lang) -> &'static str {
    l.t(
        "Not written down: the history only names it, so there is no page to open.",
        "Nie ma zapisu: historia tylko to wymienia, więc nie ma strony do otwarcia.",
    )
}

/// What the row above the drawing has chosen; kept while the window is open, like zoom and pan.
#[derive(Clone, Copy)]
struct Chosen {
    /// The map of what affects what: the data joined to the results, no experiment and runs.
    affects: bool,
    /// Only the claim and what is joined to it.
    only: bool,
}

/// The height of the row above the drawing: that of the choice of maps.
const ROW: f32 = 31.0;

/// The two maps and the switch, when there is a drawing, and the way to the history.
fn toolbar(b: &mut Board<'_>, ui: &mut Ui, experiment: &Experiment, drawn: bool) -> Chosen {
    let l = b.l;
    let id = ui.make_persistent_id(("map-affects", &experiment.id));
    let beside = ui.make_persistent_id(("map-neighbours", &experiment.id));
    let mut chosen = Chosen {
        affects: ui.data(|data| data.get_temp(id)).unwrap_or_default(),
        only: ui.data(|data| data.get_temp(beside)).unwrap_or_default(),
    };
    // The switch stands at the right edge; the two maps and the history before it.
    ui.scope(|ui| {
        let usual = ui.spacing().interact_size.y;
        ui.spacing_mut().interact_size.y = ROW;
        look::row::strip_with_end(
            ui,
            |ui| {
                // The choice makes its own lines of the usual height; a taller one would grow it
                // past the row and leave the switch above its middle.
                ui.spacing_mut().interact_size.y = usual;
                if drawn {
                    let maps = [
                        l.t("Results and data", "Wyniki i dane"),
                        l.t("What affects what", "Co na co wpływa"),
                    ];
                    let on = usize::from(chosen.affects);
                    if let Some(picked) = look::segmented(ui, &maps, on) {
                        chosen.affects = picked == 1;
                        ui.data_mut(|data| data.insert_temp(id, chosen.affects));
                    }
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
            },
            |ui| {
                if !drawn {
                    return;
                }
                let words = if chosen.only {
                    l.t("Show all", "Pokaż wszystko")
                } else {
                    l.t("Direct neighbours only", "Tylko bezpośrednie sąsiedztwo")
                };
                if look::toggle_button(ui, words, chosen.only).clicked() {
                    chosen.only = !chosen.only;
                    ui.data_mut(|data| data.insert_temp(beside, chosen.only));
                }
            },
        );
    });
    chosen
}

/// How a result stands to the claim, in the words of the window's language.
fn role_words(l: Lang, role: &str) -> &str {
    match role {
        "supports" => l.t("supports", "wspiera"),
        "challenges" => l.t("disagrees", "nie zgadza się"),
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
    // One map needs no code over it: the page and Details name the claim.
    if !whose.is_empty() {
        ui.strong(format!("{}{whose}", key.label()));
    }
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
        // What the claim tests does not depend on a result.
        around(b, ui, experiment, &paths, &claim_label);
        return;
    }
    // More results than this would be drawn over one another.
    let drawn = paths.len() <= 3;
    let chosen = toolbar(b, ui, experiment, drawn);
    if drawn {
        picture::draw(b, ui, experiment, &paths, chosen);
    }
    ui.weak(l.t(
        "These links are only described in the history file.",
        "Te powiązania są tylko opisane w pliku historii.",
    ));
    page_sections::section(
        ui,
        &format!("{}{whose}", l.t("Summary", "Podsumowanie")),
        crate::icons::Icon::Evidence,
    );
    look::label(ui, &format!("{}{whose}", l.t("Summary", "Podsumowanie")));
    around(b, ui, experiment, &paths, &claim_label);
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
