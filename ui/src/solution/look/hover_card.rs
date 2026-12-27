//! A card about one thing, over the page (`HoverCard.css`), with the rows it holds
//! (`KeyValue.css`) and the badge that says where a value comes from (`origin.css`).
use super::{common::one_line, *};
use eframe::egui::{pos2, vec2, Margin, Rect};

#[cfg(test)]
mod tests;

pub(in crate::solution) const WIDTH: f32 = 420.0;
const HEAD_PAD_X: f32 = 12.0;
const HEAD_TOP: f32 = 8.0;
const HEAD_BOTTOM: f32 = 6.0;
const HEAD_GAP: f32 = 8.0;
const KIND: f32 = 10.0;
const TRACKING: f32 = 0.8;
const TITLE: f32 = 13.0;
const EDGE: f32 = 3.0;
const RADIUS: u8 = 5;
const BADGE: f32 = 16.0;
const BADGE_TEXT: f32 = 10.0;
const BADGE_PAD: f32 = 6.0;

pub(in crate::solution) struct Head<'a> {
    pub kind: &'a str,
    pub title: &'a str,
    pub ink: Ink,
}

/// The card as wide as the room it is given.
pub(in crate::solution) fn show<R>(
    ui: &mut Ui,
    head: &Head<'_>,
    body: impl FnOnce(&mut Ui) -> R,
) -> R {
    let shadow = ui.style().visuals.popup_shadow;
    let framed = egui::Frame::NONE
        .fill(theme::OVERLAY())
        .stroke(Stroke::new(1.0, theme::LINE_STRONG()))
        .corner_radius(RADIUS)
        .shadow(shadow)
        .inner_margin(Margin {
            left: 2,
            right: 0,
            top: 0,
            bottom: 0,
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            top(ui, head);
            egui::Frame::NONE
                .inner_margin(Margin {
                    left: 12,
                    right: 12,
                    top: 8,
                    bottom: 10,
                })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    ui.visuals_mut().widgets.noninteractive.fg_stroke.color = theme::TEXT_2();
                    body(ui)
                })
                .inner
        });
    let edge = framed.response.rect;
    ui.painter().rect_filled(
        Rect::from_min_size(edge.min, vec2(EDGE, edge.height())),
        CornerRadius {
            nw: RADIUS,
            sw: RADIUS,
            ne: 0,
            se: 0,
        },
        head.ink.color(),
    );
    framed.inner
}

fn top(ui: &mut Ui, head: &Head<'_>) {
    let width = ui.available_width();
    let kind = capitals_galley(
        ui,
        head.kind,
        KIND,
        TRACKING,
        head.ink.color(),
        (width - 2.0 * HEAD_PAD_X) * 0.6,
    );
    let room = width - 2.0 * HEAD_PAD_X - kind.size().x - HEAD_GAP;
    // The whole title: a long one takes more lines rather than being cut.
    let job = egui::text::LayoutJob::simple(
        head.title.to_owned(),
        font(TITLE, true),
        Color32::PLACEHOLDER,
        room,
    );
    let title = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let first = title.rows.first().map_or(0.0, |row| row.height());
    let line = title.size().y.max(kind.size().y);
    let (_, rect) = ui.allocate_space(vec2(width, HEAD_TOP + line + HEAD_BOTTOM + 1.0));
    line_below(ui, rect);
    let middle = rect.top() + HEAD_TOP + first.max(kind.size().y) / 2.0;
    let left = rect.left() + HEAD_PAD_X;
    let kind_width = kind.size().x;
    let kind_rect = Rect::from_min_size(pos2(left, middle - kind.size().y / 2.0), kind.size());
    ui.painter().galley(kind_rect.min, kind, head.ink.color());
    let title_rect = Rect::from_min_size(
        pos2(left + kind_width + HEAD_GAP, middle - first / 2.0),
        title.size(),
    );
    ui.painter().galley(title_rect.min, title, theme::TEXT());
    let id = ui.scope_id().with("hover-card-head");
    ui.interact(kind_rect, id.with("kind"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, head.kind));
    ui.interact(title_rect, id.with("title"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, head.title));
}

/// A name on the left and its value on the right, with a line under them.
pub(in crate::solution) fn pair(ui: &mut Ui, key: &str, value: &str, ink: Ink) {
    let row = ui.horizontal_wrapped(|ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(text(key, 13.0, false).color(theme::TEXT_2()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(text(value, 13.0, false).color(ink.color())).wrap());
        });
    });
    let rect = row.response.rect.expand2(vec2(0.0, 5.0));
    ui.add_space(5.0);
    line_below(ui, rect);
}

pub(in crate::solution) fn badge(ui: &mut Ui, words: &str, ink: Ink) -> Response {
    let galley = badge_galley(ui, words, f32::INFINITY);
    let (rect, response) = ui.allocate_exact_size(badge_size(&galley), Sense::hover());
    paint_badge(ui, rect, galley, ink);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, words));
    response
}

pub(super) fn badge_galley(ui: &Ui, words: &str, width: f32) -> std::sync::Arc<egui::Galley> {
    one_line(
        ui,
        words,
        font(BADGE_TEXT, true),
        Color32::PLACEHOLDER,
        0.2,
        width,
    )
}

pub(super) fn badge_size(words: &egui::Galley) -> egui::Vec2 {
    vec2(words.size().x + 2.0 * BADGE_PAD, BADGE)
}

pub(super) fn paint_badge(ui: &Ui, rect: Rect, words: std::sync::Arc<egui::Galley>, ink: Ink) {
    let (ground, edge) = badge_frame(ink);
    ui.painter().rect(
        rect,
        CornerRadius::same(3),
        ground,
        edge,
        egui::StrokeKind::Inside,
    );
    let at = pos2(
        rect.left() + BADGE_PAD,
        rect.center().y - words.size().y / 2.0,
    );
    ui.painter().galley(at, words, mark_words(ink));
}
