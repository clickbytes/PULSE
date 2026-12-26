//! The status line, across the foot. Today the old status bar.
use super::Cx;
use eframe::egui::Ui;

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    crate::panels::status_bar(ui, cx.m, cx.focused);
}
