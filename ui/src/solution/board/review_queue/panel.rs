//! The left panel "To review": what waits, and what the history file records besides.
use super::*;
use crate::{icons::Icon, solution::look};

/// The left panel "To review".
pub(in crate::solution::board) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let l = b.l;
    let items = listed(b, ui);
    let count = judgeable(&items);
    let heading = egui::Id::unique("review-queue-heading");
    let title = format!(
        "{} ({count})",
        l.t("Waiting for your judgement", "Czeka na twoją ocenę")
    );
    let title = look::text(title, 11.5, true).color(theme::TEXT_2());
    widgets::anchor(ui, heading, title, true);
    if b.tasks.is_none() {
        ui.weak(l.t(
            "No local check database is open, so nothing can be judged here.",
            "Nie otwarto lokalnej bazy sprawdzeń, więc nie ma tu czego ocenić.",
        ));
        let open = l.t("Open local checks", "Otwórz lokalne sprawdzenia");
        if look::button(ui, open, look::ButtonStyle::Soft).clicked() {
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
        look::hairline(ui);
        if first_unchecked {
            look::label(ui, l.t("Not checked here yet", "Jeszcze tu nie sprawdzone"));
        }
        let (icon, kind) = sort(l, item.kind);
        entry(ui, &item.id, icon, |ui| {
            match &item.page {
                Some(page) => b.utility_link(ui, Panel::Review, &item.title, page.clone()),
                None => {
                    ui.label(&item.title);
                }
            }
            ui.weak(kind);
            ui.weak(&item.detail);
            if item.kind == Kind::Unchecked {
                only_described(ui, l);
            }
            if let Some(note) = &item.note {
                ui.weak(note);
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
    history(b, ui);
}

fn sort(l: Lang, kind: Kind) -> (Icon, &'static str) {
    match kind {
        Kind::Proposed => (Icon::Relations, l.t("Local check", "Lokalne sprawdzenie")),
        Kind::Outdated => (Icon::History, l.t("Old judgement", "Dawna ocena")),
        Kind::Unchecked => (
            Icon::Alert,
            l.t("Result in the history file", "Wynik z pliku historii"),
        ),
    }
}

/// A sign at the left, the words under each other beside it.
fn entry(ui: &mut Ui, id: &str, icon: Icon, add: impl FnOnce(&mut Ui)) {
    ui.push_id(id, |ui| {
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(15.0, 18.0), egui::Sense::hover());
            let at = egui::Rect::from_center_size(rect.center(), egui::vec2(15.0, 15.0));
            crate::icons::paint(ui, icon, at, theme::TEXT_3());
            ui.vertical(add);
        });
    });
}

fn only_described(ui: &mut Ui, l: Lang) {
    let words = l.t("only described", "tylko opisane");
    look::origin(ui, look::Origin::Declared, words);
}

/// Older support and new versions, only where the history file records them. There is nothing to
/// judge here, so they are not counted.
fn history(b: &mut Board<'_>, ui: &mut Ui) {
    let l = b.l;
    let tasks = b.tasks.map(|tasks| tasks.all());
    let made = (
        problems::made(b.w, tasks, b.staleness, b.l),
        b.scope.clone(),
    );
    let rows = kept(ui, egui::Id::unique("review-queue-history"), made, || {
        problems::collect(b.w, tasks, b.staleness, b.l)
            .into_iter()
            .filter(|row| row.id.starts_with("older:") || row.id.starts_with("changed:"))
            .filter(|row| !row.projects.is_disjoint(&b.scope))
            .collect::<Vec<_>>()
    });
    if rows.is_empty() {
        return;
    }
    look::hairline(ui);
    let words = l.t("Also in the history", "Także w historii");
    look::label(ui, words);
    for row in rows.iter() {
        let (icon, kind) = if row.id.starts_with("older:") {
            (Icon::History, l.t("Old support", "Dawne wsparcie"))
        } else {
            (Icon::Relations, l.t("New version", "Nowa wersja"))
        };
        entry(ui, &row.id, icon, |ui| {
            if let Ok(page) = &row.page {
                b.utility_link(ui, Panel::Review, &row.title, page.clone());
            }
            ui.weak(format!("{kind} · {}", row.detail));
            only_described(ui, l);
        });
    }
}
