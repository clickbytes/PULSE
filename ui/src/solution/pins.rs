//! Surface the exact input the next save or local check can use.
use super::*;
#[cfg(test)]
mod tests;
use pulse::{
    command::{ExperimentFocus, Location},
    verification::FrozenSample,
};
use widgets::Lang;

pub(super) fn navigate(pin: &ExperimentSelection) -> Navigate {
    Navigate::Experiment {
        node: pin.node.clone(),
        focus: ExperimentFocus {
            id: pin.experiment.clone(),
            view: pin.view.clone(),
            sample: Some(pin.sample.clone()),
            rank: None,
        },
    }
}

pub(super) fn save(w: &SolutionView, path: &Path, keep: bool, selection: Location) -> Result<()> {
    if let Some(focus) = selection.experiment.filter(|e| e.sample.is_some()) {
        let sample = focus
            .visible_sample()
            .ok_or_else(|| Error("Selected sample is outside this view".into()))?;
        return w.save_experiment_selection(path, keep, &focus.id, &focus.view, sample);
    }
    w.save_selection(path, keep, selection.document, selection.sample)
}

pub(super) fn snapshot_hint(ui: &mut Ui, l: Lang, location: &Location) -> bool {
    if let Some(focus) = &location.experiment {
        if let Some(sample) = &focus.sample {
            ui.label(format!("{} / {} / {sample}", focus.id, focus.view));
            if focus.visible_sample().is_none() {
                ui.colored_label(
                    theme::AMBER(),
                    l.t(
                        "Return to a view containing this sample before saving.",
                        "Przed zapisem wróć do widoku z wybraną próbką.",
                    ),
                );
                return false;
            }
        }
    }
    true
}

pub(super) fn target(
    w: &SolutionView,
    location: &Location,
    l: Lang,
) -> Option<Result<FrozenSample>> {
    if let Some(e) = &location.experiment {
        let sample = e.sample.as_ref()?;
        if e.visible_sample().is_none() {
            return Some(Err(Error(format!(
                "{} · {sample}",
                l.t("Absent from this view", "Brak w tym widoku")
            ))));
        }
        Some(FrozenSample::from_experiment(w, &e.id, &e.view, sample))
    } else {
        Some(FrozenSample::from_workspace(
            w,
            location.document.as_deref()?,
            location.sample.as_deref()?,
        ))
    }
}
pub(super) fn source(target: &FrozenSample) -> Navigate {
    match target.experiment() {
        Some(exp) => navigate(&exp.selection),
        None => Navigate::DocumentSample {
            document: target.document().to_owned(),
            sample: target.sample().to_owned(),
        },
    }
}
pub(super) fn summary(ui: &mut Ui, l: Lang, target: &FrozenSample) {
    if let Some(exp) = target.experiment() {
        let pin = &exp.selection;
        ui.strong(&pin.identity);
        ui.label(format!(
            "{} · {}@{} · {} · {}",
            pin.view,
            pin.claim.alias,
            pin.claim.revision,
            pin.method.id(),
            pin.method.comparison()
        ));
        ui.collapsing(
            l.t("Frozen rule and inputs", "Przypięta reguła i wejścia"),
            |ui| {
                ui.label(&exp.claim_text);
                ui.monospace(pin.method.formula());
                ui.monospace(match exp.input() {
                    pulse::rules::SampleInput::Exponential { s, observed } => {
                        format!("s = {s} · observed = {observed}")
                    }
                    pulse::rules::SampleInput::Budget {
                        latency_ms,
                        limit_ms,
                    } => format!("latency = {latency_ms} ms · limit = {limit_ms} ms"),
                });
                ui.label(format!(
                    "{} · {}",
                    l.t("Observed", "Obserwacje"),
                    exp.coverage.samples
                ));
                widgets::identifier(
                    ui,
                    l.t("Source revision", "Wersja źródła"),
                    &pin.source_revision,
                );
                widgets::identifier(ui, &exp.manifest_input.path, &pin.manifest_hash);
                widgets::identifier(ui, "CSV SHA-256", &pin.dataset_sha256);
            },
        );
    } else {
        ui.label(format!("{} / {}", target.document(), target.sample()));
    }
    let value = target
        .value()
        .map(|x| x.to_string())
        .unwrap_or_else(|| l.t("missing", "brak").into());
    let unit = target.unit();
    ui.label(format!(
        "{value} {unit} · {} {} {unit}",
        l.t("threshold", "próg"),
        target.threshold()
    ));
    widgets::identifier(ui, l.t("Inputs", "Wejścia"), target.hash());
}
