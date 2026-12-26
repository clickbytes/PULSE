//! Results whose inputs changed, are missing or cannot be told. The saved answer stays as it was
//! recorded and the newly computed one stands beside it.
use super::decisions::endpoint_project;
use super::todo::subject;
use super::*;
use pulse::{
    command::Location,
    solution::{
        relations::{Endpoint, EntityKind},
        staleness::{
            Affected, FileRole, InputChange, InputRef, InputState, Recomputed, Recorded, Staleness,
            Subject,
        },
    },
    verification::{FrozenSample, Observation, Task},
};

#[cfg(test)]
mod tests;
mod view;
mod wording;
pub(super) use view::{check_again, record, section};
pub(super) use wording::{
    again_words, answer, computed, difference, headline, record_line, shown, since,
};

/// Ordered from the cause that names the whole result first.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Cause {
    Missing,
    Data,
    Rules,
    Claim,
    Basis,
    Unknown,
    /// Only the solution description file changed. That is never a change of the data.
    Description,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Owner<'a> {
    Task(&'a str),
    Review(&'a str),
}

/// One check task, or one entry of the review journal, with everything of it that is affected.
pub(super) struct Card<'a> {
    pub owner: Owner<'a>,
    pub cause: Cause,
    pub items: Vec<&'a Affected>,
}

impl<'a> Card<'a> {
    pub fn key(&self) -> &'a str {
        match self.owner {
            Owner::Task(id) | Owner::Review(id) => id,
        }
    }

    /// Whether a person's judgement rests on the old inputs.
    pub fn judged(&self) -> bool {
        self.items.iter().any(|item| {
            matches!(
                item.subject,
                Subject::Assessment { .. } | Subject::Review { .. }
            )
        })
    }

    /// The inputs that are not as recorded. Equal bytes under a newer version are left out.
    pub fn inputs(&self) -> impl Iterator<Item = &'a InputState> {
        self.items
            .first()
            .copied()
            .into_iter()
            .flat_map(|item: &'a Affected| &item.inputs)
            .filter(|state| cause(state).is_some())
    }

    pub fn saved(&self) -> Option<&'a Observation> {
        self.items
            .iter()
            .copied()
            .find_map(|item: &'a Affected| item.recorded.observation())
    }

    pub fn differs(&self) -> Option<bool> {
        self.items.first().and_then(|item| item.answer_differs())
    }

    pub fn asks_again(&self) -> bool {
        asks_again(self.cause, self.differs())
    }
}

fn asks_again(cause: Cause, differs: Option<bool>) -> bool {
    cause != Cause::Description || differs == Some(true)
}

/// The one rule of every list of what needs a new look. A task counts when a file it read changed,
/// is missing or cannot be told; when only the solution description changed, only if the answer
/// differs. `None` when what was saved still stands, or when nothing was compared.
pub(super) fn outdated(staleness: Option<&Staleness>, task: &str) -> Option<Cause> {
    let staleness = staleness?;
    let found = staleness
        .for_task(task)
        .flat_map(|item| &item.inputs)
        .filter_map(cause)
        .min()?;
    let differs = staleness
        .for_task(task)
        .next()
        .and_then(Affected::answer_differs);
    asks_again(found, differs).then_some(found)
}

fn cause(state: &InputState) -> Option<Cause> {
    Some(match &state.change {
        InputChange::SameBytes { .. } => return None,
        InputChange::Missing { .. } => Cause::Missing,
        InputChange::Unknown { .. } => Cause::Unknown,
        InputChange::Changed { .. } => match &state.input {
            InputRef::File { role, .. } => match role {
                FileRole::Measurement | FileRole::Dataset => Cause::Data,
                FileRole::RuleManifest => Cause::Rules,
                FileRole::ClaimDocument => Cause::Claim,
            },
            InputRef::SolutionManifest => Cause::Description,
            InputRef::Endpoint { basis: false, .. } => Cause::Claim,
            InputRef::Endpoint { endpoint, .. } if endpoint.kind == EntityKind::Measurement => {
                Cause::Data
            }
            InputRef::Endpoint { .. } => Cause::Basis,
        },
    })
}

/// In the order of the projection.
pub(super) fn cards(staleness: &Staleness) -> Vec<Card<'_>> {
    let mut cards: Vec<Card<'_>> = Vec::new();
    for item in &staleness.affected {
        let Some(found) = item.inputs.iter().filter_map(cause).min() else {
            continue;
        };
        let owner = match &item.subject {
            Subject::Check { task, .. }
            | Subject::Finding { task, .. }
            | Subject::Assessment { task, .. } => Owner::Task(task),
            Subject::Review { event, .. } => Owner::Review(event),
        };
        match cards.last_mut().filter(|card| card.owner == owner) {
            Some(card) => {
                card.cause = card.cause.min(found);
                card.items.push(item);
            }
            None => cards.push(Card {
                owner,
                cause: found,
                items: vec![item],
            }),
        }
    }
    cards
}

/// Checks and journal entries that rest on changed, missing or untold inputs.
pub(super) fn count(staleness: &Staleness) -> usize {
    cards(staleness).len()
}

pub(super) struct Place<'t> {
    pub title: String,
    /// `None` when this read does not tell the project.
    pub project: Option<String>,
    pub task: Option<&'t Task>,
}

pub(super) fn claim_of<'a>(card: &Card<'a>) -> Option<&'a Endpoint> {
    card.items
        .iter()
        .copied()
        .find_map(|item: &'a Affected| match &item.recorded {
            Recorded::Review { event } => Some(&event.claim),
            _ => None,
        })
}

pub(super) fn place<'t>(
    l: Lang,
    w: &SolutionView,
    tasks: &'t [Task],
    card: &Card<'_>,
) -> Place<'t> {
    match card.owner {
        Owner::Task(id) => {
            let task = tasks.iter().find(|task| task.id == id);
            let found = task.map(|task| subject(l, w, &task.target));
            Place {
                title: found
                    .as_ref()
                    .map_or_else(|| id.to_owned(), |found| found.title.clone()),
                project: found.and_then(|found| found.project),
                task,
            }
        }
        Owner::Review(id) => {
            let claim = claim_of(card);
            let name = claim.map_or_else(
                || id.to_owned(),
                |claim| match claim.kind {
                    EntityKind::Document => {
                        explorer::title(l, w, &TreeTarget::Document(claim.key.clone()))
                    }
                    _ => claim.key.clone(),
                },
            );
            Place {
                title: format!(
                    "{} · {name}",
                    l.t("Review journal entry", "Wpis dziennika ocen")
                ),
                project: claim.and_then(|claim| endpoint_project(w, claim)),
                task: None,
            }
        }
    }
}

/// The same point in the files as they are read now.
pub(super) struct Now {
    pub point: Option<problems::Point>,
    pub page: Option<Page>,
    /// A stored check of this point that still stands on the files as they are now.
    pub check: Option<String>,
}

fn point(target: &FrozenSample) -> Option<problems::Point> {
    Some(match target.experiment() {
        Some(frozen) => problems::Point::Experiment {
            experiment: frozen.selection.experiment.clone(),
            view: frozen.selection.view.clone(),
            sample: target.sample().into(),
        },
        None => problems::Point::Document {
            document: target.document_key()?.into(),
            sample: target.sample().into(),
        },
    })
}

fn same_point(a: &FrozenSample, b: &FrozenSample) -> bool {
    let experiment = |target: &FrozenSample| {
        target
            .experiment()
            .map(|frozen| frozen.selection.experiment.clone())
    };
    a.sample() == b.sample()
        && a.document_key() == b.document_key()
        && experiment(a) == experiment(b)
}

fn current_page(w: &SolutionView, target: &FrozenSample) -> Option<Page> {
    if let Some(frozen) = target.experiment() {
        let pin = &frozen.selection;
        let current = w.view.experiments.get(&pin.experiment)?;
        return problems::sample_page(current, &pin.view, target.sample()).map(|(_, page)| page);
    }
    let (key, document) = w.view.documents.get_key_value(target.document_key()?)?;
    let series = w.view.series.get(document.measurement.as_ref()?)?;
    series
        .samples
        .iter()
        .any(|(sample, _)| sample.as_str() == target.sample())
        .then(|| problems::document_page(document, key, target.sample()))
}

pub(super) fn now(w: &SolutionView, tasks: &[Task], cards: &[Card<'_>], task: &Task) -> Now {
    let check = tasks
        .iter()
        .find(|other| {
            other.id != task.id
                && same_point(&other.target, &task.target)
                && !cards
                    .iter()
                    .any(|card| card.owner == Owner::Task(other.id.as_str()) && card.asks_again())
        })
        .map(|other| other.id.clone());
    Now {
        point: point(&task.target),
        page: current_page(w, &task.target),
        check,
    }
}

/// What a new check of the current data would be queued for, or why it is not offered.
pub(super) fn again(
    l: Lang,
    card: &Card<'_>,
    now: &Now,
) -> std::result::Result<problems::Point, String> {
    if card.cause == Cause::Missing {
        return Err(l
            .t(
                "A file it needs cannot be read now",
                "Nie da się teraz odczytać potrzebnego pliku",
            )
            .into());
    }
    if let Some(task) = &now.check {
        return Err(format!(
            "{}: {task}",
            l.t(
                "A check of the current data is already stored",
                "Sprawdzenie bieżących danych jest już zapisane"
            )
        ));
    }
    now.point.clone().ok_or_else(|| {
        l.t(
            "The check does not say which point it used",
            "Sprawdzenie nie podaje, którego punktu użyło",
        )
        .into()
    })
}

/// The review journal entry of the claim, when it can be opened.
pub(super) fn claim_page(w: &SolutionView, claim: &Endpoint) -> Option<Page> {
    let document = w.view.documents.get(&claim.key)?;
    (claim.kind == EntityKind::Document).then(|| {
        Page::Workspace(
            PageKind::Record,
            Location {
                node: document.node.clone(),
                document: Some(claim.key.clone()),
                ..Default::default()
            },
        )
    })
}
