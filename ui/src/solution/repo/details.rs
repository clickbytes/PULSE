//! Details, the right place: today the old Inspector with the old Evidence under it.
use super::Cx;
use crate::{theme, PanelAction, Tab};
use eframe::egui::{self, pos2, Rect, Ui};

#[derive(Default)]
pub(super) struct State {}

/// The share of the height the Inspector takes, as in the dock.
const INSPECTOR: f32 = 0.7;

fn half(ui: &mut Ui, salt: &str, rect: Rect) -> Ui {
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(salt).max_rect(rect));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing = ui.ctx().global_style().spacing.item_spacing;
    child
}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    let rect = ui.available_rect_before_wrap();
    let split = rect.top() + rect.height() * INSPECTOR;
    let upper = Rect::from_min_max(rect.min, pos2(rect.right(), split));
    let lower = Rect::from_min_max(pos2(rect.left(), split + 1.0), rect.max);
    let margin = egui::vec2(12.0, 10.0);
    let mut top = half(ui, "repo-inspector", upper.shrink2(margin));
    crate::panels::inspector(&mut top, cx.m, cx.out, cx.acts);
    ui.painter()
        .hline(rect.x_range(), split, egui::Stroke::new(1.0, theme::LINE()));
    let mut under = half(ui, "repo-evidence", lower.shrink2(margin));
    crate::panels::evidence(&mut under, cx.m, cx.out, cx.acts);
    // J, K and Enter act on the evidence after a click in it.
    if ui.input(|i| i.pointer.any_click()) && ui.rect_contains_pointer(lower) {
        cx.acts.push(PanelAction::FocusTab(Tab::Evidence));
    }
}
