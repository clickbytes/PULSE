//! Steps in time under each other (Timeline.css, TimelineItem.css): a line with a dot for every
//! step, the step's code, its title and a sentence.
use super::row_parts::{cut, put, say};
use super::*;
use eframe::egui::{self, pos2, vec2, Rect, Response, Sense, Stroke, Ui, WidgetInfo};

const MARGIN: f32 = 12.0;
const INSET: f32 = 17.0;
const PAD: f32 = 10.0;
const GAP: f32 = 10.0;
const SPACE: f32 = 3.0;
const DOT: f32 = 4.5;
const DOT_AT: f32 = 17.5;
const TITLE: f32 = 13.0;
const TEXT: f32 = 12.0;
const CODE: f32 = 11.0;
const CODE_PAD: egui::Vec2 = egui::vec2(7.0, 3.0);

pub(in crate::solution) fn timeline<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let left = ui.cursor().left() + MARGIN;
    let top = ui.cursor().top();
    let inner = ui.horizontal(|ui| {
        ui.add_space(MARGIN + INSET);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0 * SPACE;
            add(ui)
        })
        .inner
    });
    let bottom = inner.response.rect.bottom();
    ui.painter().vline(
        left + 0.5,
        top..=bottom,
        Stroke::new(1.0, theme::LINE_STRONG()),
    );
    inner.inner
}

pub(in crate::solution) struct TimelineItem<'a> {
    pub token: &'a str,
    pub title: &'a str,
    pub text: &'a str,
    pub selected: bool,
}

pub(in crate::solution) fn timeline_item(ui: &mut Ui, item: &TimelineItem<'_>) -> Response {
    let width = ui.available_width();
    let code = cut(ui, item.token, mono(CODE), theme::TEXT(), width / 3.0);
    let box_size = code.size() + 2.0 * CODE_PAD;
    let left = PAD + box_size.x + GAP;
    let room = (width - left - PAD).max(40.0);
    let ink = if item.selected {
        theme::ACCENT_TEXT()
    } else {
        theme::TEXT()
    };
    let wrap = |words: &str, size: f32, strong: bool, color| {
        let job = egui::text::LayoutJob::simple(words.to_owned(), font(size, strong), color, room);
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let title = wrap(item.title, TITLE, true, ink);
    let text = (!item.text.is_empty()).then(|| wrap(item.text, TEXT, false, theme::TEXT_3()));
    let body = title.size().y + text.as_ref().map_or(0.0, |text| text.size().y);
    let height = body.max(box_size.y) + 2.0 * PAD;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if item.selected {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(4), theme::ACCENT_SOFT());
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(4), theme::HOVER());
    }
    let dot = pos2(rect.left() - INSET + 0.5, rect.top() + DOT_AT);
    let dot_ink = if item.selected {
        ui.painter()
            .circle_filled(dot, DOT + 4.0, theme::ACCENT_TEXT().gamma_multiply(0.13));
        theme::ACCENT_TEXT()
    } else {
        theme::TEXT_DISABLED()
    };
    ui.painter().circle_filled(dot, DOT, dot_ink);
    let top = rect.top() + PAD;
    let token = Rect::from_min_size(pos2(rect.left() + PAD, top), box_size);
    ui.painter()
        .rect_filled(token, CornerRadius::same(4), theme::OVERLAY());
    put(ui, token.left() + CODE_PAD.x, token.center().y, code);
    say(ui, response.id.with("token"), token, item.token);
    let at = pos2(rect.left() + left, top);
    let below = at.y + title.size().y;
    ui.painter().galley(at, title, ink);
    if let Some(text) = text {
        let at = Rect::from_min_size(pos2(at.x, below), text.size());
        ui.painter().galley(at.min, text, theme::TEXT_3());
        say(ui, response.id.with("text"), at, item.text);
    }
    response.widget_info(|| {
        WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            item.selected,
            item.title,
        )
    });
    ring(ui, &response, 4);
    crate::widgets::reveal_focus(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    #[test]
    fn a_step_is_named_by_its_title_and_says_when_it_is_picked() {
        let long = "a long sentence about what happened at this step of the history of the claim";
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(220.0, 240.0))
            .build_ui(move |ui| {
                timeline(ui, |ui| {
                    timeline_item(
                        ui,
                        &TimelineItem {
                            token: "R-019",
                            title: "The wider test failed",
                            text: long,
                            selected: true,
                        },
                    );
                });
            });
        h.run();
        let step = h.get_by_label("The wider test failed");
        assert_eq!(
            step.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        assert!(step.rect().right() <= 220.0);
        h.get_by_label("R-019");
        h.get_by_label(long);
    }
}
