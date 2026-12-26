//! The records tree, in the left panel. Today the old Explorer.
use super::Cx;
use eframe::egui::Ui;

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    crate::panels::explorer(ui, cx.m, cx.projects, cx.out, cx.acts);
}
