//! `.card`: a titled group on a page, with a hairline under its head.
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{vec2, Margin};

const HEAD: f32 = 40.0;
const PAD_X: i8 = 15;
const PAD_Y: i8 = 5;
const GAP: f32 = 8.0;
const ICON: f32 = 17.0;
const TITLE: f32 = 13.0;

pub(in crate::solution) fn card<R>(
    ui: &mut Ui,
    icon: Option<Icon>,
    title: &str,
    count: Option<usize>,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    card_with_tools(ui, icon, title, count, |_| {}, add)
}

pub(in crate::solution) fn card_with_tools<R>(
    ui: &mut Ui,
    icon: Option<Icon>,
    title: &str,
    count: Option<usize>,
    tools: impl FnOnce(&mut Ui),
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let inner = HEAD - 2.0 * f32::from(PAD_Y);
    let frame = egui::Frame::new().inner_margin(Margin::symmetric(PAD_X, PAD_Y));
    let head = frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().interact_size.y = inner;
        ui.horizontal_wrapped(|ui| {
            ui.set_min_height(inner);
            ui.spacing_mut().item_spacing.x = GAP;
            if let Some(icon) = icon {
                let (rect, _) = ui.allocate_exact_size(vec2(ICON, ICON), Sense::hover());
                icons::paint(ui, icon, rect, theme::ACCENT_TEXT());
            }
            ui.label(text(title, TITLE, true).color(theme::TEXT()));
            if let Some(count) = count {
                super::count::count(ui, count);
            }
            tools(ui);
        });
    });
    line_below(ui, head.response.rect);
    ui.vertical(add).inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn a_head_with_its_count_and_the_body_below() {
        let long = "For and against ".repeat(12);
        let words = long.clone();
        let mut h = Harness::builder()
            .with_size(vec2(240.0, 400.0))
            .with_context_setup(theme::apply)
            .build_ui(move |ui| {
                card(ui, Some(Icon::Link), &words, Some(3), |ui| {
                    ui.label("body");
                });
            });
        h.run();
        let title = h.get_by_label(&long).rect();
        assert!(title.right() <= 240.0);
        h.get_by_label("3");
        assert!(h.get_by_label("body").rect().top() >= title.bottom());
    }
}
