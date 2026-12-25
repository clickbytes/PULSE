use super::{Original, PointRow};
use crate::solution::board::{claim_compare as versions, *};
use pulse::{
    command::{ExperimentFocus, Location},
    rules::SampleInput,
    solution::experiment::Experiment,
    verification::FrozenSample,
};

fn signed(value: f64) -> String {
    let text = versions::number(value);
    match value > 0. && !text.starts_with('-') {
        true => format!("+{text}"),
        false => text,
    }
}

/// The exact measured cells and the difference PULSE calculates from them.
pub(super) fn cells(l: Lang, input: SampleInput) -> String {
    match input {
        SampleInput::Exponential { s, observed } => format!(
            "s = {s} · {} {observed} · exp(s) = {} · {} {}%",
            l.t("measured", "zmierzono"),
            s.exp(),
            l.t("difference", "różnica"),
            signed(100. * (observed / s.exp() - 1.))
        ),
        SampleInput::Budget {
            latency_ms,
            limit_ms,
        } => format!(
            "{} {latency_ms} ms · {} {limit_ms} ms · {} {} ms",
            l.t("measured", "zmierzono"),
            l.t("budget", "budżet"),
            l.t("difference", "różnica"),
            signed(latency_ms - limit_ms)
        ),
    }
}

/// The inputs saved with the check. `None` when it holds no value for the point.
pub(super) fn saved(l: Lang, target: &FrozenSample) -> Option<String> {
    let values = match target.experiment() {
        Some(frozen) => cells(l, frozen.input()),
        None => format!("{} {}", target.value()?, target.unit()),
    };
    Some(format!(
        "{} {}: {values}",
        l.t("The check read point", "Sprawdzenie odczytało punkt"),
        target.sample()
    ))
}

pub(super) fn short(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn point_page(experiment: &Experiment, view: &str, sample: &str) -> Option<Page> {
    let rank = experiment
        .evaluation
        .views
        .get(view)?
        .ids
        .iter()
        .position(|id| id == sample)?;
    Some(Page::Workspace(
        PageKind::Data,
        Location {
            node: experiment.node.clone(),
            experiment: Some(ExperimentFocus {
                id: experiment.id.clone(),
                view: view.into(),
                sample: Some(sample.into()),
                rank: Some(rank),
            }),
            ..Default::default()
        },
    ))
}

/// Two rows on each side of the judged one.
fn around<'a>(ids: &[&'a str], sample: &str) -> Vec<&'a str> {
    let at = ids.iter().position(|id| *id == sample).unwrap_or(0);
    let start = at.saturating_sub(2);
    ids[start..ids.len().min(at + 3)].to_vec()
}

pub(super) fn experiment_rows(w: &SolutionView, target: &FrozenSample, l: Lang) -> Original {
    let Some(frozen) = target.experiment() else {
        return Original::default();
    };
    let pin = &frozen.selection;
    let Some(experiment) = w.view.experiments.get(&pin.experiment) else {
        return Original {
            problem: Some(format!(
                "{} {} {}: {}",
                l.t(
                    "The current files hold no such study, so rows cannot be shown.",
                    "W bieżących plikach nie ma tego badania, więc nie można pokazać wierszy."
                ),
                l.t("The check recorded point", "Sprawdzenie zapisało punkt"),
                pin.sample,
                cells(l, frozen.input())
            )),
            ..Default::default()
        };
    };
    let evaluation = &experiment.evaluation;
    let made_up = versions::declared(experiment).is_some_and(|record| record.synthetic);
    let mut header = format!(
        "{} · {} {} · {} {}",
        short(&experiment.dataset.path),
        l.t("data set", "zbiór danych"),
        evaluation.dataset.alias,
        evaluation.samples.len(),
        l.t("rows", "wierszy")
    );
    if made_up {
        header.push_str(" · ");
        header.push_str(l.t("made-up test data", "zmyślone dane testowe"));
    }
    let widest = evaluation
        .views
        .values()
        .filter(|view| view.ids.contains(&pin.sample))
        .max_by_key(|view| view.ids.len());
    let Some(widest) = widest else {
        return Original {
            header,
            fingerprint: Some(experiment.dataset.hash.clone()),
            matches: Some(experiment.dataset.hash == pin.dataset_hash),
            problem: Some(
                l.t(
                    "The point is not in the current data.",
                    "Tego punktu nie ma w bieżących danych.",
                )
                .into(),
            ),
            ..Default::default()
        };
    };
    let ids: Vec<&str> = widest.ids.iter().map(String::as_str).collect();
    let rows = around(&ids, &pin.sample)
        .into_iter()
        .filter_map(|id| {
            let sample = evaluation.samples.get(id)?;
            let views: Vec<_> = evaluation
                .views
                .iter()
                .filter(|(_, view)| view.ids.iter().any(|other| other == id))
                .map(|(name, _)| name.as_str())
                .collect();
            let mut text = format!(
                "{id} · {} · {} {}",
                cells(l, sample.input),
                l.t("in views:", "w widokach:"),
                views.join(", ")
            );
            if sample.exceeds {
                text.push_str(&format!(
                    " · {} {}",
                    l.t("over the limit", "ponad granicą"),
                    versions::amount(evaluation.method, evaluation.threshold)
                ));
            }
            // The view the check used when it still holds the row.
            let view = match views.contains(&pin.view.as_str()) {
                true => pin.view.as_str(),
                false => views.first()?,
            };
            Some(PointRow {
                sample: id.into(),
                text,
                here: id == pin.sample,
                page: point_page(experiment, view, id),
            })
        })
        .collect();
    Original {
        header,
        fingerprint: Some(experiment.dataset.hash.clone()),
        matches: Some(experiment.dataset.hash == pin.dataset_hash),
        rows,
        problem: None,
    }
}

pub(super) fn document_rows(
    w: &SolutionView,
    target: &FrozenSample,
    same_file: Option<bool>,
    l: Lang,
) -> Original {
    let key = target.document();
    let found = w.view.documents.get(key).and_then(|doc| {
        let measurement = doc.measurement.as_deref()?;
        Some((doc, measurement, w.view.series.get(measurement)?))
    });
    let Some((doc, measurement, series)) = found else {
        return Original {
            problem: Some(
                l.t(
                    "The current files hold no such measurements, so rows cannot be shown.",
                    "W bieżących plikach nie ma tych pomiarów, więc nie można pokazać wierszy.",
                )
                .into(),
            ),
            ..Default::default()
        };
    };
    let ids: Vec<&str> = series.samples.keys().map(String::as_str).collect();
    let present = ids.contains(&target.sample());
    let rows = around(&ids, target.sample())
        .into_iter()
        .filter(|_| present)
        .filter_map(|id| {
            let value = series.samples.get(id)?;
            let value = value.map_or_else(
                || l.t("no value", "brak wartości").into(),
                |value| format!("{value} {}", series.unit),
            );
            Some(PointRow {
                sample: id.into(),
                text: format!("{id} · {value}"),
                here: id == target.sample(),
                page: Some(Page::Workspace(
                    PageKind::Data,
                    Location {
                        node: doc.node.clone(),
                        document: Some(key.into()),
                        sample: Some(id.into()),
                        ..Default::default()
                    },
                )),
            })
        })
        .collect();
    Original {
        header: format!(
            "{} · {} {}",
            short(measurement),
            series.samples.len(),
            l.t("rows", "wierszy")
        ),
        fingerprint: None,
        matches: same_file,
        rows,
        problem: (!present).then(|| {
            format!(
                "{} {} {}",
                l.t("Point", "Punkt"),
                target.sample(),
                l.t(
                    "is not in the current data.",
                    "nie występuje w bieżących danych."
                )
            )
        }),
    }
}
