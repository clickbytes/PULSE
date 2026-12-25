use super::chosen::{claim_at, with_now};
use super::judgements::judgements;
use super::steps::steps;
use super::*;
use pulse::solution::experiment::history::HistoryProjection;

/// Narrower than this, the chosen state goes above the list of steps.
const TWO_COLUMNS: f32 = 900.;

pub(in crate::solution::board) fn show(b: &mut Board<'_>, ui: &mut Ui, loc: &Location) {
    let (l, w) = (b.l, b.w);
    crate::widgets::record_title(ui, PageKind::History.title(l));
    let Some(experiment) = subject(w, loc) else {
        if loc.experiment.is_some() {
            ui.colored_label(
                theme::AMBER(),
                l.t("Experiment unavailable", "Eksperyment niedostępny"),
            );
        }
        choose(b, ui, &loc.node);
        return;
    };
    let key = ClaimKey::new(experiment);
    header(b, ui, &key, experiment);
    let mut earlier = false;
    match experiment.history.as_ref() {
        None => {
            ui.label(l.t(
                "No history file is listed for this experiment, so there are no steps to show.",
                "Dla tego eksperymentu nie wskazano pliku historii, więc nie ma etapów do pokazania.",
            ));
        }
        Some(HistoryProjection::Unavailable { reason }) => {
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "The history file could not be used",
                    "Nie można użyć pliku historii",
                ),
            );
            ui.label(reason);
        }
        Some(HistoryProjection::Available(record)) => {
            earlier = timeline(b, ui, key, experiment, record);
        }
    }
    judgements(b, ui, experiment);
    full_list(b, ui, loc, experiment, earlier);
}

/// Takes the focus when "Back to now" takes itself away.
fn heading() -> egui::Id {
    egui::Id::unique("history-heading")
}

fn header(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, experiment: &Experiment) {
    let (l, w) = (b.l, b.w);
    let claim = &experiment.evaluation.claim;
    let title = format!(
        "{} {} · {}",
        l.t("Claim", "Teza"),
        claim.alias,
        l.t("history", "historia")
    );
    let title = egui::RichText::new(title).strong();
    widgets::anchor(ui, heading(), title, true);
    ui.weak(format!(
        "{} · {}",
        experiment.evaluation.scope.project, experiment.id
    ));
    ui.label(claim_now(l, experiment));
    ui.horizontal_wrapped(|ui| {
        versions::link(
            b,
            ui,
            l.t("Back to the claim", "Wróć do tezy"),
            Page::Claim(key.clone()),
        );
    });
    let others: Vec<_> = here(w, &experiment.node)
        .into_iter()
        .filter(|other| other.id != experiment.id && other.history.is_some())
        .collect();
    if !others.is_empty() {
        ui.weak(l.t(
            "Other histories here. No order is written down between their steps and these.",
            "Inne historie w tym miejscu. Nie zapisano kolejności między ich etapami a tymi.",
        ));
        ui.horizontal_wrapped(|ui| {
            for other in others {
                let page = Page::Workspace(PageKind::History, versions::location(other));
                versions::link(b, ui, &other.id, page);
            }
        });
    }
}

/// The header stands above every step, so its text says which version it is and from when.
pub(super) fn claim_now(l: Lang, experiment: &Experiment) -> String {
    let claim = &experiment.evaluation.claim;
    format!(
        "{} · {}: {}",
        versions::version(l, claim.revision),
        l.t("the text in the files now", "treść w plikach dziś"),
        claim.text
    )
}

/// What an earlier step leaves out, and what on the page it does not touch.
pub(super) fn earlier_hint(l: Lang) -> &'static str {
    l.t(
        "The state at this step counts nothing listed later. Judgements are not placed on steps and are all listed.",
        "Stan na tym etapie nie liczy późniejszych zapisów. Oceny nie są przypisane do etapów i są wszystkie na liście.",
    )
}

fn choose(b: &mut Board<'_>, ui: &mut Ui, node: &str) {
    let l = b.l;
    let rows = here(b.w, node);
    if rows.iter().any(|experiment| experiment.history.is_some()) {
        ui.label(l.t(
            "Each history file lists its own steps and no order is written down between files. Choose one.",
            "Każdy plik historii ma własne etapy i nie zapisano kolejności między plikami. Wybierz jeden.",
        ));
    } else {
        ui.label(l.t(
            "No experiment here has a history file, so there are no steps to show.",
            "Żaden eksperyment w tym miejscu nie ma pliku historii, więc nie ma etapów do pokazania.",
        ));
    }
    for experiment in &rows[widgets::page(ui, l, "history-choose", rows.len())] {
        let name = format!(
            "{} · {}",
            experiment.evaluation.scope.project, experiment.id
        );
        if experiment.history.is_some() {
            let page = Page::Workspace(PageKind::History, versions::location(experiment));
            versions::link(b, ui, &name, page);
        } else {
            ui.weak(format!(
                "{name} · {}",
                l.t("no history file", "brak pliku historii")
            ));
        }
    }
}

/// Returns whether an earlier step than the last listed one is chosen.
fn timeline(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: ClaimKey,
    experiment: &Experiment,
    record: &AuthoredHistory,
) -> bool {
    let l = b.l;
    let axis = axis(record);
    let Some(last) = axis.steps.len().checked_sub(1) else {
        return false;
    };
    if record.synthetic {
        ui.colored_label(
            theme::AMBER(),
            l.t("Made-up test data", "Zmyślone dane testowe"),
        );
    }
    ui.weak(l.t(
        "The history file gives the order of the steps and no dates. Steps, runs and results are only described in it.",
        "Plik historii podaje kolejność etapów, bez dat. Etapy, przebiegi i wyniki są w nim tylko opisane.",
    ));
    let id = egui::Id::unique((
        "history-step",
        &experiment.node,
        &experiment.id,
        &record.provenance.history.sha256,
    ));
    let index = ui
        .data(|d| d.get_temp::<String>(id))
        .and_then(|chosen| axis.steps.iter().position(|step| step.id == chosen))
        .unwrap_or(last);
    let mut picked = None;
    if index < last {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                theme::AMBER(),
                format!(
                    "{} {}",
                    l.t("As it was at step", "Stan na etapie"),
                    axis.steps[index].id
                ),
            )
            .on_hover_text(earlier_hint(l));
            ui.label(l.t(
                "You are looking at an earlier state.",
                "Oglądasz wcześniejszy stan.",
            ));
            if widgets::reveal_focus(ui.button(l.t("Back to now", "Wróć do teraz"))).clicked() {
                picked = Some(last);
                widgets::refocus(ui, heading());
            }
        });
    }
    let shown = Shown {
        key,
        experiment,
        axis,
        index,
    };
    if ui.available_width() >= TWO_COLUMNS {
        ui.columns(2, |columns| {
            steps(b, &mut columns[0], &shown, &mut picked);
            claim_at(b, &mut columns[1], &shown);
            with_now(b, &mut columns[1], &shown);
        });
    } else {
        claim_at(b, ui, &shown);
        with_now(b, ui, &shown);
        steps(b, ui, &shown, &mut picked);
    }
    for row in &shown.axis.tests {
        ui.weak(format!(
            "{}: {} {} {} · {}",
            l.t("Written down without a step", "Zapisane bez etapu"),
            row.source,
            l.t("is tested by", "jest sprawdzana przez"),
            row.target,
            row.qualification
        ));
        ui.weak(l.t(
            "The hypothesis itself is not written down in this history.",
            "Samej hipotezy ta historia nie zawiera.",
        ));
    }
    if let Some(picked) = picked {
        ui.data_mut(|d| {
            if picked == last {
                d.remove::<String>(id);
            } else {
                d.insert_temp(id, shown.axis.steps[picked].id.clone());
            }
        });
        ui.ctx().request_repaint();
    }
    index < last
}

/// The declared history as this page has always offered it, with the same picks.
fn full_list(
    b: &mut Board<'_>,
    ui: &mut Ui,
    loc: &Location,
    experiment: &Experiment,
    earlier: bool,
) {
    let l = b.l;
    let Some(source) = b.w.receipt.versions.get(&experiment.repo) else {
        return;
    };
    if earlier {
        ui.weak(l.t(
            "The full list below also holds later records.",
            "Pełna lista poniżej zawiera też późniejsze zapisy.",
        ));
    }
    if let Some(pick) = lineage::history(
        ui,
        l,
        experiment,
        &source.revision,
        b.history_focus.as_ref(),
    ) {
        let node = if loc.experiment.is_some() {
            loc.node.clone()
        } else {
            experiment.node.clone()
        };
        b.history_origin = Some(pick.target);
        b.out = Some(Navigate::Experiment {
            node,
            focus: pick.focus,
        });
    }
}
