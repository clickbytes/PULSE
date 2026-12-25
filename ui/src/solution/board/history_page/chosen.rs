use super::steps::counted;
use super::*;
use crate::solution::look;

pub(super) fn claim_at(b: &mut Board<'_>, ui: &mut Ui, shown: &Shown<'_>) {
    let (l, w) = (b.l, b.w);
    let Some(at) = state(&shown.axis, shown.index) else {
        return;
    };
    let tasks = b.tasks.map(|tasks| tasks.all()).unwrap_or_default();
    let title = format!(
        "{} {}",
        l.t("The claim at step", "Teza na etapie"),
        shown.axis.steps[shown.index].id
    );
    look::card(ui, None, &title, None, |ui| {
        ui.label(format!(
            "{}: {}",
            l.t("State, as the file gives it", "Stan według pliku"),
            versions::status_word(l, &at.status, !at.disagreeing.is_empty())
        ));
        let Some(current) = &at.version else {
            ui.weak(l.t(
                "No version of the claim is written down by this step.",
                "Do tego etapu nie zapisano żadnej wersji tezy.",
            ));
            for (revision, row) in &at.elsewhere {
                counted(b, ui, shown, row, *revision);
            }
            return;
        };
        ui.label(format!(
            "{} · {} {}",
            versions::version(l, current.revision),
            l.t("since step", "od etapu"),
            current.since
        ));
        ui.label(format!(
            "{}: {}",
            l.t("Where it applies", "Gdzie obowiązuje"),
            current.scope
        ));
        let published = current.revision == shown.experiment.evaluation.claim.revision;
        let texts = wording(w, shown.experiment, tasks, current.revision);
        if texts.is_empty() {
            ui.weak(l.t(
                "The wording of this version is not written down.",
                "Treści tej wersji nie zapisano.",
            ));
        } else {
            ui.weak(if published {
                l.t(
                    "Wording published now for this version:",
                    "Treść dziś opublikowana dla tej wersji:",
                )
            } else {
                l.t(
                    "Wording saved by local checks of this version:",
                    "Treść zapisana przez lokalne sprawdzenia tej wersji:",
                )
            });
            for text in &texts {
                ui.label(text);
            }
        }
        let (label, page) = if published {
            (
                l.t("Open this version", "Otwórz tę wersję"),
                Page::Claim(shown.key.clone()),
            )
        } else {
            (
                l.t(
                    "This version beside the current one",
                    "Ta wersja obok obecnej",
                ),
                Page::ClaimCompare(shown.key.clone()),
            )
        };
        versions::link(b, ui, label, page);
        look::hairline(ui);
        ui.strong(format!(
            "{}: {} · {}: {}",
            l.t("Results for", "Wyniki za"),
            at.supporting.len(),
            l.t("against", "przeciw"),
            at.disagreeing.len()
        ));
        for row in at.supporting.iter().chain(&at.disagreeing) {
            counted(b, ui, shown, row, current.revision);
        }
        if at.supporting.is_empty() && at.disagreeing.is_empty() {
            ui.weak(l.t(
                "No result is written down for this version by this step. That says nothing in its favour.",
                "Do tego etapu nie zapisano wyniku dla tej wersji. To nie przemawia na jej korzyść.",
            ));
        }
        for (revision, row) in &at.elsewhere {
            ui.weak(format!(
                "{} · {}",
                l.t("Not counted, it names", "Nie wliczono, dotyczy"),
                versions::version(l, *revision)
            ));
            counted(b, ui, shown, row, *revision);
        }
        for finding in &at.unlinked {
            ui.weak(format!(
                "{finding} · {}",
                l.t(
                    "linked to no version of the claim",
                    "nie powiązano z żadną wersją tezy"
                )
            ));
        }
    });
}

pub(super) fn with_now(b: &mut Board<'_>, ui: &mut Ui, shown: &Shown<'_>) {
    let l = b.l;
    let last = shown.axis.steps.len() - 1;
    if shown.index >= last {
        return;
    }
    if !widgets::disclosure(
        ui,
        "history-with-now",
        l.t(
            "Compare this step with now",
            "Porównaj ten etap ze stanem obecnym",
        ),
    ) {
        return;
    }
    let (Some(then), Some(now), Some(delta)) = (
        state(&shown.axis, shown.index),
        state(&shown.axis, last),
        since_then(&shown.axis, shown.index),
    ) else {
        return;
    };
    let title = format!(
        "{} {} → {} {}",
        l.t("Step", "Etap"),
        shown.axis.steps[shown.index].id,
        l.t("now, step", "teraz, etap"),
        shown.axis.steps[last].id
    );
    look::card(ui, None, &title, None, |ui| {
        let word =
            |at: &At| versions::status_word(l, &at.status, !at.disagreeing.is_empty()).to_owned();
        ui.label(format!(
            "{}: {} → {}",
            l.t("State", "Stan"),
            word(&then),
            word(&now)
        ));
        let applies = |at: &At| match &at.version {
            Some(version) => format!(
                "{} ({})",
                versions::version(l, version.revision),
                version.scope
            ),
            None => l.t("not written down", "nie zapisano").into(),
        };
        ui.label(format!(
            "{}: {} → {}",
            l.t("Version", "Wersja"),
            applies(&then),
            applies(&now)
        ));
        for (salt, heading, rows, revision) in [
            (
                "added",
                l.t("Counted now, not then", "Liczone teraz, wtedy nie"),
                &delta.added,
                now.version.as_ref(),
            ),
            (
                "dropped",
                l.t("Counted then, not now", "Liczone wtedy, teraz nie"),
                &delta.dropped,
                then.version.as_ref(),
            ),
        ] {
            ui.push_id(salt, |ui| {
                ui.strong(format!("{heading}: {}", rows.len()));
                let revision = revision.map_or(0, |version| version.revision);
                for row in rows {
                    counted(b, ui, shown, row, revision);
                }
            });
        }
        ui.label(format!(
            "{}: {}",
            l.t("Steps listed after it", "Etapy na liście po nim"),
            delta.later_steps.join(", ")
        ));
        let changed = then
            .version
            .as_ref()
            .zip(now.version.as_ref())
            .is_some_and(|(then, now)| then.revision != now.revision);
        if changed {
            versions::link(
                b,
                ui,
                l.t("Compare the versions", "Porównaj wersje"),
                Page::ClaimCompare(shown.key.clone()),
            );
        }
    });
}
