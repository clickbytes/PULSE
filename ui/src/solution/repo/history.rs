//! The status history, in the bottom panel. Today the old History.
use super::Cx;
use eframe::egui::Ui;

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    crate::panels::history(ui, cx.m);
}
