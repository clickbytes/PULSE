//! What the card says, read from the loaded solution only.
use super::*;
use crate::solution::board::claim_compare as versions;
use pulse::{
    rules::SampleInput,
    solution::experiment::{lineage::LineageNote, Experiment},
};

#[derive(Debug, Default)]
pub(super) struct Card {
    pub kind: &'static str,
    pub id: String,
    pub name: Option<String>,
    pub title: Option<String>,
    pub version: Option<String>,
    pub status: Option<String>,
    pub warn: bool,
    pub summary: Option<String>,
    pub written_for: Option<i64>,
    pub exact: Vec<String>,
    pub described_only: bool,
    /// Needs attention lists it among what waits for a decision.
    pub waits: bool,
    pub links: Vec<String>,
}

fn kind(l: Lang, target: &TreeTarget) -> &'static str {
    match target {
        TreeTarget::Claim(_) => l.t("Claim", "Teza"),
        TreeTarget::Question(_) => l.t("Research question", "Pytanie badawcze"),
        TreeTarget::Experiment(_) => l.t("Experiment", "Eksperyment"),
        TreeTarget::Finding(..) => l.t("Result", "Wynik"),
        TreeTarget::Run(..) => l.t("Run", "Przebieg"),
        TreeTarget::Document(_) => l.t("Research record", "Rekord badawczy"),
        TreeTarget::Dataset(_) | TreeTarget::DeclaredData(..) => l.t("Dataset", "Zbiór danych"),
        TreeTarget::View(..) => l.t("Data view", "Widok danych"),
        TreeTarget::Study(_) => l.t("Project", "Projekt"),
        _ => l.t("Item", "Element"),
    }
}

fn version_of(l: Lang, revision: impl std::fmt::Display) -> String {
    format!("{} {revision}", l.t("Version", "Wersja"))
}

/// A record id such as `C-017@2` in words.
fn worded(l: Lang, id: &str) -> String {
    match id.split_once('@') {
        Some((alias, revision)) => {
            format!("{alias}, {} {revision}", l.t("version", "wersja"))
        }
        None => id.to_owned(),
    }
}

fn reference(l: Lang, w: &SolutionView, target: &TreeTarget) -> String {
    let title = explorer::title(l, w, target);
    format!("{} {}", kind(l, target), worded(l, &title))
}

/// What one result says about which claim, in one sentence per written relation.
fn relations(l: Lang, experiment: &Experiment, finding: &str) -> (Vec<String>, Vec<String>, bool) {
    let mut says = Vec::new();
    let mut words = Vec::new();
    let mut disagrees = false;
    for relation in versions::declared(experiment)
        .into_iter()
        .flat_map(|record| &record.relations)
        .filter(|relation| relation.source == finding)
    {
        let verb = match relation.role.as_str() {
            "challenges" => {
                disagrees = true;
                l.t("Disagrees with claim", "Nie zgadza się z tezą")
            }
            "supports" => l.t("Supports claim", "Wspiera tezę"),
            other => other,
        };
        says.push(format!("{verb} {}", worded(l, &relation.target)));
        words.push(relation.qualification.clone());
    }
    (says, words, disagrees)
}

/// The value of the point one run names, against the limit.
pub(super) fn point_line(
    l: Lang,
    experiment: &Experiment,
    view: &str,
    sample: Option<&str>,
) -> String {
    let evaluation = &experiment.evaluation;
    let Some((id, point)) = sample.and_then(|id| Some((id, evaluation.samples.get(id)?))) else {
        return format!("{} {view}", l.t("Data view", "Widok danych"));
    };
    let verdict = if point.exceeds {
        l.t("over the limit", "ponad granicą")
    } else {
        l.t("within the limit", "w granicy")
    };
    let figures = match point.input {
        SampleInput::Budget {
            latency_ms,
            limit_ms,
        } => {
            let times = against_budget(l, latency_ms, limit_ms);
            if evaluation.threshold == 0. {
                format!("{times}, {verdict}")
            } else {
                format!(
                    "{times}, {verdict} ({} {})",
                    l.t("allowed over budget:", "dopuszczalne ponad budżet:"),
                    figures::limit(evaluation.method, evaluation.threshold)
                )
            }
        }
        SampleInput::Exponential { .. } => {
            let (value, limit) =
                figures::against(evaluation.method, point.value, evaluation.threshold);
            format!("{value}, {} {limit}, {verdict}", l.t("limit", "granica"))
        }
    };
    format!(
        "{} {id}, {} {view}: {figures}",
        l.t("Point", "Punkt"),
        l.t("view", "widok"),
    )
}

/// A recorded time beside the budget of the same row, and how far apart the two are.
fn against_budget(l: Lang, latency: f64, budget: f64) -> String {
    let apart = latency - budget;
    let distance = if apart == 0. {
        l.t("exactly on budget", "dokładnie w budżecie").to_owned()
    } else {
        let side = if apart < 0. {
            l.t("under budget", "poniżej budżetu")
        } else {
            l.t("over budget", "ponad budżet")
        };
        format!("{} ms {side}", figures::pair(apart.abs(), 0.).0)
    };
    format!(
        "{latency} ms {} {budget} ms, {distance}",
        l.t("against a budget of", "przy budżecie")
    )
}

fn claim(l: Lang, card: &mut Card, experiment: &Experiment) {
    let claim = &experiment.evaluation.claim;
    card.id = claim.alias.clone();
    card.version = Some(version_of(l, claim.revision));
    card.exact.push(claim.text.clone());
    let disagrees = lineage::claim_findings(experiment).any(|r| r.role == "challenges");
    card.warn = disagrees;
    card.waits = disagrees
        || experiment
            .evaluation
            .samples
            .values()
            .any(|sample| sample.exceeds);
    card.status = versions::declared(experiment)
        .and_then(|record| versions::latest_step(record, claim.revision))
        .map(|step| versions::status_word(l, &step.status, disagrees).to_owned())
        .or_else(|| {
            disagrees.then(|| l.t("A result disagrees", "Wynik się nie zgadza").to_owned())
        });
}

fn note<'a>(w: &'a SolutionView, id: &str) -> Option<&'a LineageNote> {
    let reference = w.manifest.experiments.iter().find(|e| e.id == id)?;
    reference.lineage.as_ref()
}

fn experiment(l: Lang, w: &SolutionView, card: &mut Card, id: &str) {
    if let Some(protocol) = note(w, id).and_then(|note| note.protocol.as_ref()) {
        card.version = Some(format!(
            "{} {}, {} {}",
            l.t("Protocol", "Protokół"),
            protocol.id,
            l.t("version", "wersja"),
            protocol.revision
        ));
        card.exact.push(protocol.description.clone());
    }
    if let Some(problem) = w.view.experiment_problems.get(id) {
        card.status = Some(problem.clone());
        card.warn = true;
    } else if w.view.experiments.contains_key(id) {
        card.status = Some(
            l.t(
                "Data read and recalculated by PULSE",
                "Dane wczytane i przeliczone przez PULSE",
            )
            .into(),
        );
    } else {
        card.status = Some(l.t("Not loaded", "Niewczytany").into());
        card.warn = true;
    }
}

pub(super) fn collect(l: Lang, w: &SolutionView, target: &TreeTarget) -> Card {
    let mut card = Card {
        kind: kind(l, target),
        id: explorer::title(l, w, target),
        described_only: matches!(
            target,
            TreeTarget::Finding(..) | TreeTarget::Run(..) | TreeTarget::DeclaredData(..)
        ),
        ..Default::default()
    };
    match target {
        TreeTarget::Claim(key) => {
            if let Some(experiment) = key.resolve(w) {
                claim(l, &mut card, experiment);
            } else {
                card.status = Some(
                    l.t(
                        "This version is no longer loaded",
                        "Ta wersja nie jest już wczytana",
                    )
                    .into(),
                );
                card.warn = true;
            }
        }
        TreeTarget::Question(id) => {
            if let Some(question) = note(w, id).and_then(|note| note.question.as_ref()) {
                card.id = question.id.clone();
                card.exact.push(question.text.clone());
            }
        }
        TreeTarget::Experiment(id) => experiment(l, w, &mut card, id),
        TreeTarget::Finding(key, finding) => {
            if let Some(experiment) = key.resolve(w) {
                let (says, words, disagrees) = relations(l, experiment, finding);
                card.status = (!says.is_empty()).then(|| says.join("; "));
                card.exact = words;
                card.warn = disagrees;
                card.waits = disagrees;
                card.title = lineage::experiment_runs(experiment)
                    .find(|(run, _)| run.finding == *finding)
                    .map(|(run, _)| point_line(l, experiment, &run.view, run.sample.as_deref()));
            }
        }
        TreeTarget::Run(key, at) => {
            if let Some(experiment) = key.resolve(w) {
                if let Some((run, _)) =
                    lineage::experiment_runs(experiment).find(|(run, _)| run.id == at.run)
                {
                    card.title = Some(point_line(l, experiment, &run.view, run.sample.as_deref()));
                }
                card.status = Some(
                    l.t(
                        "Listed in the history file; PULSE did not run it",
                        "Wpisany w pliku historii; PULSE go nie uruchomił",
                    )
                    .into(),
                );
            }
        }
        TreeTarget::Document(key) => {
            if let Some(doc) = w.view.documents.get(key) {
                let field = |name: &str| {
                    doc.fields
                        .get(name)
                        .map(|value| value.trim_matches('"').to_owned())
                };
                card.id = doc.id.clone();
                card.title = field("title");
                card.version = field("version")
                    .or_else(|| field("revision"))
                    .map(|revision| version_of(l, revision));
                card.status = field("status");
                card.summary = field("summary").or_else(|| field("description"));
            }
        }
        TreeTarget::Dataset(id) => {
            if let Some(experiment) = w.view.experiments.get(id) {
                let dataset = &experiment.evaluation.dataset;
                card.id = dataset.alias.clone();
                card.version = Some(version_of(l, dataset.revision));
                card.summary = Some(format!(
                    "{}: {}",
                    l.t("Points read", "Wczytane punkty"),
                    experiment.evaluation.samples.len()
                ));
            }
        }
        _ => {}
    }
    let naming = explorer::naming(w, target);
    card.name = naming.name.map(str::to_owned);
    card.summary = naming.summary.map(str::to_owned).or(card.summary);
    card.written_for = naming.written_for;
    card.links = explorer::connections(w, l, target)
        .into_iter()
        .map(|(_, linked, _)| reference(l, w, &linked))
        .collect();
    card
}
