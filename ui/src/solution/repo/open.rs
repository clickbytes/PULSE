//! Opening and switching projects: the start card without a repository, else the Open dialog.
use super::Cx;
use crate::theme;
use eframe::egui::{self, Ui};

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    if cx.m.session.is_none() {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::CHROME()))
            .show(ui, |ui| crate::panels::start_screen(ui, cx.m));
    } else if cx.m.open_dialog {
        egui::Window::new("Open")
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ui.ctx(), |ui| crate::panels::open_card(ui, cx.m));
    }
}
