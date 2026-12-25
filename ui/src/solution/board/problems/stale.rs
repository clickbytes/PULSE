//! Judgements whose inputs changed after they were made: one row per check task or journal entry.
use super::super::old_results::{self, Cause, Owner};
use super::*;
use pulse::solution::staleness::Staleness;

pub(super) fn collect(
    rows: &mut Vec<Row>,
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    l: Lang,
) {
    let Some(staleness) = staleness else { return };
    let tasks = tasks.unwrap_or_default();
    let cards = old_results::cards(staleness);
    for card in &cards {
        // A reworded description asks for no new judgement unless the answer moved with it.
        if !card.judged() || (card.cause == Cause::Description && card.differs() != Some(true)) {
            continue;
        }
        let place = old_results::place(l, w, tasks, card);
        let now = place
            .task
            .map(|task| old_results::now(w, tasks, &cards, task));
        let judged_again = now
            .as_ref()
            .and_then(|now| now.check.as_ref())
            .is_some_and(|id| {
                tasks.iter().any(|task| {
                    task.id == *id
                        && task
                            .attempts
                            .last()
                            .is_some_and(|attempt| attempt.assessment.is_some())
                })
            });
        if judged_again {
            continue;
        }
        let node = place.project.as_deref().unwrap_or(&w.manifest.entry);
        let mut detail: Vec<String> = Vec::new();
        let mut actions = Vec::new();
        let page = match (card.owner, now) {
            (Owner::Task(id), Some(now)) => {
                if let Some(item) = card.items.first() {
                    detail.push(format!(
                        "{}: {}",
                        l.t("Saved", "Zapisane"),
                        old_results::answer(l, card.saved())
                    ));
                    detail.push(format!(
                        "{}: {}",
                        l.t("Now", "Teraz"),
                        old_results::computed(l, &item.recomputed)
                    ));
                    detail.push(old_results::difference(l, card.differs()).into());
                }
                let (label, effect) = old_results::again_words(l);
                let (act, reason) = match old_results::again(l, card, &now) {
                    Ok(point) => (Some(Act::Queue(point)), String::new()),
                    Err(reason) => (None, reason),
                };
                actions.push(offer("again", label, effect, act, &reason));
                actions.push(offer(
                    "old",
                    l.t("Open the old result", "Otwórz stary wynik"),
                    l.t("Changes nothing.", "Niczego nie zmienia."),
                    Some(Act::OldResult(id.into())),
                    "",
                ));
                now.page.ok_or_else(|| {
                    l.t(
                        "The point is not in the current data",
                        "Punktu nie ma w bieżących danych",
                    )
                    .into()
                })
            }
            _ => {
                detail.extend(
                    card.items
                        .iter()
                        .map(|item| old_results::record_line(l, item)),
                );
                old_results::claim_of(card)
                    .and_then(|claim| old_results::claim_page(w, claim))
                    .ok_or_else(|| {
                        l.t(
                            "The claim cannot be opened in this read",
                            "W tym odczycie nie można otworzyć tezy",
                        )
                        .into()
                    })
            }
        };
        detail.extend(card.inputs().map(|state| {
            let shown = old_results::shown(l, state);
            format!("{} ({})", shown.name, shown.happened)
        }));
        actions.push(review(l, node));
        rows.push(Row {
            id: format!("stale:{}", card.key()),
            family: Family::Decision,
            title: format!("{}: {}", place.title, old_results::since(l, card.cause)),
            detail: detail.join(" · "),
            page,
            links: Vec::new(),
            actions,
            projects: place.project.into_iter().collect(),
        });
    }
}
