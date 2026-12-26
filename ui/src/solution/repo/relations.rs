//! The relations graph, a page in the middle. Today the old Relations tab.
use super::Cx;
use eframe::egui::Ui;

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    crate::graph::relations(ui, cx.m, cx.out, cx.acts);
}
