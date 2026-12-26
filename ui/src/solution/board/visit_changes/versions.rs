//! The versions of the claim at hand, as its history file writes them.
use super::*;
use crate::solution::look::{self, ButtonStyle, Ink};

/// The claim of the open page, else the first one of the open project, else the first of the lab.
fn at_hand(board: &Board<'_>) -> Option<workbench::ClaimKey> {
    let experiments = &board.w.view.experiments;
    board
        .nav
        .current
        .experiment
        .as_ref()
        .and_then(|focus| experiments.get(&focus.id))
        .or_else(|| {
            experiments
                .values()
                .find(|experiment| experiment.node == board.scope_node)
        })
        .or_else(|| experiments.values().next())
        .map(workbench::ClaimKey::new)
}

pub(super) fn show(board: &mut Board<'_>, ui: &mut Ui) {
    let l = board.l;
    let w = board.w;
    let Some(key) = at_hand(board) else {
        return;
    };
    let Some(experiment) = key.resolve(w) else {
        return;
    };
    let Some(record) = claim_compare::declared(experiment) else {
        return;
    };
    let claim = &experiment.evaluation.claim;
    let mut versions: Vec<_> = record.revision_history.iter().collect();
    versions.sort_by_key(|entry| std::cmp::Reverse(entry.revision));
    let count = versions.len().to_string();
    let previous = claim_compare::previous_revision(experiment, &[]);
    let changed = previous
        .and_then(|previous| claim_compare::contested_between(record, previous, claim.revision));
    // Where the claim applies is named only when the two versions write it differently.
    let scope = |revision: i64| {
        let entry = versions.iter().find(|entry| entry.revision == revision)?;
        Some(&entry.scope)
    };
    let narrowed = previous.and_then(scope) != scope(claim.revision);
    let title = format!(
        "{} {}",
        l.t("Versions of claim", "Wersje tezy"),
        claim.alias
    );
    view_pane::show_words(ui, "claim-versions", &title, Some(&count), false, |ui| {
        for entry in &versions {
            let current = entry.revision == claim.revision;
            look::token(
                ui,
                &format!("{} {}", l.t("version", "wersja"), entry.revision),
                Ink::Claim,
            );
            let mut words = format!(
                "{} · {} {}",
                entry.scope,
                l.t("since step", "od kroku"),
                entry.from
            );
            if current {
                words.push_str(l.t(" · current", " · bieżąca"));
            }
            ui.label(words);
            if current && entry.revision > 1 {
                let label = format!(
                    "{} {}",
                    l.t("Compare with version", "Porównaj z wersją"),
                    entry.revision - 1
                );
                let response = look::button(ui, &label, ButtonStyle::Primary);
                let page = Page::ClaimCompare(key.clone());
                board.utility_follow(widgets::reveal_focus(response), Panel::Changes, page);
            }
            look::origin(
                ui,
                look::Origin::Declared,
                l.t("only described", "tylko opisane"),
            );
            look::hairline(ui);
            if let Some(step) = changed.as_ref().filter(|_| current) {
                look::pill(ui, &claim_page::changed_words(l, &step.id), Ink::Amber);
                let version = format!("{} {}", l.t("version", "wersja"), entry.revision);
                ui.label(if narrowed {
                    let applies = l.t("where it applies", "gdzie obowiązuje");
                    format!("{applies}, {version}")
                } else {
                    version
                });
                look::origin(
                    ui,
                    look::Origin::Declared,
                    l.t("only described", "tylko opisane"),
                );
                look::hairline(ui);
            }
        }
    });
}
