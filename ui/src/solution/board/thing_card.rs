//! The card beside a row: what exactly the thing is, without leaving the current page.
use super::*;
use crate::solution::board::claim_compare as versions;
use crate::solution::look::{hover_card, Ink};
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

/// The version and status rows of a page, the same words as on its card.
pub(super) fn facts(ui: &mut Ui, l: Lang, w: &SolutionView, page: &Page) {
    let target = match page {
        Page::Claim(key) | Page::ClaimCompare(key) | Page::ClaimImpact(key) => {
            TreeTarget::Claim(key.clone())
        }
        Page::Finding(key, finding) => TreeTarget::Finding(key.clone(), finding.clone()),
        Page::Run(key, at) => TreeTarget::Run(key.clone(), at.clone()),
        Page::Explorer(target, _) => target.clone(),
        _ => return,
    };
    let content = collect(l, w, &target);
    let version = content.version.as_deref();
    let status = content.status.as_deref();
    for (key, value) in [
        (l.t("Version", "Wersja"), version),
        (l.t("Status", "Stan"), status),
    ] {
        if let Some(value) = value {
            crate::solution::look::key_value(ui, key, value, |_| {});
        }
    }
    // The step of the history file behind the claim's status, when the file declares one.
    let step = match &target {
        TreeTarget::Claim(key) if content.waits => key.resolve(w).and_then(|experiment| {
            let revision = experiment.evaluation.claim.revision;
            versions::declared(experiment)
                .and_then(|record| versions::latest_step(record, revision))
        }),
        _ => None,
    };
    if let Some(step) = step {
        ui.weak(format!(
            "{} {} · {}",
            l.t("recorded at step", "zapisane w kroku"),
            step.id,
            l.t("needs your decision", "do Twojej decyzji")
        ));
    } else if content.waits {
        ui.weak(l.t("needs your decision", "do Twojej decyzji"));
    } else if content.described_only {
        ui.weak(l.t("only described", "tylko opisane"));
    }
}

/// The content of the card. `attach` decides when and where it is shown; `height` is the room
/// its body may take before it scrolls.
fn card(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    target: &TreeTarget,
    content: &Card,
    height: f32,
) -> Option<CardAction> {
    let name = content.name.as_deref().or(content.title.as_deref());
    let kind = match name {
        Some(_) => format!("{} {}", content.kind, content.id),
        None => content.kind.to_owned(),
    };
    let head = hover_card::Head {
        kind: &kind,
        title: name.unwrap_or(&content.id),
        ink: ink(target, content.warn),
    };
    hover_card::show(ui, &head, |ui| {
        egui::ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| body(ui, l, w, target, content))
            .inner
    })
}

fn ink(target: &TreeTarget, warn: bool) -> Ink {
    match target {
        TreeTarget::Claim(_) => Ink::Claim,
        TreeTarget::Question(_) => Ink::Question,
        TreeTarget::Experiment(_) => Ink::Experiment,
        TreeTarget::Finding(..) if warn => Ink::Conflict,
        TreeTarget::Finding(..) => Ink::Finding,
        TreeTarget::Run(..) => Ink::Run,
        TreeTarget::Dataset(_) | TreeTarget::DeclaredData(..) => Ink::Data,
        _ => Ink::Other,
    }
}

fn body(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    target: &TreeTarget,
    content: &Card,
) -> Option<CardAction> {
    let mut action = None;
    if content.name.is_some() {
        if let Some(title) = &content.title {
            ui.strong(title);
        }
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
    hover_card::pair(
        ui,
        l.t("Version", "Wersja"),
        content
            .version
            .as_deref()
            .unwrap_or_else(|| l.t("no version", "bez wersji")),
        Ink::Text,
    );
    hover_card::pair(
        ui,
        l.t("Status", "Stan"),
        content
            .status
            .as_deref()
            .unwrap_or_else(|| l.t("none is written down", "nie zapisano")),
        if content.warn && content.status.is_some() {
            Ink::Amber
        } else {
            Ink::Text
        },
    );
    if content.waits {
        hover_card::badge(
            ui,
            l.t("needs your decision", "do Twojej decyzji"),
            Ink::Claim,
        );
    }
    if content.described_only {
        hover_card::badge(ui, l.t("only described", "tylko opisane"), Ink::Accent);
    }
    if !content.exact.is_empty() {
        ui.weak(l.t("Exact words", "Dokładne brzmienie"));
        for words in &content.exact {
            ui.label(words);
        }
    }
    if !content.links.is_empty() {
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
