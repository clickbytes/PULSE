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
fn lines(l: Lang, exp: &Experiment, places: &[(&str, f64)]) -> Vec<Line> {
    let e = &exp.evaluation;
    let mut views: Vec<_> = e.views.iter().collect();
    views.sort_by_key(|(_, view)| std::cmp::Reverse(view.ids.len()));
    views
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
                        if held {
                            e.samples[*id].value
                        } else {
                            f64::NAN
                        }
                    })
                    .collect(),
            }
        })
        .collect()
}

/// Draws the chart and returns the point picked on it. `false` in the first place when the
/// experiment cannot be drawn this way.
pub(super) fn both_grids(
    ui: &mut Ui,
    l: Lang,
    exp: &Experiment,
    selected: Option<&str>,
    unit: &str,
) -> (bool, Option<String>) {
    let e = &exp.evaluation;
    let Some(places) = places(e).filter(|_| e.method == Method::ExpV1) else {
        return (false, None);
    };
    let lines = lines(l, exp, &places);
    let series: Vec<_> = lines
        .iter()
        .map(|line| look::Series {
            name: &line.name,
            values: &line.values,
        })
        .collect();
    let xs: Vec<f64> = places.iter().map(|(_, s)| *s).collect();
    let over: Vec<bool> = places
        .iter()
        .map(|(id, _)| e.samples[*id].exceeds)
        .collect();
    let limits = [
        (e.threshold, format!("{}%", e.threshold)),
        (-e.threshold, format!("-{}%", e.threshold)),
    ];
    let name = format!("{} ({unit})", l.t("Signed values", "Wartości ze znakiem"));
    let drawn = look::plot(
        ui,
        &look::Plot {
            name: &name,
            xs: &xs,
            ticks: &[],
            bounds: None,
            series: &series,
            limits: &limits,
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
    ui.weak(format!(
        "{} ±{}%",
        l.t(
            "Across: s (the scan parameter) · up: difference from exp(s), in %; dashed lines: the limit",
            "W poziomie: s (parametr skanu) · w pionie: różnica od exp(s), w %; linie przerywane: próg"
        ),
        e.threshold
    ));
    (true, drawn.picked.map(|i| places[i].0.to_owned()))
}
