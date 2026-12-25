//! A row that leads somewhere (ResultRow.css): an icon, a name, a detail and a word at the right.
use super::row_parts::{badge, badge_width, cut, ground, put, say, width_of, Badge};
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{self, pos2, vec2, Rect, Response, Sense, Ui, WidgetInfo};

pub(in crate::solution) const HEIGHT: f32 = 26.0;
const LEFT: f32 = 12.0;
const STEP: f32 = 14.0;
const RIGHT: f32 = 12.0;
const GAP: f32 = 8.0;
const ICON: f32 = 15.0;
const NAME: f32 = 13.0;
const DETAIL: f32 = 12.0;
const WORD: f32 = 11.5;
const NAME_SHARE: f32 = 0.6;

pub(in crate::solution) struct ResultRow<'a> {
    pub level: usize,
    pub icon: Option<(Icon, Ink)>,
    pub name: &'a str,
    pub detail: &'a str,
    pub badge: Option<Badge<'a>>,
    pub right: &'a str,
    pub selected: bool,
}

impl<'a> ResultRow<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            level: 0,
            icon: None,
            name,
            detail: "",
            badge: None,
            right: "",
            selected: false,
        }
    }
}

pub(in crate::solution) fn result_row(ui: &mut Ui, row: &ResultRow<'_>) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), tall(HEIGHT)), Sense::click());
    ground(ui, &response, rect, row.selected);
    let y = rect.center().y;
    let mut x = rect.left() + LEFT + row.level as f32 * STEP;
    if let Some((icon, ink)) = row.icon {
        let at = Rect::from_center_size(pos2(x + ICON / 2.0, y), vec2(ICON, ICON));
        icons::paint(ui, icon, at, ink.color());
        x += ICON + GAP;
    }
    let mut right = rect.right() - RIGHT;
    let mut whole = true;
    if !row.right.is_empty() {
        let width = width_of(ui, row.right, font(WORD, false)).min(rect.width() / 3.0);
        right -= width;
        let word = cut(
            ui,
            row.right,
            font(WORD, false),
            theme::TEXT_3(),
            width + 0.5,
        );
        whole &= !word.elided;
        let at = put(ui, right, y, word);
        say(ui, response.id.with("right"), at, row.right);
        right -= GAP;
    }
    if let Some(origin) = &row.badge {
        badge(ui, response.id.with("origin"), right, y, origin);
        right -= badge_width(ui, origin.words) + GAP;
    }
    let color = if row.selected {
        theme::TEXT()
    } else {
        theme::TEXT_2()
    };
    let most = if row.detail.is_empty() {
        right - x
    } else {
        (rect.width() * NAME_SHARE).min(right - x)
    };
    let name = cut(ui, row.name, font(NAME, false), color, most);
    whole &= !name.elided;
    let name = put(ui, x, y, name);
    if !row.detail.is_empty() {
        let left = name.right() + GAP;
        let detail = cut(
            ui,
            row.detail,
            font(DETAIL, false),
            theme::TEXT_3(),
            right - left,
        );
        whole &= !detail.elided;
        let at = put(ui, left, y, detail);
        say(ui, response.id.with("detail"), at, row.detail);
    }
    response.widget_info(|| {
        WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), row.selected, row.name)
    });
    ring(ui, &response, 0);
    let response = crate::widgets::reveal_focus(response);
    if whole {
        response
    } else {
        response.on_hover_text(format!("{}\n{}", row.name, row.detail))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    #[test]
    fn a_row_is_26_high_and_a_long_detail_stays_inside() {
        let long = "a detail far longer than the side pane that holds this row could ever show";
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(240.0, 80.0))
            .build_ui(move |ui| {
                let mut row = ResultRow::new("seed.csv");
                row.icon = Some((Icon::Datasets, Ink::Data));
                row.detail = long;
                row.right = "Ctrl P";
                result_row(ui, &row);
            });
        h.run();
        let row = h.get_by_label("seed.csv");
        assert_eq!(
            row.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::False)
        );
        assert!((row.rect().height() - HEIGHT).abs() < 0.5);
        assert!(h.get_by_label(long).rect().right() <= 240.0);
        h.get_by_label("Ctrl P");
    }
}
