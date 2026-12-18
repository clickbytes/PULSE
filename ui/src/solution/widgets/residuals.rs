//! Signed observations. The rule supplies classification independently of the drawing scale.
use super::*;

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
    let (area, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(1.), 112.),
        egui::Sense::CLICK,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
    let painter = ui.painter_at(area);
    let stride = area.width() / points.len() as f32;
    let at = |pos: egui::Pos2| (((pos.x - area.left()) / stride) as usize).min(points.len() - 1);
    let hovered = response.hover_pos().map(at);
    let zero = area.center().y;
    let y = |v: f64| zero - (v / scale) as f32 * (area.height() / 2. - 9.);
    for (i, p) in points.iter().enumerate() {
        if selected == Some(p.id) || hovered == Some(i) {
            let left = area.left() + i as f32 * stride;
            let band = egui::Rect::from_min_max(
                egui::pos2(left, area.top()),
                egui::pos2(left + stride, area.bottom()),
            );
            let color = if selected == Some(p.id) {
                theme::ACCENT_TEXT().gamma_multiply(0.20)
            } else {
                ui.visuals().text_color().gamma_multiply(0.13)
            };
            painter.rect_filled(band, 2., color);
        }
    }
    painter.hline(area.x_range(), zero, (1., ui.visuals().weak_text_color()));
    for threshold in limits {
        let mut x = area.left();
        while x < area.right() {
            painter.hline(
                x..=(x + 5.).min(area.right()),
                y(threshold),
                (1.5, theme::AMBER()),
            );
            x += 9.;
        }
    }
    let marker = (stride * 0.28).clamp(1.0, 4.);
    for (i, p) in points.iter().enumerate() {
        let x = area.left() + (i as f32 + 0.5) * stride;
        let tip = egui::pos2(x, y(p.value));
        let color = if p.exceeds {
            theme::ROSE()
        } else {
            theme::ACCENT()
        };
        painter.line_segment(
            [egui::pos2(x, zero), tip],
            ((stride * 0.48).clamp(1., 7.), color),
        );
        if p.exceeds {
            painter.rect_filled(
                egui::Rect::from_center_size(tip, egui::Vec2::splat(marker * 2.)),
                0.,
                color,
            );
        } else {
            painter.circle_filled(tip, marker.min(2.5), color);
        }
        if selected == Some(p.id) {
            painter.circle_stroke(tip, marker + 2.5, (2., ui.visuals().text_color()));
        } else if hovered == Some(i) {
            painter.circle_stroke(tip, marker + 1.5, (1., ui.visuals().text_color()));
        }
    }
    if let Some(i) = hovered {
        let p = &points[i];
        response.clone().on_hover_ui(|ui| {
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
    response
        .interact_pointer_pos()
        .filter(|_| response.clicked())
        .map(at)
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
