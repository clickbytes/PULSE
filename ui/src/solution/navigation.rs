use super::*;

/// Arrow keys remain available to move the caret in the browser's filter.
pub(super) fn history_shortcut(ui: &Ui) -> Option<Navigate> {
    if ui.ctx().text_edit_focused() || ui.ctx().any_popup_open() {
        return None;
    }
    ui.input_mut(|input| {
        if input.consume_key(egui::Modifiers::ALT, egui::Key::ArrowLeft) {
            Some(Navigate::Back)
        } else if input.consume_key(egui::Modifiers::ALT, egui::Key::ArrowRight) {
            Some(Navigate::Forward)
        } else {
            None
        }
    })
}
