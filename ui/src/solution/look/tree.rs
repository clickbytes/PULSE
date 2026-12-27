//! One row of the lab tree (Tree.css, TreeItem.css): a line for every level, an icon in the colour of
//! its kind, the name, its code after it and the marks at the right. The caller sets no space between
//! rows, so the lines of the levels stay unbroken.
use super::button::{click_area, ring_on};
use super::row_parts::{cut, ground, put, width_of};
use super::sign::{sign, Sign};
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{self, vec2, Rect, Response, Sense, Stroke, Ui, WidgetInfo};

#[cfg(test)]
mod tests;

/// The height of a row at the built-in text size.
pub(in crate::solution) fn height() -> f32 {
    theme::with(|t| t.controls.list_row)
}

const START: f32 = 6.0;
const STEP: f32 = 14.0;
const LINE_START: f32 = 12.0;
const END: f32 = 8.0;
const GAP: f32 = 4.0;
const FOLD: f32 = 12.0;
const ICON: f32 = 15.0;
const CODE_GAP: f32 = 6.0;
const NAME_TEXT: f32 = 13.0;
const CODE_TEXT: f32 = 11.5;
const MARK_SIGN: f32 = 12.0;
const MARK_GAP: f32 = 3.0;

#[derive(Clone, Copy)]
pub(in crate::solution) struct Mark {
    pub sign: Sign,
    pub ink: Ink,
    pub count: Option<usize>,
}

pub(in crate::solution) struct TreeItem<'a> {
    pub level: usize,
    /// Whether it is open, and the accessible name of the control that turns it.
    pub fold: Option<(bool, &'a str)>,
    pub icon: Icon,
    pub ink: Ink,
    pub name: &'a str,
    pub code: Option<&'a str>,
    pub marks: &'a [Mark],
    pub selected: bool,
    pub quiet: bool,
    pub strong: bool,
}

/// The row, and whether its fold control was used.
pub(in crate::solution) fn tree_item(ui: &mut Ui, item: &TreeItem<'_>) -> (Response, bool) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), tall(height())), Sense::click());
    ground(ui, &response, rect, item.selected);
    let y = rect.center().y;
    for level in 0..item.level {
        let x = rect.left() + LINE_START + level as f32 * STEP + 0.5;
        ui.painter()
            .vline(x, rect.y_range(), Stroke::new(1.0, theme::LINE()));
    }
    let fold_left = rect.left() + START + item.level as f32 * STEP;
    let icon_left = fold_left + FOLD + GAP;
    let name_left = icon_left + ICON + GAP;
    let icon = Rect::from_center_size(egui::pos2(icon_left + ICON / 2.0, y), vec2(ICON, ICON));
    icons::paint(ui, item.icon, icon, item.ink.color());

    let mut right = rect.right() - END;
    for mark in item.marks.iter().rev() {
        if let Some(count) = mark.count {
            let galley = cut(
                ui,
                &count.to_string(),
                font(CODE_TEXT, true),
                mark.ink.color(),
                f32::INFINITY,
            );
            right -= galley.size().x;
            put(ui, right, y, galley);
            right -= MARK_GAP;
        }
        right -= MARK_SIGN;
        let at = Rect::from_center_size(
            egui::pos2(right + MARK_SIGN / 2.0, y),
            vec2(MARK_SIGN, MARK_SIGN),
        );
        sign(ui, at, mark.sign, mark.ink.color());
        right -= GAP;
    }

    let lit = item.selected || response.hovered() || item.strong;
    let color = if item.quiet {
        theme::TEXT_DISABLED()
    } else if lit {
        theme::TEXT()
    } else {
        theme::TEXT_2()
    };
    // A long name is cut before the code is: the code keeps up to two fifths of the line.
    let full = (right - name_left).max(0.0);
    let reserved = item.code.map_or(0.0, |code| {
        (width_of(ui, code, font(CODE_TEXT, false)) + CODE_GAP).min(full * 0.4)
    });
    let room = full - reserved;
    let name = cut(ui, item.name, font(NAME_TEXT, item.strong), color, room);
    let name = put(ui, name_left, y, name);
    if let Some(code) = item.code {
        let left = name.right() + CODE_GAP;
        let whole = width_of(ui, code, font(CODE_TEXT, false));
        let width = (right - left).min(whole);
        // A cut code needs room for more than its ellipsis; a whole one is drawn however short.
        if width > 8.0 || width >= whole {
            let code = cut(
                ui,
                code,
                font(CODE_TEXT, false),
                theme::TEXT_3(),
                width + 0.5,
            );
            put(ui, left, y, code);
        }
    }

    response.widget_info(|| {
        WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            item.selected,
            item.name,
        )
    });
    ring(ui, &response, 0);
    let response = crate::widgets::reveal_focus(response);

    let mut turned = false;
    if let Some((open, words)) = item.fold {
        let area = Rect::from_x_y_ranges(fold_left - 2.0..=fold_left + FOLD + 2.0, rect.y_range());
        // The arrow is small: it is clicked on the least target, over the gaps beside it.
        let wide = click_area(area, vec2(f32::INFINITY, 0.0));
        let fold = ui.interact(wide, response.id.with("fold"), Sense::click());
        fold.widget_info(|| WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), words));
        let arrow = Rect::from_center_size(area.center(), vec2(FOLD, FOLD));
        let ink = if fold.hovered() {
            theme::TEXT()
        } else {
            theme::TEXT_3()
        };
        icons::paint(ui, crate::widgets::chevron_icon(open), arrow, ink);
        ring_on(ui, &fold, area, 3);
        turned = crate::widgets::reveal_focus(fold).clicked();
    }
    (response, turned)
}
