//! Every point of the data set on one chart, one line for each view of the experiment.
use super::*;

/// The values of one view over all points, `NaN` where the view does not hold the point.
struct Line {
    name: String,
    values: Vec<f64>,
}

/// `None` when the points have no place along one axis; the caller draws them in order instead.
fn places(e: &Evaluation) -> Option<Vec<(&str, f64)>> {
    let mut places: Vec<_> = e
        .samples
        .iter()
        .map(|(id, sample)| match sample.input {
            SampleInput::Exponential { s, .. } => Some((id.as_str(), s)),
            SampleInput::Budget { .. } => None,
        })
        .collect::<Option<_>>()?;
    places.sort_by(|a, b| a.1.total_cmp(&b.1));
    (!places.is_empty()).then_some(places)
}

/// The views from the one with most points, each named after its declared run if it has one.
/// With `values` each line holds what was measured, and a last line holds `exp(s)`; without, each
/// holds the differences.
fn lines(l: Lang, exp: &Experiment, places: &[(&str, f64)], values: bool) -> Vec<Line> {
    let e = &exp.evaluation;
    let mut views: Vec<_> = e.views.iter().collect();
    views.sort_by_key(|(_, view)| std::cmp::Reverse(view.ids.len()));
    let mut lines: Vec<_> = views
        .into_iter()
        .map(|(name, view)| {
            let run = claim_compare::declared(exp)
                .and_then(|record| record.runs.iter().find(|run| &run.view == name));
            Line {
                name: match run {
                    Some(run) => format!("{} {} · {name}", l.t("Run", "Przebieg"), run.id),
                    None => format!("{} {name}", l.t("View", "Widok")),
                },
                values: places
                    .iter()
                    .map(|(id, _)| {
                        let held = view.ids.iter().any(|held| held == id);
                        let sample = &e.samples[*id];
                        match sample.input {
                            _ if !held => f64::NAN,
                            SampleInput::Exponential { observed, .. } if values => observed,
                            _ => sample.value,
                        }
                    })
                    .collect(),
            }
        })
        .collect();
    if values {
        lines.push(Line {
            name: l.t("exp(s), expected", "exp(s), oczekiwane").to_owned(),
            values: places.iter().map(|(_, s)| s.exp()).collect(),
        });
    }
    lines
}

/// The words under the chart: what runs across and what runs up.
fn caption(l: Lang, threshold: f64, values: bool) -> String {
    if values {
        return l
            .t(
                "Across: s (the scan parameter) · up: the measured values and exp(s)",
                "W poziomie: s (parametr skanu) · w pionie: zmierzone wartości i exp(s)",
            )
            .to_owned();
    }
    format!(
        "{} ±{threshold}%",
        l.t(
            "Across: s (the scan parameter) · up: difference from exp(s), in %; dashed lines: the limit",
            "W poziomie: s (parametr skanu) · w pionie: różnica od exp(s), w %; linie przerywane: próg"
        )
    )
}

/// Draws the chart and returns the point picked on it. `false` in the first place when the
/// experiment cannot be drawn this way.
pub(super) fn both_grids(
    ui: &mut Ui,
    l: Lang,
    exp: &Experiment,
    selected: Option<&str>,
    unit: &str,
    values: bool,
) -> (bool, Option<String>) {
    let e = &exp.evaluation;
    let Some(places) = places(e).filter(|_| e.method == Method::ExpV1) else {
        return (false, None);
    };
    let lines = lines(l, exp, &places, values);
    let series: Vec<_> = lines
        .iter()
        .map(|line| look::Series {
            name: &line.name,
            values: &line.values,
        })
        .collect();
    let xs: Vec<f64> = places.iter().map(|(_, s)| *s).collect();
    // The marks of the limit belong to the differences: on the values they would colour exp(s) too.
    let over: Vec<bool> = places
        .iter()
        .map(|(id, _)| !values && e.samples[*id].exceeds)
        .collect();
    let limits = [
        (e.threshold, format!("{}%", e.threshold)),
        (-e.threshold, format!("-{}%", e.threshold)),
    ];
    let name = if values {
        l.t("Values and exp(s)", "Wartości i exp(s)").to_owned()
    } else {
        format!("{} ({unit})", l.t("Signed values", "Wartości ze znakiem"))
    };
    let drawn = look::plot(
        ui,
        &look::Plot {
            name: &name,
            xs: &xs,
            ticks: &[],
            bounds: None,
            series: &series,
            limits: if values { &[] } else { &limits },
            over: &over,
            chosen: places.iter().position(|(id, _)| selected == Some(id)),
        },
    );
    if let Some(i) = drawn.hovered {
        let (id, s) = places[i];
        let sample = &e.samples[id];
        drawn.response.on_hover_ui(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(id).font(crate::widgets::id_font()));
                ui.label(signed(sample.value, unit));
            });
            ui.weak(format!("s = {s}"));
            ui.weak(if sample.exceeds {
                l.t("Over limit", "Przekroczenie")
            } else {
                l.t("Within limit", "W granicach progu")
            });
        });
    }
    ui.weak(caption(l, e.threshold, values));
    (true, drawn.picked.map(|i| places[i].0.to_owned()))
}
