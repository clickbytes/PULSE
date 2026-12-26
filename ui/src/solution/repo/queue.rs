//! The queue, in the bottom panel. Today the old Queue.
use super::Cx;
use eframe::egui::Ui;

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    crate::panels::queue(ui, cx.m, cx.out, cx.acts);
}
