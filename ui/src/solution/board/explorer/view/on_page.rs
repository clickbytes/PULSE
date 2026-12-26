//! "On this page" under the tree: the headings of the open page; a click scrolls to one.
use super::*;
use crate::solution::board::page_sections::{self, Section};
use crate::solution::look::view_pane;
use eframe::egui::{Align2, FontId, Rect, Sense, WidgetInfo};

const HEIGHT: f32 = 24.0;

fn row(ui: &mut Ui, l: Lang, section: &Section) {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), HEIGHT), Sense::click());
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

/// Says so when the page names no part. Nothing while no page is drawn, and the empty pane only
/// from the second pass without parts, so that it does not flash before a page has named them.
pub(super) fn show(ui: &mut Ui, l: Lang) {
    let sections = page_sections::list(ui.ctx());
    let quiet = egui::Id::unique("on-this-page-empty-since");
    let pass = ui.ctx().cumulative_pass_nr();
    if !sections.is_empty() || !page_sections::drawn(ui.ctx()) {
        ui.data_mut(|data| data.remove_temp::<u64>(quiet));
        if sections.is_empty() {
            return;
        }
    } else if ui.data_mut(|data| *data.get_temp_mut_or(quiet, pass)) == pass {
        ui.ctx().request_repaint();
        return;
    }
    let count = (!sections.is_empty()).then(|| sections.len().to_string());
    view_pane::show(
        ui,
        "on-this-page",
        l.t("On this page", "Na tej stronie"),
        count.as_deref(),
        false,
        |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if sections.is_empty() {
                ui.weak(l.t("No parts for this document.", "Ten dokument nie ma części."));
            }
            for section in &sections {
                row(ui, l, section);
            }
        },
    );
}
