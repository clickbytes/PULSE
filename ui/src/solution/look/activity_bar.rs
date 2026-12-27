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

/// The width of the column, a value of the theme.
pub(in crate::solution) fn width() -> f32 {
    theme::with(|t| t.controls.activity)
}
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
    /// Stands under the icon instead, where a word of `label` is wider than the column.
    pub short: Option<&'a str>,
    /// What the button is called.
    pub name: &'a str,
    pub hint: &'a str,
    pub active: bool,
    pub badge: Option<&'a str>,
}

/// The widest a line of the words may be.
fn room() -> f32 {
    width() - EDGE - 2.0 * SIDE
}

/// Whether every word of `words` stands on a line unbroken.
fn fits(ui: &Ui, words: &str) -> bool {
    words.split_whitespace().all(|word| {
        let font = font(NAME, false);
        let word = ui
            .painter()
            .layout_no_wrap(word.to_owned(), font, Color32::PLACEHOLDER);
        word.size().x <= room()
    })
}

/// The words under the icon, on at most two rows that break only between words. A word wider
/// than the column is cut with an ellipsis; the hint then says it whole.
fn words_of(ui: &Ui, words: &str) -> std::sync::Arc<egui::Galley> {
    let whole = fits(ui, words);
    let mut job = LayoutJob::single_section(
        words.to_owned(),
        egui::TextFormat {
            font_id: font(NAME, false),
            line_height: Some(NAME * LEADING),
            color: Color32::PLACEHOLDER,
            ..Default::default()
        },
    );
    job.halign = egui::Align::Center;
    job.wrap = TextWrapping {
        max_width: room(),
        max_rows: if whole { 2 } else { 1 },
        break_anywhere: !whole,
        ..Default::default()
    };
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

pub(in crate::solution) fn item(ui: &mut Ui, item: &Item<'_>) -> Response {
    let short = item.short.filter(|_| !fits(ui, item.label));
    let name = words_of(ui, short.unwrap_or(item.label));
    let width = width();
    let height = (TOP + GLYPH + GAP + name.size().y + BOTTOM).max(ITEM);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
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
        let wide = badge_width(ui, count, BADGE_TEXT, BADGE_PAD);
        let at = Rect::from_min_size(
            pos2(rect.right() - BADGE_RIGHT - wide, rect.top() + BADGE_TOP),
            vec2(wide, BADGE),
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
    // A label that is not shown whole is said whole: in the hint, and for a reader of the screen
    // where the name does not hold it already.
    let mut hint = item.hint.to_owned();
    if short.is_some() && !hint.contains(item.label) {
        hint = match hint.as_str() {
            "" => item.label.to_owned(),
            hint => format!("{} · {hint}", item.label),
        };
    }
    if short.is_some() && !item.name.contains(item.label) {
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_description(item.label));
    }
    if !hint.is_empty() {
        response.on_hover_text(hint)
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
