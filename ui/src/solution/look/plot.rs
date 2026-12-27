//! Points and lines over one axis, with the limit and the chosen point (`Plot.css`, `Plot.js`).
use super::*;
use eframe::egui::{Align2, Pos2, Rect, Shape};

mod figure;
#[cfg(test)]
mod tests;

// The inside of the drawing, in its own units; it is scaled to the width.
const VIEW: egui::Vec2 = egui::vec2(740.0, 320.0);
const LEFT: f32 = 78.0;
const RIGHT: f32 = 703.0;
const TOP: f32 = 40.0;
const BOTTOM: f32 = 277.0;
const STEPS: usize = 5;
const WORDS_APART: f32 = 212.0;
const LABEL_X: f32 = 66.0;
const AXIS_Y: f32 = 296.0;
const LIMIT_X: f32 = 655.0;
const LEGEND_Y: f32 = 14.0;
const MAX_HEIGHT: f32 = 430.0;
const MARGIN: f32 = 15.0;
const RADIUS: u8 = 5;

pub(in crate::solution) struct Series<'a> {
    pub name: &'a str,
    /// One value for each x; `NaN` where the series has none.
    pub values: &'a [f64],
}

pub(in crate::solution) struct Plot<'a> {
    /// The accessible name of the drawing.
    pub name: &'a str,
    pub xs: &'a [f64],
    /// Words under the axis; numbers are written from the range when there are none.
    pub ticks: &'a [(f64, String)],
    /// The lowest and highest value shown; taken from the data and limits when there is none.
    pub bounds: Option<(f64, f64)>,
    pub series: &'a [Series<'a>],
    /// Where a dashed line stands, with its words.
    pub limits: &'a [(f64, String)],
    /// Whether the rule counts the point at each x as over the limit.
    pub over: &'a [bool],
    pub chosen: Option<usize>,
}

fn inks() -> [Color32; 3] {
    [theme::GREEN(), theme::ACCENT_TEXT(), theme::AMBER()]
}

fn short(value: f64) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    match text {
        "-0" | "" => "0".into(),
        other => other.into(),
    }
}

struct Scale {
    left: f64,
    right: f64,
    low: f64,
    high: f64,
    origin: Pos2,
    unit: f32,
}

impl Scale {
    fn new(plot: &Plot<'_>, drawing: Rect) -> Self {
        let finite = |v: &f64| v.is_finite();
        let xs = plot.xs.iter().copied().filter(finite);
        let left = xs.clone().fold(f64::INFINITY, f64::min);
        let right = xs.fold(f64::NEG_INFINITY, f64::max);
        let values = plot
            .series
            .iter()
            .flat_map(|series| series.values.iter().copied())
            .chain(plot.limits.iter().map(|(limit, _)| limit * 1.2))
            .filter(finite);
        let low = values.clone().fold(f64::INFINITY, f64::min);
        let high = values.fold(f64::NEG_INFINITY, f64::max);
        let (low, high) = plot.bounds.unwrap_or((low, high));
        let (low, high) = match low.is_finite() {
            true => (low, high),
            false => (0.0, 1.0),
        };
        let spread = high - low;
        let room = if spread == 0.0 { 1.0 } else { spread } * 0.12;
        Self {
            left,
            right,
            low: low - room,
            high: high + room,
            origin: drawing.min,
            unit: drawing.width() / VIEW.x,
        }
    }

    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + egui::vec2(x, y) * self.unit
    }

    fn x(&self, value: f64) -> f32 {
        let span = self.right - self.left;
        let share = match span > 0.0 {
            true => (value - self.left) / span,
            false => 0.5,
        };
        LEFT + (RIGHT - LEFT) * share as f32
    }

    fn y(&self, value: f64) -> f32 {
        TOP + (BOTTOM - TOP) * ((self.high - value) / (self.high - self.low)) as f32
    }

    /// The x nearest to a place on the screen.
    fn nearest(&self, xs: &[f64], place: Pos2) -> Option<usize> {
        let distance = |i: usize| (self.at(self.x(xs[i]), 0.0).x - place.x).abs();
        (0..xs.len())
            .filter(|i| xs[*i].is_finite())
            .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
    }
}

fn grid(ui: &Ui, scale: &Scale, ticks: &[(f64, String)]) {
    let painter = ui.painter();
    let size = (12.0 * scale.unit).clamp(9.0, 14.0);
    for step in 0..STEPS {
        let share = step as f64 / (STEPS - 1) as f64;
        let value = scale.low + (scale.high - scale.low) * share;
        let across = scale.left + (scale.right - scale.left) * share;
        let y = scale.y(value);
        painter.line_segment(
            [scale.at(LEFT, y), scale.at(RIGHT, y)],
            Stroke::new(1.0, theme::LINE()),
        );
        painter.text(
            scale.at(LABEL_X, y),
            Align2::RIGHT_CENTER,
            short(value),
            font(size, false),
            theme::TEXT_3(),
        );
        if ticks.is_empty() && across.is_finite() {
            painter.text(
                scale.at(scale.x(across), AXIS_Y),
                Align2::CENTER_CENTER,
                short(across),
                font(size, false),
                theme::TEXT_3(),
            );
        }
    }
    for (x, words) in ticks {
        painter.text(
            scale.at(scale.x(*x), AXIS_Y),
            Align2::CENTER_CENTER,
            words,
            font(size, false),
            theme::TEXT_3(),
        );
    }
}

fn dashed(ui: &Ui, ends: [Pos2; 2], color: Color32, dash: f32, gap: f32) {
    ui.painter().extend(Shape::dashed_line(
        &ends,
        Stroke::new(1.0, color),
        dash,
        gap,
    ));
}

fn lines(ui: &Ui, scale: &Scale, plot: &Plot<'_>) {
    let painter = ui.painter();
    let unit = scale.unit;
    let size = (12.0 * unit).clamp(9.0, 14.0);
    for (limit, words) in plot.limits {
        let y = scale.y(*limit);
        dashed(
            ui,
            [scale.at(LEFT, y), scale.at(RIGHT, y)],
            theme::AMBER(),
            5.0 * unit,
            4.0 * unit,
        );
        painter.text(
            scale.at(LIMIT_X, y - 4.0),
            Align2::LEFT_BOTTOM,
            words,
            font(size, false),
            theme::AMBER(),
        );
    }
    if let Some(x) = plot.chosen.and_then(|i| plot.xs.get(i)) {
        let x = scale.x(*x);
        dashed(
            ui,
            [scale.at(x, TOP - 8.0), scale.at(x, 278.0)],
            theme::ACCENT_TEXT(),
            4.0 * unit,
            4.0 * unit,
        );
    }
    for (k, series) in plot.series.iter().enumerate() {
        let ink = inks()[k % 3];
        let points: Vec<_> = plot
            .xs
            .iter()
            .zip(series.values)
            .enumerate()
            .filter(|(_, (x, v))| x.is_finite() && v.is_finite())
            .map(|(i, (x, v))| (i, scale.at(scale.x(*x), scale.y(*v))))
            .collect();
        painter.add(Shape::line(
            points.iter().map(|(_, at)| *at).collect(),
            Stroke::new(2.3 * unit, ink.gamma_multiply(0.92)),
        ));
        for (i, at) in points {
            let chosen = plot.chosen == Some(i);
            let radius = match (chosen, plot.xs.len() > 80) {
                (true, _) => 7.0,
                (false, true) => 2.5,
                (false, false) => 4.7,
            };
            let over = plot.over.get(i).copied().unwrap_or(false);
            let edge = if chosen {
                theme::TEXT()
            } else {
                theme::CHROME()
            };
            painter.circle(
                at,
                radius * unit,
                if over { theme::ROSE() } else { ink },
                Stroke::new(1.5 * unit, edge),
            );
        }
        let name: String = series.name.chars().take(24).collect();
        painter.text(
            scale.at(80.0 + k as f32 * WORDS_APART, LEGEND_Y),
            Align2::LEFT_CENTER,
            format!("● {name}"),
            font(size, false),
            ink,
        );
    }
}

pub(in crate::solution) struct Plotted {
    pub response: Response,
    /// The x under the pointer.
    pub hovered: Option<usize>,
    /// The x that was picked, by a click anywhere above or below it.
    pub picked: Option<usize>,
}

pub(in crate::solution) fn plot(ui: &mut Ui, plot: &Plot<'_>) -> Plotted {
    draw(ui, plot)
}

/// The drawing alone, for a figure of a document: no frame, no ground and no room around it
/// (`.figure .plot`), in points of the screen with letters of one size at any width (`figure`).
/// The framed drawing of the pages is as it was: they are not documents yet.
#[allow(dead_code)] // Only the trial page of a document draws it yet.
pub(in crate::solution) fn bare(ui: &mut Ui, plot: &Plot<'_>) -> Plotted {
    figure::draw(ui, plot)
}

fn draw(ui: &mut Ui, plot: &Plot<'_>) -> Plotted {
    ui.add_space(MARGIN);
    let width = ui.available_width().max(1.0);
    let unit = (width / VIEW.x).min(MAX_HEIGHT / VIEW.y);
    let size = egui::vec2(width, VIEW.y * unit);
    let (frame, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect(
        frame,
        CornerRadius::same(RADIUS),
        theme::CHROME(),
        Stroke::new(1.0, theme::LINE()),
        egui::StrokeKind::Inside,
    );
    let drawing = Rect::from_center_size(frame.center(), VIEW * unit);
    let id = ui.make_persistent_id(("plot", plot.name));
    let response = ui.interact(drawing, id, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, plot.name));
    let response = crate::widgets::reveal_focus(response);
    let scale = Scale::new(plot, drawing);
    grid(ui, &scale, plot.ticks);
    lines(ui, &scale, plot);
    ring(ui, &response, RADIUS);
    ui.add_space(MARGIN);
    let hovered = response
        .hover_pos()
        .and_then(|place| scale.nearest(plot.xs, place));
    let picked = response
        .interact_pointer_pos()
        .filter(|_| response.clicked())
        .and_then(|place| scale.nearest(plot.xs, place));
    Plotted {
        response,
        hovered,
        picked,
    }
}
