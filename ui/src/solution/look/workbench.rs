//! Where the places of the window stand (`Workbench.css`): sizes, the rectangles that follow from
//! the window and the open panels, their grounds and the lines between them.
use super::*;
use eframe::egui::{pos2, vec2, Rect};

#[cfg(test)]
mod tests;

pub(in crate::solution) const TITLE: f32 = 36.0;
pub(in crate::solution) const RAIL: f32 = 64.0;
pub(in crate::solution) const STATUS: f32 = 22.0;
pub(in crate::solution) const LINE: f32 = 1.0;
/// The icons as one row, in a narrow window.
pub(in crate::solution) const RAIL_ROW: f32 = 26.0;
/// What the pages keep when the sides would take more.
pub(in crate::solution) const CENTER_LEAST: f32 = 320.0;

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::solution) struct Open {
    pub narrow: bool,
    /// The height the top bar takes here; zero when it is drawn elsewhere.
    pub title: f32,
    pub status: f32,
    pub left: Option<f32>,
    pub right: Option<f32>,
    pub bottom: Option<f32>,
    /// The bottom panel takes the place of the pages.
    pub bottom_large: bool,
    /// What the pages keep; two pages side by side ask for more.
    pub center_least: f32,
}

/// Every rectangle is what its place may draw in: the lines lie outside them.
#[derive(Clone, Debug)]
pub(in crate::solution) struct Frame {
    pub title: Rect,
    pub rail: Rect,
    pub left: Option<Rect>,
    pub center: Option<Rect>,
    pub bottom: Option<Rect>,
    pub right: Option<Rect>,
    pub status: Rect,
    pub lines: Vec<Rect>,
}

fn part(left: f32, top: f32, right: f32, bottom: f32) -> Rect {
    Rect::from_min_max(pos2(left, top), pos2(right.max(left), bottom.max(top)))
}

pub(in crate::solution) fn frame(window: Rect, open: &Open) -> Frame {
    let title = part(
        window.left(),
        window.top(),
        window.right(),
        window.top() + open.title,
    );
    let status = part(
        window.left(),
        (window.bottom() - open.status).max(title.bottom()),
        window.right(),
        window.bottom(),
    );
    let middle = part(window.left(), title.bottom(), window.right(), status.top());
    let mut frame = Frame {
        title,
        rail: Rect::from_min_size(middle.min, vec2(0.0, 0.0)),
        left: None,
        center: None,
        bottom: None,
        right: None,
        status,
        lines: Vec::new(),
    };
    if open.narrow {
        narrow(&mut frame, middle, open);
    } else {
        wide(&mut frame, middle, open);
    }
    frame
}

/// The icons in a row, and one place under it: a side as a drawer, the large bottom panel or the
/// pages.
fn narrow(frame: &mut Frame, middle: Rect, open: &Open) {
    let under = (middle.top() + RAIL_ROW).min(middle.bottom());
    frame.rail = part(middle.left(), middle.top(), middle.right(), under);
    let body = part(middle.left(), under, middle.right(), middle.bottom());
    if open.left.is_some() {
        frame.left = Some(body);
    } else if open.bottom.is_some() && open.bottom_large {
        frame.bottom = Some(body);
    } else if open.right.is_some() {
        frame.right = Some(body);
    } else {
        frame.center = Some(body);
    }
}

fn wide(frame: &mut Frame, middle: Rect, open: &Open) {
    let (top, bottom) = (middle.top(), middle.bottom());
    let rail_end = (middle.left() + RAIL).min(middle.right());
    frame.rail = part(middle.left(), top, rail_end - LINE, bottom);
    frame
        .lines
        .push(part(rail_end - LINE, top, rail_end, bottom));
    let (left, right) = (open.left.unwrap_or(0.0), open.right.unwrap_or(0.0));
    let least = if open.center_least > 0.0 {
        open.center_least
    } else {
        CENTER_LEAST
    };
    let budget = (middle.right() - rail_end - least).max(0.0);
    let scale = if left + right > budget {
        budget / (left + right)
    } else {
        1.0
    };
    let left_end = rail_end + left * scale;
    let right_start = middle.right() - right * scale;
    if open.left.is_some() {
        frame.left = Some(part(rail_end, top, left_end - LINE, bottom));
        frame
            .lines
            .push(part(left_end - LINE, top, left_end, bottom));
    }
    if open.right.is_some() {
        frame.right = Some(part(right_start + LINE, top, middle.right(), bottom));
        frame
            .lines
            .push(part(right_start, top, right_start + LINE, bottom));
    }
    match open.bottom {
        None => frame.center = Some(part(left_end, top, right_start, bottom)),
        Some(_) if open.bottom_large => {
            frame.bottom = Some(part(left_end, top, right_start, bottom));
        }
        Some(height) => {
            let split = (bottom - height).max(top);
            frame.center = Some(part(left_end, top, right_start, split));
            frame.bottom = Some(part(left_end, split + LINE, right_start, bottom));
            frame
                .lines
                .push(part(left_end, split, right_start, split + LINE));
        }
    }
}

/// The grounds of the places and the lines between them; drawn before what stands on them.
pub(in crate::solution) fn paint(painter: &egui::Painter, frame: &Frame) {
    let fill = |rect: Rect, color: Color32| {
        painter.rect_filled(rect, 0.0, color);
    };
    fill(frame.rail, theme::CHROME());
    for side in [frame.left, frame.right].into_iter().flatten() {
        fill(side, theme::RAISED());
    }
    for page in [frame.center, frame.bottom].into_iter().flatten() {
        fill(page, theme::PANEL());
    }
    for line in &frame.lines {
        fill(*line, theme::LINE());
    }
}
