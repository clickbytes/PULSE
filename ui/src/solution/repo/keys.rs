//! Keys and their help. Today the old list of keys; the keys are still read by the shell.
use super::Cx;
use eframe::egui::Ui;

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    let ctx = ui.ctx().clone();
    crate::panels::help_overlay(&ctx, cx.m);
}
