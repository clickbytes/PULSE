//! The column of icons that chooses what the left panel shows (`ActivityBar.css`,
//! `ActivityItem.css`, the number on an icon from `Badge.css`).
use super::{
    common::{badge, badge_width, counted, BADGE},
    *,
};
use crate::icons::{self, Icon};
use eframe::egui::{
    pos2,
    text::{LayoutJob, TextWrapping},
    vec2, Rect,
};

#[cfg(test)]
mod tests;

pub(in crate::solution) const WIDTH: f32 = 64.0;
pub(in crate::solution) const ITEM: f32 = 56.0;
const TOP: f32 = 6.0;
const SIDE: f32 = 4.0;
const BOTTOM: f32 = 5.0;
const GAP: f32 = 3.0;
const GLYPH: f32 = 22.0;
const NAME: f32 = 11.0;
const LEADING: f32 = 1.15;
const EDGE: f32 = 2.0;
const BADGE_TOP: f32 = 4.0;
const BADGE_RIGHT: f32 = 8.0;
const BADGE_TEXT: f32 = 10.0;
const BADGE_PAD: f32 = 4.0;
const BADGE_RING: f32 = 2.0;

#[derive(Clone, Copy)]
pub(in crate::solution) struct Item<'a> {
    pub icon: Icon,
    /// The words under the icon.
    pub label: &'a str,
    /// What the button is called.
    pub name: &'a str,
    pub hint: &'a str,
    pub active: bool,
    pub badge: Option<&'a str>,
}

pub(in crate::solution) fn item(ui: &mut Ui, item: &Item<'_>) -> Response {
    let mut job = LayoutJob::single_section(
        item.label.to_owned(),
        egui::TextFormat {
            font_id: font(NAME, false),
            line_height: Some(NAME * LEADING),
            color: Color32::PLACEHOLDER,
            ..Default::default()
        },
    );
    job.halign = egui::Align::Center;
    job.wrap = TextWrapping {
        max_width: WIDTH - EDGE - 2.0 * SIDE,
        max_rows: 2,
        ..Default::default()
    };
    let name = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let height = (TOP + GLYPH + GAP + name.size().y + BOTTOM).max(ITEM);
    let (rect, response) = ui.allocate_exact_size(vec2(WIDTH, height), Sense::click());
    let response = crate::widgets::reveal_focus(response);
    let ink = if item.active || response.hovered() {
        theme::TEXT()
    } else {
        theme::TEXT_3()
    };
    if item.active {
        ui.painter().rect_filled(rect, 0.0, theme::RAISED());
        let edge = Rect::from_min_size(rect.min, vec2(EDGE, rect.height()));
        ui.painter().rect_filled(edge, 0.0, theme::ACCENT_TEXT());
    }
    let middle = rect.center().x + EDGE / 2.0;
    let glyph = Rect::from_min_size(
        pos2(middle - GLYPH / 2.0, rect.top() + TOP),
        vec2(GLYPH, GLYPH),
    );
    icons::paint(ui, item.icon, glyph, ink);
    let cut = name.elided;
    ui.painter()
        .galley(pos2(middle, glyph.bottom() + GAP), name, ink);
    if let Some(count) = counted(item.badge) {
        let width = badge_width(ui, count, BADGE_TEXT, BADGE_PAD);
        let at = Rect::from_min_size(
            pos2(rect.right() - BADGE_RIGHT - width, rect.top() + BADGE_TOP),
            vec2(width, BADGE),
        );
        ui.painter().rect_filled(
            at.expand(BADGE_RING),
            CornerRadius::same(10),
            theme::CHROME(),
        );
        badge(ui, at, count, BADGE_TEXT, theme::ACCENT(), theme::TEXT());
    }
    ring(ui, &response, 0);
    let enabled = ui.is_enabled();
    response
        .widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, item.active, item.name));
    if !item.hint.is_empty() {
        response.on_hover_text(item.hint)
    } else if cut {
        response.on_hover_text(item.label)
    } else {
        response
    }
}

/// The column: `items` from the top, `foot` at the bottom while there is room.
pub(in crate::solution) fn show<R>(
    ui: &mut Ui,
    items: impl FnOnce(&mut Ui) -> R,
    foot: impl FnOnce(&mut Ui),
) -> R {
    ui.spacing_mut().item_spacing.y = 0.0;
    let inner = items(ui);
    let id = ui.scope_id().with("activity-foot");
    let known = ui.data(|data| data.get_temp::<f32>(id)).unwrap_or(ITEM);
    ui.add_space((ui.available_height() - known).max(0.0));
    let used = ui.vertical(foot).response.rect.height();
    if (used - known).abs() > 0.5 {
        ui.data_mut(|data| data.insert_temp(id, used));
        ui.ctx().request_repaint();
    }
    inner
}
