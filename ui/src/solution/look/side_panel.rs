//! What the left or the right place draws around a panel (`SidePanel.css`), and the small buttons
//! of a head (`.small-tools`).
use super::{
    button::{click_area, ring_on},
    common::{at_end, one_line, put},
    *,
};
use crate::icons::{self, Icon};
use eframe::egui::{pos2, vec2, Rect};

#[cfg(test)]
mod tests;

pub(in crate::solution) const HEAD: f32 = 35.0;
const GAP: f32 = 6.0;
const TITLE: f32 = 11.0;
const TRACKING: f32 = 0.7;
const TOOL_GLYPH: f32 = 15.0;
const TOOL_GAP: f32 = 2.0;
const TOOL_RADIUS: u8 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Side {
    Left,
    Right,
}

impl Side {
    /// Left and right inset of the head.
    fn inset(self) -> (f32, f32) {
        match self {
            Self::Left => (20.0, 6.0),
            Self::Right => (16.0, 8.0),
        }
    }
}

/// The title of the place and its tools. The right place only draws its title: its panel names
/// itself in the body.
pub(in crate::solution) fn head<R>(
    ui: &mut Ui,
    side: Side,
    title: &str,
    tools: impl FnOnce(&mut Ui) -> R,
) -> R {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEAD), Sense::hover());
    let (left, right) = side.inset();
    let inner = Rect::from_min_max(
        pos2(rect.left() + left, rect.top()),
        pos2(rect.right() - right, rect.bottom()),
    );
    let (used, out) = at_end(ui, inner, "side-tools", |ui| {
        ui.spacing_mut().item_spacing.x = TOOL_GAP;
        dense(ui, tools)
    });
    let words = one_line(
        ui,
        &title.to_uppercase(),
        font(TITLE, true),
        theme::TEXT_2(),
        TRACKING,
        inner.width() - used - GAP,
    );
    let cut = words.elided;
    let size = words.size();
    put(ui, inner.left(), inner.center().y, words);
    let at = Rect::from_min_size(pos2(inner.left(), inner.center().y - size.y / 2.0), size);
    let response = ui.interact(
        at,
        ui.scope_id().with(("side-title", title)),
        Sense::hover(),
    );
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, title));
    if cut {
        response.on_hover_text(title);
    }
    out
}

/// A small icon button in the head of a frame.
pub(in crate::solution) fn tool(ui: &mut Ui, icon: Icon, name: &str, on: bool) -> Response {
    let side = theme::with(|t| t.controls.tool);
    let (id, rect) = ui.allocate_space(vec2(side, side));
    let area = click_area(rect, ui.spacing().item_spacing / 2.0);
    let response = ui.interact(area, id, Sense::click());
    let response = crate::widgets::reveal_focus(response);
    let (ground, ink) = match (on, response.hovered()) {
        (true, _) => (Some(theme::ACCENT_SOFT()), theme::ACCENT_TEXT()),
        (false, true) => (Some(theme::HOVER()), theme::TEXT()),
        (false, false) => (None, theme::TEXT_2()),
    };
    if let Some(ground) = ground {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(TOOL_RADIUS), ground);
    }
    icons::paint(
        ui,
        icon,
        Rect::from_center_size(rect.center(), vec2(TOOL_GLYPH, TOOL_GLYPH)),
        ink,
    );
    ring_on(ui, &response, rect, TOOL_RADIUS);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, on, name));
    // A tool that cannot be pressed still says what it is.
    response.on_hover_text(name).on_disabled_hover_text(name)
}
