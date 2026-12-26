//! Details, the right place: the selected record, then its links, fields and evidence as folding
//! sections of one column.
mod evidence;

use super::super::look::{self, ButtonStyle, Ink};
use super::super::widgets::Lang;
use super::Cx;
use crate::inspector::{first_paragraph, plain_text};
use crate::{icons, theme, Model, PanelAction, Tab};
use eframe::egui::{self, vec2, Sense, Ui};
use pulse::command::Command;
use pulse::view::{Inspector, Presence, RevSpec};
use std::collections::BTreeSet;

const KIND_ICON: f32 = 16.0;
const TITLE: f32 = 14.0;
const WORDS: f32 = 12.5;
const SMALL: f32 = 12.0;

#[derive(Default)]
pub(super) struct State {
    /// The sections the person closed.
    folded: BTreeSet<&'static str>,
}

pub(super) fn show(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>) {
    let l = cx.l;
    let m: &Model = cx.m;
    let out: &mut Vec<Command> = cx.out;
    let acts: &mut Vec<PanelAction> = cx.acts;
    let loading = m.pending_inspector.as_ref().map(|(rev, id)| {
        format!(
            "{} {id} {} {}\u{2026}",
            l.t("loading", "wczytywanie"),
            l.t("at", "dla"),
            m.rev_short(rev)
        )
    });
    // The prior record's answer stays while the next one loads.
    let answer = m
        .inspector
        .as_ref()
        .filter(|((revision, _), _)| revision == &m.ui.revision)
        .map(|(_, answer)| answer);
    if let Some(words) = &loading {
        look::stack::note(ui, |ui| muted(ui, words));
    }
    let Some(answer) = answer else {
        if loading.is_none() {
            nothing(ui, l, m);
        }
        return;
    };
    if loading.is_some() {
        ui.disable();
    }
    let i = match answer {
        Ok(i) => i,
        Err(e) => {
            look::stack::note(ui, |ui| {
                ui.colored_label(theme::ROSE(), format!("{}: {e}", l.t("Error", "Błąd")));
            });
            return;
        }
    };
    if let Presence::Absent { at } = &i.presence {
        let words = format!("{} {} {at}", i.id, l.t("is absent at", "nie istnieje w"));
        look::notice(ui, Ink::Rose, "", &words);
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("repo-details")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // The heads of the sections touch what stands above them.
            ui.spacing_mut().item_spacing.y = 0.0;
            record(ui, l, m, i, acts);
            evidence::show(ui, state, l, m, i, out, acts);
        });
}

fn nothing(ui: &mut Ui, l: Lang, m: &Model) {
    let context = m.ui.selected.as_deref().map_or_else(
        || l.t("No record selected", "Nie wybrano rekordu").to_owned(),
        |id| format!("{}: {id}", l.t("Selection", "Wybrany")),
    );
    look::empty(ui, &context);
    look::empty(
        ui,
        l.t(
            "Choose a record in Records or Queue",
            "Wybierz rekord w Rekordach lub w Kolejce",
        ),
    );
}

fn muted(ui: &mut Ui, words: &str) {
    let words = look::text(words, SMALL, false).color(theme::TEXT_3());
    ui.add(egui::Label::new(words).wrap());
}

/// What the record says about itself: id, title, status, the ways onward and the lead.
fn record(ui: &mut Ui, l: Lang, m: &Model, i: &Inspector, acts: &mut Vec<PanelAction>) {
    if m.ui.revision != RevSpec::Head {
        let words = format!(
            "{} {}; {}",
            l.t("Viewing", "Widok"),
            m.revision_label(),
            l.t(
                "later corrections shown in amber",
                "późniejsze poprawki na bursztynowo"
            )
        );
        look::notice(ui, Ink::Amber, "", &words);
    }
    let retro = m
        .retro
        .as_ref()
        .filter(|((revision, id), _)| revision == &m.ui.revision && id == &i.id)
        .map(|(_, answer)| answer);
    let retro_loading = m
        .pending_retro
        .as_ref()
        .is_some_and(|(revision, id)| revision == &m.ui.revision && id == &i.id);
    look::stack::side(ui, |ui| {
        look::row::strip(ui, |ui| {
            let kind = i.kind.as_deref().unwrap_or("");
            let ink = super::records::kind_ink(kind);
            if i.kind.is_some() {
                let (rect, _) = ui.allocate_exact_size(vec2(KIND_ICON, KIND_ICON), Sense::hover());
                icons::paint(ui, icons::for_kind(kind), rect, ink.color());
            }
            look::token(ui, &i.id, Ink::Text);
            if i.kind.is_some() {
                muted(ui, &super::tabs::kind_name(l, kind));
            }
            muted(ui, &i.commit);
        });
        for warning in &i.warnings {
            look::notice(ui, Ink::Amber, "", warning);
        }
        if let Some(title) = &i.title {
            let title = look::text(title, TITLE, true).color(theme::TEXT());
            ui.add(egui::Label::new(title).wrap());
        }
        look::row::strip(ui, |ui| {
            if let Some(status) = &i.status {
                look::pill(ui, status, super::queue::status_ink(status));
            }
            history_link(ui, l, i.history.len(), acts);
            if retro_loading {
                muted(
                    ui,
                    l.t(
                        "loading corrections\u{2026}",
                        "wczytywanie poprawek\u{2026}",
                    ),
                );
            }
            if let Some(Ok(r)) = retro {
                if r.status_changed {
                    let now = r.now.status.as_deref();
                    let now = now.unwrap_or_else(|| l.t("absent", "brak rekordu"));
                    let words =
                        format!("{}: {now}", l.t("later correction", "późniejsza poprawka"));
                    look::pill(ui, &words, Ink::Amber);
                }
            }
        });
        if i.presence == Presence::Present {
            ways(ui, l, i, acts);
        }
        if let Some(Err(e)) = retro {
            let words = l.t(
                "Error: cannot show later corrections",
                "Błąd: nie można pokazać poprawek",
            );
            ui.colored_label(theme::ROSE(), format!("{words}: {e}"));
        }
        let lead = i
            .statement
            .clone()
            .or_else(|| i.body.as_deref().and_then(first_paragraph));
        if let Some(lead) = lead {
            let lead = look::text(plain_text(&lead), WORDS, false).color(theme::TEXT_2());
            ui.add(egui::Label::new(lead).wrap());
        }
    });
}

/// "N status changes"; a click brings History forward.
fn history_link(ui: &mut Ui, l: Lang, n: usize, acts: &mut Vec<PanelAction>) {
    if n == 0 {
        return;
    }
    let words = if n == 1 {
        l.t("status change", "zmiana statusu")
    } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) {
        l.t("status changes", "zmiany statusu")
    } else {
        l.t("status changes", "zmian statusu")
    };
    let words = format!("{n} {words}");
    let icon = icons::Icon::ArrowUpRight;
    if look::button_with_icon(ui, icon, &words, ButtonStyle::Link).clicked() {
        acts.push(PanelAction::FocusTab(Tab::History));
    }
}

fn ways(ui: &mut Ui, l: Lang, i: &Inspector, acts: &mut Vec<PanelAction>) {
    look::row::tools(ui, |ui| {
        let words = l.t("Open in tab", "Otwórz w karcie");
        let open = look::button(ui, words, ButtonStyle::Primary).on_hover_text(l.t(
            "Open the full record in its own tab",
            "Otwórz cały rekord w osobnej karcie",
        ));
        if open.clicked() {
            acts.push(PanelAction::OpenRecord(i.id.clone()));
        }
        let words = l.t("Show relations", "Pokaż powiązania");
        let relations = look::button(ui, words, ButtonStyle::Outline).on_hover_text(l.t(
            "Show relations for this record",
            "Pokaż powiązania tego rekordu",
        ));
        if relations.clicked() {
            acts.push(PanelAction::FocusTab(Tab::Relations));
        }
    });
}
