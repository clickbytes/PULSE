//! The status history of the selected record, in the bottom panel.
use super::{queue::status_ink, tabs::kind_name, Cx};
use crate::solution::{
    look::{empty, label, pill, text, timeline::timeline, token, Ink},
    widgets::Lang,
};
use eframe::egui::{self, pos2, Ui};
use pulse::view::Presence;

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    let (m, l) = (&*cx.m, cx.l);
    // Not `Model::loading_inspector`: its sentence is English only.
    let loading = m.pending_inspector.as_ref().map(|(revision, id)| {
        format!(
            "{} {id} {} {}\u{2026}",
            l.t("loading", "wczytywanie"),
            l.t("at", "dla"),
            m.rev_short(revision)
        )
    });
    if let Some(words) = &loading {
        line(ui, words, Ink::Muted);
    }
    let Some((_, answer)) = m
        .inspector
        .as_ref()
        .filter(|((revision, _), _)| revision == &m.ui.revision)
    else {
        if loading.is_none() {
            nothing(ui, l, m.ui.selected.as_deref());
        }
        return;
    };
    if loading.is_some() {
        // The old record stays, greyed, until the new answer replaces it.
        ui.disable();
    }
    let i = match answer {
        Ok(i) => i,
        Err(e) => {
            line(ui, &format!("{}: {e}", l.t("Error", "Błąd")), Ink::Rose);
            return;
        }
    };
    let mut context = format!("{} · {}", i.id, i.commit);
    if let Some(kind) = &i.kind {
        context = format!("{context} · {}", kind_name(l, kind));
    }
    line(ui, &context, Ink::Muted);
    if let Presence::Absent { at } = &i.presence {
        let words = format!("{} {} {at}", i.id, l.t("is absent at", "nie istnieje w"));
        line(ui, &words, Ink::Muted);
        return;
    }
    if i.history.is_empty() {
        let words = l.t("no status changes recorded", "nie zapisano zmian statusu");
        line(ui, words, Ink::Muted);
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("repo-history")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                label(ui, l.t("Timeline", "Oś czasu"));
                line(ui, &changes(l, i.history.len()), Ink::Muted);
            });
            timeline(ui, |ui| {
                // The file order is oldest first; the newest stands on top.
                for (commit, status) in i.history.iter().rev() {
                    step(ui, commit, status);
                }
            });
        });
}

fn line(ui: &mut Ui, words: &str, ink: Ink) {
    let words = text(words, 12.0, false).color(ink.color());
    ui.add(egui::Label::new(words).wrap());
}

fn nothing(ui: &mut Ui, l: Lang, selected: Option<&str>) {
    let context = match selected {
        Some(id) => format!("{}: {id}", l.t("Selection", "Wybrany")),
        None => l.t("No record selected", "Nie wybrano rekordu").to_owned(),
    };
    let guidance = l.t(
        "Select a record to trace status changes",
        "Wybierz rekord, aby prześledzić zmiany statusu",
    );
    empty(ui, &format!("{context}\n{guidance}"));
}

fn changes(l: Lang, n: usize) -> String {
    let en = if n == 1 { "change" } else { "changes" };
    let pl = match (n % 10, n % 100) {
        _ if n == 1 => "zmiana",
        (2..=4, hundred) if !(12..=14).contains(&hundred) => "zmiany",
        _ => "zmian",
    };
    format!("{n} {}", l.t(en, pl))
}

/// One change. Not a `timeline_item`: that is a button, and there is nothing to do with a step.
/// The dot and the padding are its, so the two timelines look alike.
fn step(ui: &mut Ui, commit: &str, status: &str) {
    let ink = status_ink(status);
    let row = egui::Frame::new().inner_margin(10).show(ui, |ui| {
        ui.horizontal(|ui| {
            let commit = token(ui, commit, Ink::Muted);
            pill(ui, status, ink);
            commit.rect.center().y
        })
        .inner
    });
    let dot = pos2(row.response.rect.left() - 16.5, row.inner);
    ui.painter().circle_filled(dot, 4.5, ink.color());
}
