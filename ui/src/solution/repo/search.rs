//! Search, commands and the revision, across the top. Today the old top bar and picker.
use super::Cx;
use eframe::egui::Ui;

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    crate::panels::top_bar(ui, cx.m, cx.out);
    let ctx = ui.ctx().clone();
    crate::panels::revision_picker(&ctx, cx.m, cx.out);
}
