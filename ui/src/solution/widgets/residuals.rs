//! Signed observations. The rule supplies classification independently of the drawing scale.
use super::*;
use crate::solution::look;

#[cfg(test)]
mod tests;

pub(in crate::solution) struct Point<'a> {
    pub id: &'a str,
    pub value: f64,
    pub exceeds: bool,
    pub signed_value: String,
}

impl Point<'_> {
    pub(in crate::solution) fn label(&self) -> String {
        let marker = if self.exceeds { "■ " } else { "" };
        format!("{marker}{} · {}", self.id, self.signed_value)
    }
}

pub(in crate::solution) fn residuals(
    ui: &mut Ui,
    l: Lang,
    points: &[Point<'_>],
    selected: Option<&str>,
    thresholds: &[f64],
    maximum: f64,
    unit: &str,
) -> Option<usize> {
    if points.is_empty() {
        return None;
    }
    let scale = thresholds.iter().map(|t| t.abs()).fold(maximum, f64::max);
    let scale = if scale == 0. { 1. } else { scale };
    let label = format!("{} ({unit})", l.t("Signed values", "Wartości ze znakiem"));
    ui.weak(format!(
        "{label} · {} {} … {}",
        l.t("Scale", "Skala"),
        signed(-scale, unit),
        signed(scale, unit),
    ));
    let mut limits = thresholds.to_vec();
    limits.dedup();
    ui.weak(format!(
        "{} · {}     {}",
        l.t("Dashed limit", "Linia przerywana progu"),
        limits
            .iter()
            .map(|&v| signed(v, unit))
            .collect::<Vec<_>>()
            .join(" / "),
        l.t("■ Over limit", "■ Przekroczenie"),
    ));
    let xs: Vec<f64> = (0..points.len()).map(|i| i as f64).collect();
    let values: Vec<f64> = points.iter().map(|p| p.value).collect();
    let over: Vec<bool> = points.iter().map(|p| p.exceeds).collect();
    let lines: Vec<(f64, String)> = limits.iter().map(|&v| (v, signed(v, unit))).collect();
    let last = points.len() - 1;
    let mut ticks: Vec<usize> = (0..5).map(|k| k * last / 4).collect();
    ticks.dedup();
    let ticks: Vec<(f64, String)> = ticks
        .into_iter()
        .map(|i| (i as f64, points[i].id.to_owned()))
        .collect();
    let drawn = look::plot(
        ui,
        &look::Plot {
            name: &label,
            xs: &xs,
            ticks: &ticks,
            bounds: Some((-scale, scale)),
            series: &[look::Series {
                name: &label,
                values: &values,
            }],
            limits: &lines,
            over: &over,
            chosen: points.iter().position(|p| selected == Some(p.id)),
        },
    );
    if let Some(i) = drawn.hovered {
        let p = &points[i];
        drawn.response.on_hover_ui(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(p.id).font(crate::widgets::id_font()));
                ui.label(&p.signed_value);
            });
            ui.weak(if p.exceeds {
                l.t("Over limit", "Przekroczenie")
            } else {
                l.t("Within limit", "W granicach progu")
            });
        });
    }
    drawn.picked
}

pub(in crate::solution) fn signed(value: f64, unit: &str) -> String {
    let short = if value == 0. {
        "0".to_owned()
    } else if value.abs() < 0.00005 || value.abs() >= 1e6 {
        format!("{value:+.3e}")
    } else {
        format!("{value:+.4}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    };
    format!("{short} {unit}")
}
