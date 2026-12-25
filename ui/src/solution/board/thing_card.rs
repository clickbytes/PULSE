//! The card beside a row: what exactly the thing is, without leaving the current page.
use super::*;
use content::{collect, Card};
use eframe::egui::Id;

mod content;
mod hover;
#[cfg(test)]
mod tests;

pub(super) use hover::attach;

const LINKS: usize = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CardAction {
    Open,
    QuickLook,
    Close,
}

pub(super) fn has_card(target: &TreeTarget) -> bool {
    matches!(
        target,
        TreeTarget::Claim(_)
            | TreeTarget::Question(_)
            | TreeTarget::Experiment(_)
            | TreeTarget::Finding(..)
            | TreeTarget::Run(..)
            | TreeTarget::Document(_)
            | TreeTarget::Dataset(_)
    )
}

fn buttons_slot() -> Id {
    Id::unique("thing-card-buttons")
}

/// The content of the card. `attach` decides when and where it is shown.
fn card(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    target: &TreeTarget,
    content: &Card,
) -> Option<CardAction> {
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        ui.weak(content.kind);
        ui.strong(&content.id);
    });
    if let Some(name) = &content.name {
        ui.strong(name);
    }
    if let Some(title) = &content.title {
        ui.strong(title);
    }
    match &content.summary {
        Some(summary) => {
            ui.label(summary);
        }
        None => {
            ui.weak(l.t(
                "No summary in plain words is written",
                "Nie zapisano streszczenia prostymi słowami",
            ));
        }
    }
    if let Some(revision) = content.written_for {
        ui.weak(format!(
            "{} {revision}.",
            l.t(
                "A name and summary are written only for version",
                "Nazwa i streszczenie są zapisane tylko dla wersji"
            )
        ));
    }
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.weak(l.t("Version", "Wersja"));
        ui.label(
            content
                .version
                .as_deref()
                .unwrap_or_else(|| l.t("no version", "bez wersji")),
        );
    });
    ui.horizontal_wrapped(|ui| {
        ui.weak(l.t("Status", "Stan"));
        match &content.status {
            Some(status) if content.warn => {
                ui.colored_label(theme::AMBER(), status);
            }
            Some(status) => {
                ui.label(status);
            }
            None => {
                ui.label(l.t("none is written down", "nie zapisano"));
            }
        }
    });
    if content.described_only {
        ui.weak(l.t("only described", "tylko opisane"));
    }
    if !content.exact.is_empty() {
        ui.separator();
        ui.weak(l.t("Exact words", "Dokładne brzmienie"));
        for words in &content.exact {
            ui.label(words);
        }
    }
    if !content.links.is_empty() {
        ui.separator();
        ui.weak(l.t("Connected to", "Powiązane z"));
        for link in content.links.iter().take(LINKS) {
            ui.label(link);
        }
        if content.links.len() > LINKS {
            ui.weak(format!(
                "{} {}",
                l.t("More on its page:", "Więcej na jej stronie:"),
                content.links.len() - LINKS
            ));
        }
    }
    ui.separator();
    let mut buttons = Vec::new();
    ui.horizontal_wrapped(|ui| {
        let mut offer = |ui: &mut Ui, label: &str, chosen: CardAction| {
            let response = widgets::reveal_focus(ui.link(label));
            buttons.push(response.id);
            if response.clicked() {
                action = Some(chosen);
            }
        };
        if explorer::open_page(w, target).is_some() {
            offer(
                ui,
                l.t("Open this page", "Otwórz tę stronę"),
                CardAction::Open,
            );
            offer(
                ui,
                l.t("Quick look", "Szybki podgląd"),
                CardAction::QuickLook,
            );
        }
        offer(ui, l.t("Close", "Zamknij"), CardAction::Close);
    });
    ui.data_mut(|data| data.insert_temp(buttons_slot(), buttons));
    action
}
