//! The head of a group of pages: tabs that scroll sideways and the tools at the right end
//! (`EditorGroup.css`).
use super::{
    button::{click_area, ring_on},
    common::{at_end, one_line},
    *,
};
use crate::icons::{self, Icon};
use eframe::egui::{pos2, scroll_area::ScrollBarVisibility, vec2, Rect};

#[cfg(test)]
mod tests;

pub(in crate::solution) const HEIGHT: f32 = 35.0;
const TOOLS_PAD: f32 = 6.0;
const TOOL_GAP: f32 = 2.0;
/// The side of a tool.
fn side() -> f32 {
    theme::with(|t| t.controls.tool)
}

/// The room of a tool and where it is clicked: at least the least target.
fn room_of(ui: &mut Ui, width: f32, sense: Sense) -> (Rect, Response) {
    let (id, rect) = ui.allocate_space(vec2(width, side()));
    let area = click_area(rect, ui.spacing().item_spacing / 2.0);
    (rect, ui.interact(area, id, sense))
}
const GLYPH: f32 = 15.0;
const WORD: f32 = 12.0;
const WORD_PAD: f32 = 6.0;
const RADIUS: u8 = 4;
const MORE: f32 = 24.0;

pub(in crate::solution) fn top<T, U>(
    ui: &mut Ui,
    key: &str,
    tabs: impl FnOnce(&mut Ui) -> T,
    tools: impl FnOnce(&mut Ui) -> U,
) -> (T, U) {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), HEIGHT));
    ui.painter().rect_filled(rect, 0.0, theme::CHROME());
    line_below(ui, rect);
    let inner = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - 1.0));
    // The tabs are laid first so that Tab reaches them first; the tools take the room they took
    // the frame before.
    let id = ui.scope_id().with((key, "tools-width"));
    let used: f32 = ui.data(|data| data.get_temp(id)).unwrap_or(0.0);
    let strip = Rect::from_min_max(
        inner.min,
        pos2(
            (inner.right() - used - 2.0 * TOOLS_PAD).max(inner.left()),
            inner.bottom(),
        ),
    );
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .id_salt((key, "tabs"))
            .max_rect(strip)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    );
    // The bar is hidden, so the plain wheel moves the strip.
    row.style_mut().always_scroll_the_only_direction = true;
    let area = egui::ScrollArea::horizontal()
        .id_salt(key)
        .auto_shrink([false, false])
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
        .show(&mut row, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                tabs(ui)
            })
            .inner
        });
    more_marks(
        ui,
        area.inner_rect,
        area.state.clamped_offset().x,
        area.content_size.x,
    );
    let shown = area.inner;
    let end = Rect::from_min_max(inner.min, pos2(inner.right() - TOOLS_PAD, inner.bottom()));
    let (width, ran) = at_end(ui, end, key, |ui| {
        ui.spacing_mut().item_spacing.x = TOOL_GAP;
        tools(ui)
    });
    if width != used {
        ui.data_mut(|data| data.insert_temp(id, width));
    }
    (shown, ran)
}

/// A shade and an arrow at each edge of a strip that has more beyond it.
pub(in crate::solution) fn more_marks(ui: &Ui, strip: Rect, offset: f32, content: f32) {
    let before = offset > 0.5;
    let after = content - offset > strip.width() + 0.5;
    for (shown, edge, inward, arrow) in [
        (before, strip.left(), 1.0, "‹"),
        (after, strip.right(), -1.0, "›"),
    ] {
        if !shown {
            continue;
        }
        let inner = edge + inward * MORE;
        let (solid, clear) = (theme::CHROME(), Color32::TRANSPARENT);
        let mut mesh = egui::Mesh::default();
        for (x, y, color) in [
            (edge, strip.top(), solid),
            (inner, strip.top(), clear),
            (inner, strip.bottom(), clear),
            (edge, strip.bottom(), solid),
        ] {
            mesh.colored_vertex(pos2(x, y), color);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        ui.painter().add(mesh);
        ui.painter().text(
            pos2(edge + inward * 6.0, strip.center().y),
            egui::Align2::CENTER_CENTER,
            arrow,
            font(WORD + 3.0, true),
            theme::TEXT(),
        );
    }
}

/// A small button with an icon. `on` marks what it has opened.
pub(in crate::solution) fn tool(
    ui: &mut Ui,
    icon: Icon,
    name: &str,
    hover: &str,
    on: bool,
) -> Response {
    let (rect, response) = room_of(ui, side(), Sense::click());
    let response = crate::widgets::reveal_focus(response);
    let ink = ground(ui, &response, rect, on);
    icons::paint(
        ui,
        icon,
        Rect::from_center_size(rect.center(), vec2(GLYPH, GLYPH)),
        ink,
    );
    ring_on(ui, &response, rect, RADIUS);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, on, name));
    response.on_hover_text(hover)
}

/// A small button with a word.
pub(in crate::solution) fn word(ui: &mut Ui, label: &str, enabled: bool) -> Response {
    let words = one_line(
        ui,
        label,
        font(WORD, true),
        Color32::PLACEHOLDER,
        0.0,
        f32::INFINITY,
    );
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = room_of(ui, words.size().x + 2.0 * WORD_PAD, sense);
    let response = crate::widgets::reveal_focus(response);
    let ink = if enabled {
        ground(ui, &response, rect, false)
    } else {
        theme::TEXT_2().gamma_multiply(0.55)
    };
    let at = pos2(
        rect.left() + WORD_PAD,
        rect.center().y - words.size().y / 2.0,
    );
    ui.painter().galley(at, words, ink);
    ring_on(ui, &response, rect, RADIUS);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, label));
    response
}

/// Paints the ground of a tool and returns the colour of what stands on it.
fn ground(ui: &Ui, response: &Response, rect: Rect, on: bool) -> Color32 {
    let (fill, ink) = match (on, response.hovered()) {
        (true, _) => (Some(theme::ACCENT_SOFT()), theme::ACCENT_TEXT()),
        (false, true) => (Some(theme::HOVER()), theme::TEXT()),
        (false, false) => (None, theme::TEXT_2()),
    };
    if let Some(fill) = fill {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(RADIUS), fill);
    }
    ink
}
