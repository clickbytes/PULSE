//! The grey words after a row's name: what the thing is, from the records only.
use super::*;
use pulse::solution::experiment::{history::HistoryProjection, Experiment};

pub(super) const MISSING: &str = "missing:";

/// The hypothesis a row stands for when the history names it and no record holds it.
pub(super) fn missing(target: &TreeTarget) -> Option<&str> {
    match target {
        TreeTarget::Group(_, group) => group.strip_prefix(MISSING),
        _ => None,
    }
}

fn points(l: Lang, count: usize) -> String {
    format!("{count} {}", l.t("points", "punktów"))
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or(text)
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn file(l: Lang, w: &SolutionView, repo: &str, path: &str) -> Option<String> {
    let of = |found: fn(&Experiment) -> &str| {
        w.view
            .experiments
            .values()
            .find(|e| e.repo == repo && found(e) == path)
    };
    if let Some(experiment) = of(|e| &e.dataset.path) {
        return Some(points(l, experiment.evaluation.samples.len()));
    }
    if of(|e| &e.manifest.path).is_some() {
        return Some(l.t("claim, limit, views", "teza, granica, widoki").into());
    }
    let reference =
        w.manifest.experiments.iter().find(|e| {
            e.repo == repo && e.history.as_ref().is_some_and(|bound| bound.path == path)
        })?;
    match w.view.experiments.get(&reference.id)?.history.as_ref()? {
        HistoryProjection::Available(record) => Some(format!(
            "{} {}",
            record.milestones.len(),
            l.t("steps of the claim", "kroków tezy")
        )),
        HistoryProjection::Unavailable { .. } => None,
    }
}

fn roles(l: Lang, w: &SolutionView, project: &str, repo: &str, root: &str) -> Option<String> {
    let node = w.manifest.nodes.iter().find(|node| node.id == project)?;
    let words: Vec<_> = node
        .bindings
        .iter()
        .filter(|binding| binding.repo == repo && binding.root == root)
        .map(|binding| match binding.role {
            Role::Main => l.t("main folder", "główny folder"),
            Role::Records => l.t("records", "rekordy"),
            Role::Code => l.t("code", "kod"),
            Role::Data => l.t("data", "dane"),
            Role::Reference => l.t("reference", "referencja"),
        })
        .collect();
    (!words.is_empty()).then(|| words.join(", "))
}

/// An experiment that could not be read, or the data the lab file lists under one.
fn unread(w: &SolutionView, target: &TreeTarget) -> bool {
    match target {
        TreeTarget::Experiment(id) => w.view.experiment_problems.contains_key(id),
        TreeTarget::Dataset(id) => {
            !w.view.experiments.contains_key(id)
                && w.manifest.experiments.iter().any(|held| held.id == *id)
        }
        _ => false,
    }
}

pub(super) fn words(l: Lang, w: &SolutionView, node: &Node) -> Option<String> {
    if missing(&node.target).is_some() {
        return Some(l.t("not written down", "nie zapisana").into());
    }
    if unread(w, &node.target) {
        return Some(l.t("cannot be read", "nie da się odczytać").into());
    }
    if let Some(code) = &node.code {
        return Some(code.replace('@', " v"));
    }
    let summary = node.summary.as_deref().map(first_line);
    match &node.target {
        TreeTarget::Claim(_)
        | TreeTarget::Question(_)
        | TreeTarget::Experiment(_)
        | TreeTarget::Run(..)
        | TreeTarget::Document(_)
        | TreeTarget::DeclaredData(..) => summary.map(str::to_owned),
        TreeTarget::Finding(..) => {
            Some(summary.map_or_else(|| l.t("only described", "tylko opisane").into(), Into::into))
        }
        TreeTarget::Dataset(id) => match w.view.experiments.get(id) {
            Some(experiment) => Some(format!(
                "{} · {}",
                file_name(&experiment.dataset.path),
                points(l, experiment.evaluation.samples.len())
            )),
            None => w
                .view
                .series_with_stats(id)
                .map(|(series, _)| points(l, series.samples.len())),
        },
        TreeTarget::View(id, name) => w
            .view
            .experiments
            .get(id)
            .and_then(|experiment| experiment.evaluation.views.get(name))
            .map(|view| points(l, view.ids.len())),
        TreeTarget::Binding(project, repo, root) => {
            match binding_availability(w, repo, root) {
                Some(false) => Some(l.t("not found", "nie znaleziono").into()),
                _ => roles(l, w, project, repo, root),
            }
        }
        TreeTarget::File(project, repo, path) => file(l, w, repo, path).or_else(|| {
            files::unused(w, project, repo, path)
                .then(|| l.t("not used", "nieużywany").into())
        }),
        _ => None,
    }
}
