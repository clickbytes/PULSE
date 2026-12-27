//! Every point of the data set on one chart, one line for each view of the experiment.
use super::*;
use pulse::solution::data_schema::DeclaredData;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

/// What the description of the data says about the horizontal axis. It only labels the chart:
/// the places stay those of `s`, and no verdict reads it.
struct Axis<'a> {
    title: &'a str,
    unit: &'a str,
    /// The declared value of each point, in the order of the places.
    values: Vec<f64>,
}

/// `None` unless the description is usable, its shape names a numeric column with a unit as `x`,
/// and the key column finds a value for every point.
fn axis<'a>(declared: &'a DeclaredData, key: &str, places: &[(&str, f64)]) -> Option<Axis<'a>> {
    if !declared.usable {
        return None;
    }
    let name = declared.shape.x.as_deref()?;
    let column = |name: &str| declared.fields.iter().position(|field| field.name == name);
    let (key, x) = (column(key)?, column(name)?);
    let field = &declared.fields[x];
    if !matches!(field.kind.as_str(), "number" | "integer") {
        return None;
    }
    let unit = field.unit.as_deref()?;
    let rows: BTreeMap<&str, &str> = declared
        .rows
        .iter()
        .filter_map(|row| Some((row.get(key)?.as_str(), row.get(x)?.as_str())))
        .collect();
    let values = places
        .iter()
        .map(|(id, _)| declared.number(rows.get(id)?))
        .collect::<Option<_>>()?;
    Some(Axis {
        title: field.title.as_deref().unwrap_or(name),
        unit,
        values,
    })
}

/// The declared name, value and unit of one point along the horizontal axis.
pub(in crate::solution::board) fn across_at(
    declared: &DeclaredData,
    key: &str,
    id: &str,
) -> Option<String> {
    let axis = axis(declared, key, &[(id, 0.0)])?;
    let value = axis.values.first()?;
    Some(format!("{} = {value} {}", axis.title, axis.unit))
}

/// Up to five points spread over the axis, each at its place with its declared value.
fn ticks(axis: &Axis<'_>, places: &[(&str, f64)]) -> Vec<(f64, String)> {
    let (Some(&(_, first)), Some(&(_, last))) = (places.first(), places.last()) else {
        return Vec::new();
    };
    let span = last - first;
    let mut ticks: Vec<(f64, String)> = Vec::new();
    for step in 0..5 {
        let wanted = first + span * f64::from(step) / 4.0;
        let nearest = (0..places.len()).min_by(|&a, &b| {
            (places[a].1 - wanted)
                .abs()
                .total_cmp(&(places[b].1 - wanted).abs())
        });
        let Some(i) = nearest else { continue };
        let at = places[i].1;
        // Words closer than this would run into each other.
        if ticks
            .last()
            .is_none_or(|(before, _)| at - before > span / 10.0)
        {
            ticks.push((at, axis.values[i].to_string()));
        }
    }
    ticks
}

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
/// With `values` each line holds what was measured, and a first line holds `exp(s)`, so that the
/// chart draws the measured points over it; without, each holds the differences.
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
        let expected = Line {
            name: l.t("exp(s), expected", "exp(s), oczekiwane").to_owned(),
            values: places.iter().map(|(_, s)| s.exp()).collect(),
        };
        lines.insert(0, expected);
    }
    lines
}

/// The words under the chart: what runs across and what runs up.
fn caption(l: Lang, axis: Option<&Axis<'_>>, threshold: f64, values: bool) -> String {
    let across = match axis {
        Some(axis) => format!("{} ({})", axis.title, axis.unit),
        None => l
            .t("s (the scan parameter)", "s (parametr skanu)")
            .to_owned(),
    };
    let across = format!("{}: {across}", l.t("Across", "W poziomie"));
    if values {
        let up = l.t(
            "up: the measured values and exp(s)",
            "w pionie: zmierzone wartości i exp(s)",
        );
        return format!("{across} · {up}");
    }
    let up = l.t(
        "up: difference from exp(s), in %; dashed lines: the limit",
        "w pionie: różnica od exp(s), w %; linie przerywane: próg",
    );
    format!("{across} · {up} ±{threshold}%")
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
    declared: Option<&DeclaredData>,
) -> (bool, Option<String>) {
    let e = &exp.evaluation;
    let Some(places) = places(e).filter(|_| e.method == Method::ExpV1) else {
        return (false, None);
    };
    let axis = declared.and_then(|declared| axis(declared, &e.dataset.key, &places));
    let ticks = axis
        .as_ref()
        .map_or_else(Vec::new, |axis| ticks(axis, &places));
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
            ticks: &ticks,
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
            ui.weak(match &axis {
                Some(axis) => format!("{} = {} {}", axis.title, axis.values[i], axis.unit),
                None => format!("s = {s}"),
            });
            ui.weak(if sample.exceeds {
                l.t("Over limit", "Przekroczenie")
            } else {
                l.t("Within limit", "W granicach progu")
            });
        });
    }
    ui.weak(caption(l, axis.as_ref(), e.threshold, values));
    (true, drawn.picked.map(|i| places[i].0.to_owned()))
}
