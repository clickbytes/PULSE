//! Signed observations. The rule supplies classification independently of the drawing scale.
use super::*;

pub(in crate::solution) struct Point<'a> {
    pub id: &'a str,
    pub value: f64,
    pub exceeds: bool,
    pub label: String,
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
    ui.weak(format!("{label} · ±{scale:.4}"));
    let (area, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(1.), 112.),
        egui::Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
    let painter = ui.painter_at(area);
    let stride = area.width() / points.len() as f32;
    let zero = area.center().y;
    let y = |v: f64| zero - (v / scale) as f32 * (area.height() / 2. - 6.);
    painter.hline(area.x_range(), zero, (1., ui.visuals().weak_text_color()));
    for &threshold in thresholds {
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
    for (i, p) in points.iter().enumerate() {
        let x = area.left() + (i as f32 + 0.5) * stride;
        let tip = egui::pos2(x, y(p.value));
        let color = if p.exceeds {
            theme::ROSE()
        } else {
            theme::ACCENT()
        };
        painter.line_segment([egui::pos2(x, zero), tip], (stride.clamp(1., 9.), color));
        if p.exceeds {
            painter.rect_filled(
                egui::Rect::from_center_size(tip, egui::vec2(8., 8.)),
                0.,
                color,
            );
        } else {
            painter.circle_filled(tip, 2.5, color);
        }
        if selected == Some(p.id) {
            painter.circle_stroke(tip, 6., (2., theme::ACCENT_TEXT()));
        }
    }
    let at = |pos: egui::Pos2| (((pos.x - area.left()) / stride) as usize).min(points.len() - 1);
    if let Some(pos) = response.hover_pos() {
        response.clone().on_hover_text(&points[at(pos)].label);
    }
    response
        .interact_pointer_pos()
        .filter(|_| response.clicked())
        .map(at)
}
