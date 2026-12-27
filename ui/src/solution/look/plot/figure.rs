//! The plot of a document (`Plot.js`, `Plot.css`): drawn in points of the screen for the width it
//! gets, so it grows and its letters do not. The numbers of the axis start at the left edge of the
//! text and the legend stands below. The first series is a full line with full dots; the others
//! are dashed lines with rings, so colour is not the only difference.
use super::super::common::one_line;
use super::*;
use eframe::egui::{pos2, vec2, Galley};
use std::sync::Arc;

// The heights of the drawing itself, from its top.
pub(super) const HEIGHT: f32 = 336.0;
const TOP: f32 = 16.0;
const BOTTOM: f32 = 266.0;
const TICK_Y: f32 = BOTTOM + 18.0;
pub(super) const LEGEND_Y: f32 = BOTTOM + 48.0;
const LEGEND_ROW: f32 = 18.0;
const WORDS_APART: f32 = 212.0;
const AFTER: f32 = 8.0;
pub(super) const TEXT: f32 = 12.0;
const STEPS: f64 = 5.0;
const DENSE_POINTS: usize = 80;
/// In a dense plot a marker nearer than this to the one before it of its kind is not painted: it
/// would cover it, and every marker costs time in every frame.
const APART: f32 = 1.0;

fn inks() -> [Color32; 3] {
    [theme::BLUE(), theme::TEXT_2(), theme::TEXT_3()]
}

/// About five round values from `low` to `high`: steps of 1, 2 or 5 and tens of them.
pub(super) fn round_ticks(low: f64, high: f64) -> Vec<f64> {
    let span = high - low;
    if !(span.is_finite() && span > 0.0) {
        return Vec::new();
    }
    let rough = span / STEPS;
    let ten = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|round| round * ten)
        .find(|step| *step >= rough * 0.999)
        .unwrap_or(10.0 * ten);
    let first = (low / step - 1e-9).ceil() as i64;
    let last = (high / step + 1e-9).floor() as i64;
    (first..=last).map(|i| i as f64 * step).collect()
}

/// Where the values stand on the screen.
pub(super) struct Axes {
    /// Where the lines of the grid start and end.
    pub left: f32,
    pub right: f32,
    top: f32,
    from: f64,
    to: f64,
    low: f64,
    high: f64,
}

impl Axes {
    pub(super) fn new(ui: &Ui, plot: &Plot<'_>, frame: Rect) -> Self {
        let range = Scale::new(plot, frame);
        let widest = round_ticks(range.low, range.high)
            .into_iter()
            .map(|value| words(ui, &short(value), theme::TEXT_3()).size().x)
            .fold(0.0, f32::max);
        Self {
            left: frame.left() + widest.ceil() + AFTER,
            right: frame.right(),
            top: frame.top(),
            from: range.left,
            to: range.right,
            low: range.low,
            high: range.high,
        }
    }

    /// The first and the last x keep half the least target from the ends.
    pub(super) fn x(&self, value: f64) -> f32 {
        let inset = theme::with(|t| t.controls.target) / 2.0;
        let span = self.to - self.from;
        let share = match span > 0.0 {
            true => (value - self.from) / span,
            false => 0.5,
        };
        let room = (self.right - self.left - 2.0 * inset).max(0.0);
        self.left + inset + room * share as f32
    }

    pub(super) fn y(&self, value: f64) -> f32 {
        let share = (self.high - value) / (self.high - self.low);
        self.top + TOP + (BOTTOM - TOP) * share as f32
    }

    /// The x nearest to a place: every x is clicked on the whole height of the drawing and as far
    /// as halfway to the next one, so no two click fields overlap.
    pub(super) fn nearest(&self, xs: &[f64], place: Pos2) -> Option<usize> {
        let distance = |i: usize| (self.x(xs[i]) - place.x).abs();
        (0..xs.len())
            .filter(|i| xs[*i].is_finite())
            .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
    }
}

fn words(ui: &Ui, text: &str, color: Color32) -> Arc<Galley> {
    one_line(ui, text, font(TEXT, false), color, 0.0, f32::INFINITY)
}

fn paint(ui: &Ui, at: Pos2, galley: Arc<Galley>) {
    ui.painter().galley(at, galley, theme::TEXT_3());
}

/// The entries of the legend, each with its place from the top left corner of the drawing, and
/// the number of rows. Entries stand side by side where all fit, else one under another.
pub(super) fn legend(
    ui: &Ui,
    series: &[Series<'_>],
    width: f32,
) -> (Vec<(Arc<Galley>, egui::Vec2)>, usize) {
    let entries: Vec<String> = series
        .iter()
        .enumerate()
        .map(|(k, series)| {
            let mark = if k == 0 { "●" } else { "○" };
            format!("{mark} {}", series.name)
        })
        .collect();
    let apart = WORDS_APART.min(width / series.len().max(1) as f32);
    let beside = entries
        .iter()
        .all(|entry| words(ui, entry, theme::TEXT_3()).size().x + AFTER <= apart);
    let placed = entries
        .iter()
        .enumerate()
        .map(|(k, entry)| {
            let (at, room) = match beside {
                true => (vec2(k as f32 * apart, 0.0), apart),
                false => (vec2(0.0, k as f32 * LEGEND_ROW), width),
            };
            let ink = inks()[k % 3];
            let galley = one_line(ui, entry, font(TEXT, false), ink, 0.0, room);
            (galley, at)
        })
        .collect();
    let rows = if beside { 1 } else { series.len().max(1) };
    (placed, rows)
}

fn grid(ui: &Ui, axes: &Axes, plot: &Plot<'_>, frame: Rect) {
    let painter = ui.painter();
    for value in round_ticks(axes.low, axes.high) {
        let y = axes.y(value);
        painter.hline(axes.left..=axes.right, y, Stroke::new(1.0, theme::LINE()));
        let galley = words(ui, &short(value), theme::TEXT_3());
        paint(ui, pos2(frame.left(), y - galley.size().y / 2.0), galley);
    }
    let own: Vec<(f64, String)> = round_ticks(axes.from, axes.to)
        .into_iter()
        .map(|x| (x, short(x)))
        .collect();
    let ticks = if plot.ticks.is_empty() {
        &own
    } else {
        plot.ticks
    };
    // A word that would touch the one before it is left out.
    let mut free = frame.left();
    for (x, label) in ticks {
        let galley = words(ui, label, theme::TEXT_3());
        let half = galley.size().x / 2.0;
        let middle = axes.x(*x).min(axes.right - half);
        if middle - half < free {
            continue;
        }
        free = middle + half + AFTER;
        let at = pos2(middle - half, frame.top() + TICK_Y - galley.size().y / 2.0);
        paint(ui, at, galley);
    }
}

fn lines(ui: &Ui, axes: &Axes, plot: &Plot<'_>, frame: Rect) {
    let painter = ui.painter();
    for (limit, label) in plot.limits {
        let y = axes.y(*limit);
        let ends = [pos2(axes.left, y), pos2(axes.right, y)];
        dashed(ui, ends, theme::AMBER(), 5.0, 4.0);
        let galley = words(ui, label, theme::AMBER());
        let at = pos2(axes.right - galley.size().x, y - galley.size().y - 2.0);
        paint(ui, at, galley);
    }
    if let Some(x) = plot.chosen.and_then(|i| plot.xs.get(i)) {
        let x = axes.x(*x);
        let ends = [
            pos2(x, frame.top() + TOP - 2.0),
            pos2(x, frame.top() + BOTTOM + 1.0),
        ];
        dashed(ui, ends, theme::BLUE(), 4.0, 4.0);
    }
    for (k, series) in plot.series.iter().enumerate() {
        let ink = inks()[k % 3];
        let ring = k > 0;
        let points: Vec<(usize, Pos2)> = plot
            .xs
            .iter()
            .zip(series.values)
            .enumerate()
            .filter(|(_, (x, v))| x.is_finite() && v.is_finite())
            .map(|(i, (x, v))| (i, pos2(axes.x(*x), axes.y(*v))))
            .collect();
        let path: Vec<Pos2> = points.iter().map(|(_, at)| *at).collect();
        let stroke = Stroke::new(2.3, ink.gamma_multiply(0.92));
        if ring {
            painter.extend(Shape::dashed_line(&path, stroke, 7.0, 5.0));
        } else {
            painter.add(Shape::line(path, stroke));
        }
        // The last marker painted within the limit and the last one over it.
        let mut last: [Option<Pos2>; 2] = [None; 2];
        for (i, at) in points {
            let chosen = plot.chosen == Some(i);
            let over = plot.over.get(i).copied().unwrap_or(false);
            let dense = plot.xs.len() > DENSE_POINTS;
            let before = &mut last[usize::from(over)];
            if dense && !chosen && before.is_some_and(|before| before.distance(at) < APART) {
                continue;
            }
            *before = Some(at);
            let radius = match (chosen, dense, ring) {
                (true, _, _) => 7.0,
                (false, true, _) => 2.5,
                (false, false, true) => 7.0,
                (false, false, false) => 4.7,
            };
            let own = if over { theme::ROSE() } else { ink };
            if ring {
                painter.circle_stroke(at, radius, Stroke::new(1.5, own));
            } else {
                let edge = if chosen {
                    theme::TEXT()
                } else {
                    theme::CHROME()
                };
                painter.circle(at, radius, own, Stroke::new(1.5, edge));
            }
        }
    }
}

/// The points that have a place, from the least x.
fn placed(xs: &[f64]) -> Vec<usize> {
    let mut at: Vec<usize> = (0..xs.len()).filter(|i| xs[*i].is_finite()).collect();
    at.sort_by(|a, b| xs[*a].total_cmp(&xs[*b]));
    at
}

/// `value`, and after it the limit it is beyond: `0.34 > 0.2%`.
fn beside_limit(plot: &Plot<'_>, value: f64) -> String {
    let above = plot.limits.iter().filter(|(limit, _)| value > *limit);
    let below = plot.limits.iter().filter(|(limit, _)| value < *limit);
    let highest = above.max_by(|a, b| a.0.total_cmp(&b.0));
    let lowest = below.min_by(|a, b| a.0.total_cmp(&b.0));
    let top = plot.limits.iter().map(|(limit, _)| *limit);
    let top = top.fold(f64::NEG_INFINITY, f64::max);
    match (highest, lowest) {
        (Some((limit, words)), _) if *limit >= top => format!("{} > {words}", short(value)),
        (_, Some((_, words))) => format!("{} < {words}", short(value)),
        _ => short(value),
    }
}

/// One point as it is read: its x and the value of every series that has one there.
fn point(plot: &Plot<'_>, i: usize) -> String {
    let over = plot.over.get(i).copied().unwrap_or(false);
    let mut said = vec![format!("x = {}", short(plot.xs[i]))];
    for series in plot.series {
        let Some(value) = series.values.get(i).filter(|v| v.is_finite()) else {
            continue;
        };
        let value = match over {
            true => beside_limit(plot, *value),
            false => short(*value),
        };
        said.push(format!("{}: {value}", series.name));
    }
    said.join(" · ")
}

/// How many points over the limit the description names.
const NAMED: usize = 10;

/// The essential values without words of a language: how many points, the range of x and of each
/// series, and which points are over the limit and by how much.
fn description(plot: &Plot<'_>) -> String {
    let range = |values: &mut dyn Iterator<Item = f64>| {
        let found = values.filter(|v| v.is_finite()).fold(None, |range, v| {
            let (low, high) = range.unwrap_or((v, v));
            Some((v.min(low), v.max(high)))
        });
        found.map(|(low, high)| format!("{} … {}", short(low), short(high)))
    };
    let at = placed(plot.xs);
    let mut said = vec![format!("n = {}", at.len())];
    if let Some(range) = range(&mut at.iter().map(|i| plot.xs[*i])) {
        said.push(format!("x: {range}"));
    }
    for series in plot.series {
        if let Some(range) = range(&mut series.values.iter().copied()) {
            said.push(format!("{}: {range}", series.name));
        }
    }
    let over: Vec<usize> = at
        .into_iter()
        .filter(|i| plot.over.get(*i).copied().unwrap_or(false))
        .collect();
    for i in over.iter().take(NAMED) {
        let value = plot
            .series
            .iter()
            .filter_map(|series| series.values.get(*i))
            .find(|v| v.is_finite());
        if let Some(value) = value {
            let value = beside_limit(plot, *value);
            said.push(format!("x = {}: {value}", short(plot.xs[*i])));
        }
    }
    if over.len() > NAMED {
        said.push(format!("+{}", over.len() - NAMED));
    }
    said.join(" · ")
}

/// The point the keyboard stands on. The arrows go through the points while the drawing has the
/// focus, Home and End to the ends; a click moves it to the point that was clicked.
fn cursor(ui: &Ui, plot: &Plot<'_>, response: &Response, clicked: Option<usize>) -> Option<usize> {
    let id = response.id.with("cursor");
    let stored = ui.data(|data| data.get_temp::<usize>(id)).or(plot.chosen);
    // Most frames have no cursor to place, and then the points are not put in order.
    if stored.is_none() && clicked.is_none() && !response.has_focus() {
        return None;
    }
    let order = placed(plot.xs);
    let mut at = stored.and_then(|i| order.iter().position(|point| *point == i));
    if response.has_focus() {
        ui.memory_mut(|memory| {
            let arrows = egui::EventFilter {
                horizontal_arrows: true,
                ..Default::default()
            };
            memory.set_focus_lock_filter(response.id, arrows);
        });
        let last = order.len().saturating_sub(1);
        ui.input_mut(|input| {
            let mut pressed = |key| input.consume_key(egui::Modifiers::NONE, key);
            if pressed(egui::Key::ArrowRight) {
                at = Some(at.map_or(0, |at| (at + 1).min(last)));
            }
            if pressed(egui::Key::ArrowLeft) {
                at = Some(at.map_or(last, |at| at.saturating_sub(1)));
            }
            if pressed(egui::Key::Home) {
                at = Some(0);
            }
            if pressed(egui::Key::End) {
                at = Some(last);
            }
        });
    }
    let found = clicked.or_else(|| at.and_then(|at| order.get(at).copied()));
    if let Some(found) = found {
        ui.data_mut(|data| data.insert_temp(id, found));
    }
    found
}

pub(super) fn draw(ui: &mut Ui, plot: &Plot<'_>) -> Plotted {
    let width = ui.available_width().max(1.0);
    let (entries, rows) = legend(ui, plot.series, width);
    let height = HEIGHT + (rows - 1) as f32 * LEGEND_ROW;
    let (frame, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let id = ui.make_persistent_id(("plot", plot.name));
    // A drawing without points has nothing to go through and takes no Tab stop.
    let sense = match plot.xs.iter().any(|x| x.is_finite()) {
        true => Sense::click(),
        false => Sense::hover(),
    };
    let response = ui.interact(frame, id, sense);
    let response = crate::widgets::reveal_focus(response);
    let axes = Axes::new(ui, plot, frame);
    let hovered = response
        .hover_pos()
        .and_then(|place| axes.nearest(plot.xs, place));
    // A click of the pointer picks the point under it, Enter or Space the point of the cursor.
    let pointed = response
        .interact_pointer_pos()
        .filter(|_| response.clicked())
        .and_then(|place| axes.nearest(plot.xs, place));
    let cursor = cursor(ui, plot, &response, pointed);
    let picked = pointed.or(cursor.filter(|_| response.clicked()));
    let read = cursor.filter(|_| response.has_focus());
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Slider, true, plot.name));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_description(description(plot));
        if let Some(i) = cursor {
            node.set_value(point(plot, i));
        }
    });
    grid(ui, &axes, plot, frame);
    lines(ui, &axes, plot, frame);
    if let Some(i) = read {
        let x = axes.x(plot.xs[i]);
        let ends = [
            pos2(x, frame.top() + TOP - 2.0),
            pos2(x, frame.top() + BOTTOM + 1.0),
        ];
        ui.painter()
            .line_segment(ends, Stroke::new(1.0, theme::TEXT()));
        // The keyboard sees what the pointer sees.
        response.show_tooltip_text(point(plot, i));
    }
    for (k, (galley, at)) in entries.into_iter().enumerate() {
        let middle = frame.top() + LEGEND_Y + at.y;
        let place = pos2(frame.left() + at.x, middle - galley.size().y / 2.0);
        if galley.elided {
            let area = Rect::from_min_size(place, galley.size());
            ui.interact(area, id.with(("legend", k)), Sense::hover())
                .on_hover_text(plot.series[k].name);
        }
        paint(ui, place, galley);
    }
    ring(ui, &response, 0);
    Plotted {
        response,
        hovered,
        picked,
    }
}
