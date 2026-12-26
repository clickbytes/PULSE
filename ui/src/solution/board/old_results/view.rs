//! The section other panels and pages embed.
use super::super::decisions::{decision_word, in_scope, project_line};
use super::super::review_queue;
use super::super::todo::check_place;
use super::*;
use crate::solution::look::key_value;
use crate::solution::look::sign;
use pulse::solution::staleness::{Sources, Staleness};
use pulse::verification::Task;

pub(in crate::solution::board) fn section(b: &mut Board<'_>, ui: &mut Ui) {
    let (l, w) = (b.l, b.w);
    let title = l.t("Out of date results", "Nieaktualne wyniki");
    let Some(staleness) = b.staleness else {
        if let Some(tasks) = b.tasks {
            ui.strong(title);
            failed(ui, l, w, tasks.all());
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.strong(title);
            ui.weak(l.t(
                "No check database is open, so saved checks and judgements are not compared with the current files.",
                "Nie otwarto bazy sprawdzeń, więc zapisanych sprawdzeń i ocen nie porównano z bieżącymi plikami.",
            ));
        });
        return;
    };
    let tasks = b.tasks.map_or(&[][..], |tasks| tasks.all());
    let all = cards(staleness);
    let listed: Vec<_> = all
        .iter()
        .map(|card| (card, place(l, w, tasks, card)))
        .filter(|(_, place)| in_scope(&b.scope, place.project.as_deref()))
        .collect();
    ui.strong(format!("{title} · {}", listed.len()));
    if all.is_empty() {
        ui.weak(l.t(
            "No saved check or judgement rests on changed or missing inputs in this read. This does not show the claims hold.",
            "W tym odczycie żadne zapisane sprawdzenie ani ocena nie opiera się na zmienionych albo brakujących danych. To nie dowodzi, że tezy są prawdziwe.",
        ));
        return;
    }
    if listed.len() < all.len() {
        ui.weak(format!(
            "{}: {}",
            l.t(
                "Concerning other parts of the lab",
                "Dotyczy innych części laboratorium"
            ),
            all.len() - listed.len()
        ));
    }
    // The field stands right above the first button that needs it.
    let mut name: Option<String> = None;
    for (card, place) in &listed[widgets::page(ui, l, "old-results", listed.len())] {
        ui.push_id(("old-result", card.key()), |ui| {
            ui.separator();
            // A row like the others of the list: sign, name, its state at the right. The button
            // comes before the facts, so that it is in view.
            crate::solution::look::row::line(
                ui,
                |ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(15.0, 15.0), egui::Sense::hover());
                    sign::sign(ui, rect, sign::Sign::Warning, theme::AMBER());
                    let title = egui::RichText::new(&place.title).strong();
                    widgets::anchor(ui, card_key(card), title, true);
                },
                |ui| {
                    ui.colored_label(theme::AMBER(), headline(l, card.cause));
                },
            );
            if let Some(task) = place.task {
                let now = now(w, tasks, &all, task);
                if name.is_none() && again(l, card, &now).is_ok() {
                    // One field on the screen: the tree's, when it drew one.
                    name = Some(if tree_has_name_field(ui) {
                        typed_name(ui, b.requester)
                    } else {
                        problems::name_field(ui, l, b.requester)
                    });
                }
                let name = name.as_deref().unwrap_or_default().trim();
                actions(b, ui, card, task, &now, name);
            } else if let Some(page) = claim_of(card).and_then(|claim| claim_page(w, claim)) {
                link(b, ui, l.t("Open the claim", "Otwórz tezę"), page);
            }
            let project = project_line(l, w, place.project.as_deref());
            match project.split_once(": ") {
                Some((key, value)) => key_value(ui, key, value, |_| {}),
                None => key_value(ui, &project, "", |_| {}),
            };
            describe(ui, l, card);
        });
    }
}

fn card_key(card: &Card<'_>) -> egui::Id {
    egui::Id::unique(("old-result-card", card.key()))
}

fn row_key(task: &str) -> egui::Id {
    egui::Id::unique(("check-again-row", task))
}

/// The saved answer, the answer now, what is written and which files differ.
fn describe(ui: &mut Ui, l: Lang, card: &Card<'_>) {
    if let (Owner::Task(_), Some(item)) = (card.owner, card.items.first()) {
        let saved = answer(l, card.saved());
        key_value(ui, l.t("Saved answer", "Zapisany wynik"), &saved, |_| {});
        let now = computed(l, &item.recomputed);
        key_value(ui, l.t("Computed now", "Policzone teraz"), &now, |_| {});
        let differs = card.differs();
        if differs == Some(true) {
            ui.colored_label(theme::AMBER(), difference(l, differs));
        } else {
            ui.label(difference(l, differs));
        }
    }
    for item in &card.items {
        ui.label(record_line(l, item));
    }
    for (index, state) in card.inputs().enumerate() {
        let shown = shown(l, state);
        ui.push_id(("input", index), |ui| {
            ui.label(&shown.name);
            ui.weak(&shown.happened);
            for (label, value) in &shown.versions {
                identifier(ui, label, value);
            }
        });
    }
}

fn link(b: &mut Board<'_>, ui: &mut Ui, label: &str, page: Page) {
    let response = widgets::reveal_focus(ui.link(label));
    if response.clicked() {
        b.page_out = Some((page, response.id));
    }
}

fn actions(b: &mut Board<'_>, ui: &mut Ui, card: &Card<'_>, task: &Task, now: &Now, name: &str) {
    let l = b.l;
    let (label, effect) = again_words(l);
    let failed = ui.make_persistent_id("old-result-error");
    match again(l, card, now) {
        Ok(point) => {
            if queue_button(b, ui, label, &point, name, failed) {
                widgets::refocus(ui, card_key(card));
            }
        }
        Err(reason) => {
            ui.add_enabled(false, egui::Button::new(label));
            ui.weak(reason);
        }
    }
    ui.weak(effect);
    if let Some(error) = ui.data(|data| data.get_temp::<String>(failed)) {
        ui.colored_label(theme::AMBER(), error);
    }
    if widgets::disclosure(ui, "old", l.t("Open the old result", "Otwórz stary wynik")) {
        record(ui, l, task);
    }
    let label = l.t("Open the current measurement", "Otwórz bieżący pomiar");
    match &now.page {
        Some(page) => link(b, ui, label, page.clone()),
        None => {
            ui.add_enabled(false, egui::Button::new(label));
            ui.weak(l.t(
                "The point is not in the current data",
                "Punktu nie ma w bieżących danych",
            ));
        }
    }
}

/// Queues a check of the current data. True when this click queued it.
fn queue_button(
    b: &mut Board<'_>,
    ui: &mut Ui,
    label: &str,
    point: &problems::Point,
    name: &str,
    failed: egui::Id,
) -> bool {
    let l = b.l;
    let mut queued = false;
    let ready = !name.is_empty() && !b.busy;
    let button = ui.add_enabled(ready, egui::Button::new(label));
    if widgets::reveal_focus(button).clicked() {
        match point.freeze(b.w) {
            Ok(target) => {
                ui.data_mut(|data| data.remove_temp::<String>(failed));
                b.store_action = Some(pulse::verification::Action::Queue {
                    target: Box::new(target),
                    requested_by: name.into(),
                });
                queued = true;
            }
            Err(error) => {
                ui.data_mut(|data| data.insert_temp(failed, error.to_string()));
            }
        }
    }
    if b.busy {
        ui.weak(review_queue::busy_note(l));
    }
    if name.is_empty() {
        ui.weak(l.t(
            "Type your name: a check records who asked for it",
            "Wpisz imię: sprawdzenie zapisuje, kto o nie poprosił",
        ));
    }
    queued
}

/// The pass in which the tree last drew the name field.
fn tree_name_field() -> egui::Id {
    egui::Id::unique("check-again-name-field")
}

/// A pass back counts too: the list may be drawn before the tree.
fn tree_has_name_field(ui: &Ui) -> bool {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data(|data| data.get_temp::<u64>(tree_name_field()))
        .is_some_and(|drawn| pass.saturating_sub(drawn) <= 1)
}

/// What `problems::name_field` holds, for a screen where its field is drawn elsewhere.
fn typed_name(ui: &Ui, requester: &str) -> String {
    ui.data(|data| data.get_temp(egui::Id::unique("workbench-actor")))
        .unwrap_or_else(|| requester.to_owned())
}

/// Above the tree: each out-of-date check of the panel, with the button that queues it again or
/// the reason there is none.
pub(in crate::solution::board) fn check_again(
    b: &mut Board<'_>,
    ui: &mut Ui,
    outdated: &[String],
    elsewhere: usize,
) {
    let (l, w) = (b.l, b.w);
    if outdated.is_empty() && elsewhere == 0 {
        return;
    }
    let Some(staleness) = b.staleness else {
        return;
    };
    let tasks = b.tasks.map_or(&[][..], |tasks| tasks.all());
    let all = cards(staleness);
    let queueable = outdated.iter().any(|id| {
        let task = tasks.iter().find(|task| task.id == *id);
        let card = all.iter().find(|card| card.owner == Owner::Task(id));
        task.zip(card)
            .is_some_and(|(task, card)| again(l, card, &now(w, tasks, &all, task)).is_ok())
    });
    let (label, effect) = again_words(l);
    crate::solution::look::stack::words(ui, |ui| {
        if elsewhere > 0 {
            ui.weak(format!(
                "{}: {elsewhere}",
                l.t(
                    "Out of date in other parts of the lab",
                    "Nieaktualne w innych częściach laboratorium"
                )
            ));
        }
        // A button is never disabled for a name that has no field in sight.
        let name = if queueable {
            let pass = ui.ctx().cumulative_pass_nr();
            ui.data_mut(|data| data.insert_temp(tree_name_field(), pass));
            problems::name_field(ui, l, b.requester)
        } else {
            String::new()
        };
        for id in outdated {
            let Some(task) = tasks.iter().find(|task| task.id == *id) else {
                continue;
            };
            let card = all.iter().find(|card| card.owner == Owner::Task(id));
            // An id of its own: the name field above goes once nothing can be queued, and the
            // focus has to stay on the row.
            let own = egui::UiBuilder::new().scope_id(egui::Id::unique(("check-again", id)));
            ui.scope_builder(own, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(15.0, 15.0), egui::Sense::hover());
                    sign::sign(ui, rect, sign::Sign::Warning, theme::AMBER());
                    let title = egui::RichText::new(subject(l, w, &task.target).title).strong();
                    widgets::anchor(ui, row_key(id), title, !b.busy);
                });
                let Some(card) = card else {
                    return;
                };
                ui.colored_label(theme::AMBER(), headline(l, card.cause));
                match again(l, card, &now(w, tasks, &all, task)) {
                    Ok(point) => {
                        let failed = ui.make_persistent_id("check-again-error");
                        if queue_button(b, ui, label, &point, name.trim(), failed) {
                            // The button goes once the check is stored; its row stays.
                            widgets::refocus(ui, row_key(id));
                        }
                        ui.weak(effect);
                        if let Some(error) = ui.data(|data| data.get_temp::<String>(failed)) {
                            ui.colored_label(theme::AMBER(), error);
                        }
                    }
                    Err(reason) => {
                        ui.weak(reason);
                    }
                }
            });
        }
    });
}

/// The stored check as it was saved, with the inputs it was frozen with.
pub(in crate::solution::board) fn record(ui: &mut Ui, l: Lang, task: &Task) {
    ui.indent("old-record", |ui| {
        crate::solution::pins::summary(ui, l, &task.target);
        for attempt in &task.attempts {
            ui.label(check_place(l, &task.id, &attempt.id));
            ui.label(format!(
                "{}: {}",
                l.t("Asked for by", "Poprosił(a)"),
                attempt.requested_by
            ));
            ui.label(answer(l, attempt.observation.as_ref()));
            if let Some(finding) = &attempt.finding {
                ui.label(format!(
                    "{} {} · {}",
                    l.t("Proposed finding", "Proponowany wynik"),
                    finding.id,
                    finding.author
                ));
            }
            if let Some(assessment) = &attempt.assessment {
                ui.label(format!(
                    "{}: {} · {} · {}",
                    l.t("Judgement", "Ocena"),
                    decision_word(l, assessment.decision),
                    assessment.reviewer,
                    assessment.reason
                ));
            }
        }
    });
}

/// The database is open but the comparison did not work out: say what stopped it.
fn failed(ui: &mut Ui, l: Lang, w: &SolutionView, tasks: &[Task]) {
    let made = problems::made(w, Some(tasks), None, l);
    let slot = egui::Id::unique("old-results-read-error");
    let error = review_queue::kept(ui, slot, made, || {
        Staleness::project(&Sources {
            current: w,
            prior: None,
            tasks,
            journal: None,
        })
        .err()
        .map(|error| error.to_string())
    });
    ui.colored_label(
        theme::AMBER(),
        l.t(
            "The saved checks and judgements could not be compared with the current files.",
            "Nie udało się porównać zapisanych sprawdzeń i ocen z bieżącymi plikami.",
        ),
    );
    if let Some(error) = error.as_deref() {
        ui.weak(error);
    }
}
