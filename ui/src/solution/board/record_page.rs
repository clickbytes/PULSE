//! Where a declared result or run comes from, how its rule is repeated and what it cannot show.
use super::{formula, workbench::ClaimKey, *};
use crate::solution::look;
use pulse::{
    command::{ExperimentFocus, Location},
    rules::Method,
    solution::experiment::Experiment,
};

#[cfg(test)]
mod tests;

#[derive(Debug)]
pub(super) struct Source {
    pub name: &'static str,
    pub label: String,
    pub page: Option<Page>,
}

#[derive(Debug)]
pub(super) struct Facts {
    pub sources: Vec<Source>,
    pub repeat: String,
    pub limits: Vec<String>,
    pub data: Page,
    pub map: Page,
}

fn data_page(experiment: &Experiment, view: &str, sample: Option<&str>) -> Page {
    let rank = sample.and_then(|sample| {
        experiment
            .evaluation
            .views
            .get(view)?
            .ids
            .iter()
            .position(|id| id == sample)
    });
    Page::Workspace(
        PageKind::Data,
        Location {
            node: experiment.node.clone(),
            experiment: Some(ExperimentFocus {
                id: experiment.id.clone(),
                view: view.into(),
                sample: sample.map(Into::into),
                rank,
            }),
            ..Default::default()
        },
    )
}

fn sources(w: &SolutionView, l: Lang, experiment: &Experiment, run: Option<Source>) -> Vec<Source> {
    let evaluation = &experiment.evaluation;
    let unit = match evaluation.method {
        Method::ExpV1 => "%",
        Method::BudgetV1 => "ms",
    };
    let file = experiment
        .dataset
        .path
        .rsplit('/')
        .next()
        .unwrap_or(&experiment.dataset.path);
    let mut rows = vec![
        Source {
            name: l.t("Method", "Metoda"),
            label: format!("{} {}", l.t("Experiment", "Eksperyment"), experiment.id),
            page: explorer::open_page(w, &TreeTarget::Experiment(experiment.id.clone())),
        },
        Source {
            name: l.t("Rule", "Reguła"),
            label: format!(
                "{} {} {unit}",
                l.t("The rule, with its limit of", "Reguła z granicą"),
                evaluation.threshold
            ),
            page: Some(Page::Workspace(
                PageKind::Formula,
                formula::location(experiment),
            )),
        },
        Source {
            name: l.t("Data", "Dane"),
            label: format!(
                "{} {} · {file}",
                l.t("Data set", "Zbiór danych"),
                evaluation.dataset.alias
            ),
            page: explorer::open_page(w, &TreeTarget::Dataset(experiment.id.clone())),
        },
    ];
    rows.extend(run);
    rows
}

/// `None` when the history file names no run for this result.
pub(super) fn facts(w: &SolutionView, l: Lang, key: &ClaimKey, finding: &str) -> Option<Facts> {
    let experiment = key.resolve(w)?;
    let (run, target) =
        lineage::experiment_runs(experiment).find(|(run, _)| run.finding == finding)?;
    let evaluation = &experiment.evaluation;
    let view = evaluation.views.get(&run.view)?;
    let points = view.ids.len();
    let threshold = evaluation.threshold;
    let repeat = match evaluation.method {
        Method::ExpV1 => format!(
            "{} {points} {} {}. {} {threshold}%.",
            l.t("Take the", "Weź"),
            l.t("points of the view", "punktów widoku"),
            run.view,
            l.t(
                "For each, work out 100 × (observed / exp(s) − 1). A point is over the limit when the absolute value is above",
                "Dla każdego policz 100 × (observed / exp(s) − 1). Punkt jest ponad granicą, gdy wartość bezwzględna przekracza"
            )
        ),
        Method::BudgetV1 => format!(
            "{} {points} {} {}. {} {threshold} ms.",
            l.t("Take the", "Weź"),
            l.t("points of the view", "punktów widoku"),
            run.view,
            l.t(
                "For each, work out latency_ms − limit_ms. A point is over the limit when the result is above",
                "Dla każdego policz latency_ms − limit_ms. Punkt jest ponad granicą, gdy wynik przekracza"
            )
        ),
    };
    let mut limits = Vec::new();
    if start_summary::says_synthetic(experiment) {
        limits.push(
            l.t(
                "The points are made-up test data.",
                "Punkty to zmyślone dane testowe.",
            )
            .to_owned(),
        );
    }
    limits.push(
        l.t(
            "This check holds no measurement uncertainty.",
            "To sprawdzenie nie zawiera niepewności pomiaru.",
        )
        .to_owned(),
    );
    limits.push(
        l.t("Repeats are not written down.", "Powtórzeń nie zapisano.")
            .to_owned(),
    );
    if let Some(total) = view.coverage.grid_points_declared {
        limits.push(format!(
            "{} {points} {} {total} {}",
            l.t("It looked at", "Sprawdzono"),
            l.t("of", "z"),
            l.t(
                "grid points; nothing is known between points.",
                "punktów siatki; o tym, co między punktami, nic nie wiadomo."
            )
        ));
    }
    let result_row = Source {
        name: l.t("Result", "Wynik"),
        label: finding.to_owned(),
        // This is the page of that result.
        page: None,
    };
    let run_row = Source {
        name: l.t("Run", "Przebieg"),
        label: format!(
            "{} {} · {}",
            l.t("Run", "Przebieg"),
            run.id,
            l.t("only described", "tylko opisany")
        ),
        page: Some(Page::Run(key.clone(), target)),
    };
    let mut rows = sources(w, l, experiment, Some(run_row));
    rows.push(result_row);
    Some(Facts {
        sources: rows,
        repeat,
        limits,
        data: data_page(experiment, &run.view, run.sample.as_deref()),
        map: Page::Workspace(PageKind::Graph, formula::location(experiment)),
    })
}

fn heading(ui: &mut Ui, text: &str) {
    look::label(ui, text);
}

/// A link that takes no more room than its words.
fn words_link(b: &mut Board<'_>, ui: &mut Ui, label: &str, page: &Page) {
    let response = look::button(ui, label, look::ButtonStyle::Link);
    if response.clicked() {
        b.page_out = Some((page.clone(), response.id));
    }
}

/// The name at the left, what it names at the right.
fn rows(b: &mut Board<'_>, ui: &mut Ui, sources: &[Source]) {
    for source in sources {
        ui.push_id(("record-source", source.name), |ui| {
            look::row::line(
                ui,
                |ui| {
                    ui.weak(source.name);
                },
                |ui| match &source.page {
                    Some(page) => words_link(b, ui, &source.label, page),
                    None => {
                        ui.label(&source.label);
                    }
                },
            );
        });
    }
}

/// The history file that names the run of this result.
fn history_path(w: &SolutionView, ui: &mut Ui, key: &ClaimKey, finding: &str) {
    let Some(experiment) = key.resolve(w) else {
        return;
    };
    let named = lineage::experiment_runs(experiment).any(|(run, _)| run.finding == finding);
    if let Some(record) = claim_compare::declared(experiment).filter(|_| named) {
        let path = &record.provenance.history.path;
        ui.weak(format!("{} / {path}", experiment.repo));
    }
}

/// Added under a declared result.
pub(super) fn section(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, finding: &str) {
    let l = b.l;
    let Some(facts) = facts(b.w, l, key, finding) else {
        history_path(b.w, ui, key, finding);
        return;
    };
    heading(ui, l.t("Where this comes from", "Skąd to jest"));
    rows(b, ui, &facts.sources);
    history_path(b.w, ui, key, finding);
    heading(ui, l.t("How to repeat it", "Jak to powtórzyć"));
    look::notice(ui, look::Ink::Muted, "", &facts.repeat);
    heading(ui, l.t("What it cannot show", "Czego to nie pokazuje"));
    ui.label(facts.limits.join(" "));
    ui.horizontal_wrapped(|ui| {
        claim_compare::link(
            b,
            ui,
            l.t("Show it in the data", "Pokaż to w danych"),
            facts.data.clone(),
        );
        words_link(
            b,
            ui,
            l.t("Map of the evidence", "Mapa dowodów"),
            &facts.map,
        );
    });
}

/// Added under a declared run: the claim and the result it belongs to.
pub(super) fn run_section(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
    target: &lineage::HistoryTarget,
) {
    let l = b.l;
    let w = b.w;
    let Some(experiment) = key.resolve(w) else {
        return;
    };
    let Some((run, _)) = lineage::experiment_runs(experiment).find(|(_, t)| t == target) else {
        return;
    };
    let mut links = sources(w, l, experiment, None);
    links.push(Source {
        name: l.t("Result", "Wynik"),
        label: format!("{} {}", l.t("Result", "Wynik"), run.finding),
        page: Some(Page::Finding(key.clone(), run.finding.clone())),
    });
    heading(ui, l.t("Where this comes from", "Skąd to jest"));
    rows(b, ui, &links);
}
