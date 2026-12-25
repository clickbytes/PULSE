//! What waits for a person's judgement: proposed findings, judgements whose data changed since,
//! and declared results that disagree with a claim and have no local check yet.
use super::{review_page::ReviewKey, *};
use pulse::{
    solution::staleness::{Affected, Staleness, Subject as Stale},
    verification::{Action, Attempt, FrozenSample, Task},
};
use std::sync::Arc;

#[cfg(test)]
pub(super) mod tests;

pub(super) const ACTOR: &str = "workbench-actor";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    Proposed,
    Outdated,
    Unchecked,
}

/// A declared point that a local check can be queued for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Target {
    pub experiment: String,
    pub view: String,
    pub sample: String,
}

#[derive(Clone, Debug)]
pub(super) struct Item {
    pub kind: Kind,
    pub id: String,
    pub title: String,
    pub detail: String,
    pub page: Option<Page>,
    pub queue: Option<Target>,
    /// Why it cannot be judged yet.
    pub note: Option<String>,
}

/// What the staleness read holds about one attempt, when its inputs are not as recorded.
pub(super) fn affected<'a>(
    staleness: &'a Staleness,
    task: &str,
    attempt: &str,
) -> Option<&'a Affected> {
    staleness.affected.iter().find(|affected| {
        matches!(
            &affected.subject,
            Stale::Check { task: t, attempt: a }
                | Stale::Finding { task: t, attempt: a, .. }
                | Stale::Assessment { task: t, attempt: a, .. }
                if t == task && a == attempt
        )
    })
}

/// The attempt a person can still judge, or has judged. A proposal can be judged only while it is
/// the latest attempt; a judgement stays after a retry.
fn reviewable(task: &Task) -> Option<&Attempt> {
    let answered = |a: &&Attempt| a.observation.is_some() && a.finding.is_some();
    task.attempts.last().filter(answered).or_else(|| {
        task.attempts
            .iter()
            .rev()
            .filter(|a| a.assessment.is_some())
            .find(answered)
    })
}

/// The inputs as the current files hold them, for the point an earlier check looked at.
pub(super) fn freeze_current(
    w: &SolutionView,
    earlier: &FrozenSample,
) -> pulse::git::Result<FrozenSample> {
    match earlier.experiment() {
        Some(frozen) => {
            let pin = &frozen.selection;
            FrozenSample::from_experiment(w, &pin.experiment, &pin.view, &pin.sample)
        }
        None => FrozenSample::from_workspace(w, earlier.document(), earlier.sample()),
    }
}

fn ours(w: &SolutionView, task: &Task) -> bool {
    task.target.lab() == w.manifest.lab_id && task.target.solution() == w.manifest.solution_id
}

fn same_point(a: &FrozenSample, b: &FrozenSample) -> bool {
    match (a.experiment(), b.experiment()) {
        (Some(a), Some(b)) => {
            let (a, b) = (&a.selection, &b.selection);
            (&a.experiment, &a.view, &a.sample) == (&b.experiment, &b.view, &b.sample)
                && (&a.claim.alias, a.claim.revision) == (&b.claim.alias, b.claim.revision)
        }
        (None, None) => a.document_key() == b.document_key() && a.sample() == b.sample(),
        _ => false,
    }
}

fn project_of(w: &SolutionView, target: &FrozenSample) -> String {
    match target.experiment() {
        Some(frozen) => frozen.selection.node.clone(),
        None => w
            .view
            .documents
            .get(target.document())
            .map_or_else(|| w.manifest.entry.clone(), |doc| doc.node.clone()),
    }
}

fn claim_line(l: Lang, alias: &str, revision: i64) -> String {
    format!(
        "{} {alias}, {} {revision}",
        l.t("claim", "teza"),
        l.t("version", "wersja")
    )
}

fn context(l: Lang, w: &SolutionView, target: &FrozenSample) -> String {
    let project = decisions::project_line(l, w, Some(&project_of(w, target)));
    match target.experiment() {
        Some(frozen) => {
            let claim = &frozen.selection.claim;
            format!(
                "{project} · {}",
                claim_line(l, &claim.alias, claim.revision)
            )
        }
        None => project,
    }
}

fn local(
    items: &mut Vec<Item>,
    w: &SolutionView,
    tasks: &[Task],
    staleness: Option<&Staleness>,
    scope: &BTreeSet<String>,
    l: Lang,
) {
    let mut outdated = Vec::new();
    for task in tasks.iter().filter(|task| ours(w, task)) {
        let project = project_of(w, &task.target);
        let Some(attempt) = reviewable(task) else {
            continue;
        };
        let Some(finding) = &attempt.finding else {
            continue;
        };
        if !decisions::in_scope(scope, Some(&project)) {
            continue;
        }
        let outdated_by = old_results::outdated(staleness, &task.id);
        let sample = task.target.sample();
        let page = Page::Review(ReviewKey {
            node: project,
            task: task.id.clone(),
            attempt: attempt.id.clone(),
            finding: finding.id.clone(),
            sample: sample.into(),
        });
        let mut detail = context(l, w, &task.target);
        let (kind, title) = match &attempt.assessment {
            None => {
                detail.push_str(&format!(
                    " · {} {}",
                    l.t("proposed by", "zaproponował(a)"),
                    finding.author
                ));
                if let Some(cause) = outdated_by {
                    detail.push_str(" · ");
                    detail.push_str(old_results::headline(l, cause));
                }
                (
                    Kind::Proposed,
                    format!(
                        "{} {sample} {}",
                        l.t("A local check of point", "Lokalne sprawdzenie punktu"),
                        l.t("waits for your judgement", "czeka na twoją ocenę")
                    ),
                )
            }
            Some(assessment) => {
                let Some(cause) = outdated_by else {
                    continue;
                };
                let judged_again = tasks.iter().any(|other| {
                    other.id != task.id
                        && ours(w, other)
                        && same_point(&other.target, &task.target)
                        && reviewable(other).is_some_and(|last| last.assessment.is_some())
                        && old_results::outdated(staleness, &other.id).is_none()
                });
                if judged_again {
                    continue;
                }
                detail.push_str(&format!(
                    " · {} {}: {}",
                    l.t("judged by", "ocenił(a)"),
                    assessment.reviewer,
                    decisions::decision_word(l, assessment.decision)
                ));
                (
                    Kind::Outdated,
                    format!(
                        "{} {sample}: {}",
                        l.t("Point", "Punkt"),
                        old_results::since(l, cause)
                    ),
                )
            }
        };
        let item = Item {
            kind,
            id: format!("review:{}:{}", task.id, attempt.id),
            title,
            detail,
            page: Some(page),
            queue: None,
            note: None,
        };
        match kind {
            Kind::Outdated => outdated.push(item),
            _ => items.push(item),
        }
    }
    items.append(&mut outdated);
}

/// Disagreeing results of the current claim version whose point has no check of the current data.
fn declared(
    items: &mut Vec<Item>,
    w: &SolutionView,
    tasks: Option<&[Task]>,
    scope: &BTreeSet<String>,
    l: Lang,
) {
    for experiment in w.view.experiments.values() {
        if !decisions::in_scope(scope, Some(&experiment.node)) {
            continue;
        }
        let claim = &experiment.evaluation.claim;
        for relation in
            lineage::claim_findings(experiment).filter(|relation| relation.role == "challenges")
        {
            let run = lineage::experiment_runs(experiment)
                .map(|(run, _)| run)
                .find(|run| run.finding == relation.source);
            let target = run.and_then(|run| {
                Some(Target {
                    experiment: experiment.id.clone(),
                    view: run.view.clone(),
                    sample: run.sample.clone()?,
                })
            });
            let checks: Vec<&Task> = tasks
                .unwrap_or_default()
                .iter()
                .filter(|task| {
                    ours(w, task)
                        && target.as_ref().is_some_and(|target| {
                            task.target.experiment().is_some_and(|frozen| {
                                let pin = &frozen.selection;
                                pin.experiment == target.experiment
                                    && pin.sample == target.sample
                                    && pin.manifest_hash == experiment.manifest.hash
                                    && pin.dataset_hash == experiment.dataset.hash
                            })
                        })
                })
                .collect();
            if checks.iter().any(|task| reviewable(task).is_some()) {
                continue;
            }
            let queued = !checks.is_empty();
            let note = match (&target, tasks) {
                (None, _) => l.t(
                    "Cannot be judged: the history file names no point for this result.",
                    "Nie można ocenić: plik historii nie wskazuje punktu tego wyniku.",
                ),
                (Some(_), None) => l.t(
                    "Cannot be judged here: no local check database is open.",
                    "Nie można ocenić: nie otwarto lokalnej bazy sprawdzeń.",
                ),
                (Some(_), Some(_)) if queued => l.t(
                    "Check queued: run it and record the finding. It can be judged after that.",
                    "Sprawdzenie zlecone: uruchom je i zapisz wynik. Potem można je ocenić.",
                ),
                (Some(_), Some(_)) => l.t(
                    "Cannot be judged yet: it is only described. Queue a local check, run it and record the finding first.",
                    "Jeszcze nie można ocenić: wynik jest tylko opisany. Najpierw zleć lokalne sprawdzenie, uruchom je i zapisz wynik.",
                ),
            };
            let mark = match queued {
                true => l.t(" · check queued", " · sprawdzenie zlecone"),
                false => "",
            };
            items.push(Item {
                kind: Kind::Unchecked,
                id: format!("declared:{}:{}", experiment.id, relation.source),
                title: format!(
                    "{} {} {} {}{mark}",
                    l.t("Result", "Wynik"),
                    relation.source,
                    l.t("disagrees with claim", "nie zgadza się z tezą"),
                    claim.alias
                ),
                detail: format!(
                    "{} · {} · “{}”",
                    decisions::project_line(l, w, Some(&experiment.node)),
                    claim_line(l, &claim.alias, claim.revision),
                    relation.qualification
                ),
                page: Some(Page::Finding(
                    workbench::ClaimKey::new(experiment),
                    relation.source.clone(),
                )),
                queue: target.filter(|_| tasks.is_some() && !queued),
                note: Some(note.into()),
            });
        }
    }
}

/// Proposed findings first, then outdated judgements, then what cannot be judged yet.
pub(super) fn collect(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    scope: &BTreeSet<String>,
    l: Lang,
) -> Vec<Item> {
    let mut items = Vec::new();
    local(
        &mut items,
        w,
        tasks.unwrap_or_default(),
        staleness,
        scope,
        l,
    );
    declared(&mut items, w, tasks, scope, l);
    items
}

pub(super) fn judgeable(items: &[Item]) -> usize {
    items
        .iter()
        .filter(|item| item.kind != Kind::Unchecked)
        .count()
}

/// What was built from the same inputs is kept instead of being built again on every frame.
pub(super) fn kept<K, V>(ui: &Ui, id: egui::Id, made: K, build: impl FnOnce() -> V) -> Arc<V>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    V: Send + Sync + 'static,
{
    if let Some((_, value)) = ui
        .data(|data| data.get_temp::<(K, Arc<V>)>(id))
        .filter(|(from, _)| *from == made)
    {
        return value;
    }
    let value = Arc::new(build());
    ui.data_mut(|data| data.insert_temp(id, (made, value.clone())));
    value
}

/// What waits, for the panel and for the count on the card.
pub(super) fn listed(b: &Board<'_>, ui: &Ui) -> Arc<Vec<Item>> {
    let tasks = b.tasks.map(|tasks| tasks.all());
    let made = (
        problems::made(b.w, tasks, b.staleness, b.l),
        b.scope.clone(),
    );
    kept(ui, egui::Id::unique("review-queue-items"), made, || {
        collect(b.w, tasks, b.staleness, &b.scope, b.l)
    })
}

pub(super) fn busy_note(l: Lang) -> &'static str {
    l.t(
        "Wait: another action is still running.",
        "Poczekaj: trwa inna czynność.",
    )
}

/// The name a store action is signed with, shared by every page that asks for it.
pub(super) fn actor(b: &Board<'_>, ui: &mut Ui) -> String {
    let id = egui::Id::unique(ACTOR);
    let mut name: String = ui
        .data(|data| data.get_temp(id))
        .unwrap_or_else(|| b.requester.to_owned());
    let label = ui.label(b.l.t("Your name", "Twoje imię"));
    let field = ui.text_edit_singleline(&mut name).labelled_by(label.id);
    if widgets::reveal_focus(field).changed() {
        ui.data_mut(|data| data.insert_temp(id, name.clone()));
    }
    name
}

/// Queues what `freeze` reads from the current files. A refusal stays on screen.
pub(super) fn queue_button(
    b: &mut Board<'_>,
    ui: &mut Ui,
    label: &str,
    name: &str,
    freeze: impl FnOnce(&SolutionView) -> pulse::git::Result<FrozenSample>,
) -> bool {
    let l = b.l;
    let mut queued = false;
    let failed = ui.make_persistent_id(("review-queue-failed", label));
    let ready = !name.trim().is_empty() && !b.busy;
    let response = ui
        .add_enabled(ready, egui::Button::new(label))
        .on_hover_text(l.t(
            "Adds the point to the local check database. Nothing is judged and no file is changed.",
            "Dodaje punkt do lokalnej bazy sprawdzeń. Niczego nie ocenia i nie zmienia plików.",
        ))
        .on_disabled_hover_text(match b.busy {
            true => busy_note(l),
            false => l.t("Write your name first", "Najpierw wpisz imię"),
        });
    if b.busy {
        ui.weak(busy_note(l));
    }
    if widgets::reveal_focus(response).clicked() {
        match freeze(b.w) {
            Ok(target) => {
                b.store_action = Some(Action::Queue {
                    target: Box::new(target),
                    requested_by: name.trim().into(),
                });
                ui.data_mut(|data| data.remove::<String>(failed));
                queued = true;
            }
            Err(error) => {
                ui.data_mut(|data| data.insert_temp(failed, error.to_string()));
            }
        }
    }
    if let Some(error) = ui.data(|data| data.get_temp::<String>(failed)) {
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "The current files cannot be checked at this point.",
                "Bieżących plików nie da się sprawdzić w tym punkcie.",
            ),
        );
        ui.weak(error);
    }
    queued
}

/// The left panel "To review".
pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let l = b.l;
    let items = listed(b, ui);
    let count = judgeable(&items);
    let heading = egui::Id::unique("review-queue-heading");
    let title = format!(
        "{} ({count})",
        l.t("Waiting for your judgement", "Czeka na twoją ocenę")
    );
    widgets::anchor(ui, heading, egui::RichText::new(title).strong(), true);
    if b.tasks.is_none() {
        ui.weak(l.t(
            "No local check database is open, so nothing can be judged here.",
            "Nie otwarto lokalnej bazy sprawdzeń, więc nie ma tu czego ocenić.",
        ));
        let open = ui.button(l.t("Open local checks", "Otwórz lokalne sprawdzenia"));
        if widgets::reveal_focus(open).clicked() {
            b.open_checks = true;
        }
    } else if count == 0 {
        ui.label(l.t(
            "Nothing is waiting for your judgement.",
            "Nic nie czeka na twoją ocenę.",
        ));
    }
    let name = items
        .iter()
        .any(|item| item.queue.is_some())
        .then(|| actor(b, ui));
    let range = widgets::page(ui, l, "review-queue", items.len());
    let start = range.start;
    for (index, item) in items[range].iter().enumerate() {
        let first_unchecked = item.kind == Kind::Unchecked
            && (index == 0 || items[start + index - 1].kind != Kind::Unchecked);
        ui.separator();
        if first_unchecked {
            ui.strong(l.t("Not checked here yet", "Jeszcze tu nie sprawdzone"));
        }
        ui.push_id(&item.id, |ui| {
            match &item.page {
                Some(page) => b.utility_link(ui, Panel::Review, &item.title, page.clone()),
                None => {
                    ui.label(&item.title);
                }
            }
            ui.weak(&item.detail);
            if let Some(note) = &item.note {
                ui.label(note);
            }
            if let Some((target, name)) = item.queue.as_ref().zip(name.as_deref()) {
                let label = l.t("Queue a local check", "Zleć lokalne sprawdzenie");
                let queued = queue_button(b, ui, label, name, |w| {
                    FrozenSample::from_experiment(
                        w,
                        &target.experiment,
                        &target.view,
                        &target.sample,
                    )
                });
                if queued {
                    widgets::refocus(ui, heading);
                }
            }
        });
    }
}
