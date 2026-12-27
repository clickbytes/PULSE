//! "On this page" under the tree: the headings of the open page; a click scrolls to one.
use super::*;
use crate::solution::board::page_sections::{self, Section};
use crate::solution::look::view_pane;
use eframe::egui::{Align2, FontId, Rect, Sense, WidgetInfo};

fn row(ui: &mut Ui, l: Lang, section: &Section) {
    // A row of a list, as high as a row of the tree over it.
    let height = crate::solution::look::tree::height();
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, crate::theme::HOVER());
    }
    let y = rect.center().y;
    let icon = Rect::from_center_size(egui::pos2(rect.left() + 24.0, y), egui::vec2(14.0, 14.0));
    crate::icons::paint(ui, section.icon, icon, crate::theme::TEXT_3());
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .text(
            egui::pos2(rect.left() + 38.0, y),
            Align2::LEFT_CENTER,
            &section.title,
            FontId::proportional(13.0),
            crate::theme::TEXT(),
        );
    let name = format!(
        "{} · {}",
        l.t("On this page", "Na tej stronie"),
        section.title
    );
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, &name));
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            0.0,
            egui::Stroke::new(1.0, crate::theme::ACCENT_TEXT()),
            egui::StrokeKind::Inside,
        );
    }
    if crate::widgets::reveal_focus(response).clicked() {
        page_sections::go(ui.ctx(), &section.title);
    }
}

/// Nothing at all when the page names no part.
pub(super) fn show(ui: &mut Ui, l: Lang) {
    let sections = page_sections::list(ui.ctx());
    if sections.is_empty() {
        return;
    }
    let count = sections.len().to_string();
    view_pane::show(
        ui,
        "on-this-page",
        l.t("On this page", "Na tej stronie"),
        Some(&count),
        false,
        |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for section in &sections {
                row(ui, l, section);
            }
        },
    );
}
