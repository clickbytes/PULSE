//! A comparison request always starts from the displayed document and sample.
use super::*;
use pulse::command::Location;
use widgets::{reveal_focus, ReceiptPicker};

#[derive(Default)]
pub(in crate::solution) struct Actions {
    location: Option<Location>,
    picker: ReceiptPicker,
    expanded: bool,
    return_focus: bool,
}

pub(super) enum Action {
    Changed,
    Compare(String),
}

impl Actions {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        location: &Location,
        ready: bool,
        settings: &Preferences,
        setup: &str,
    ) -> Option<Action> {
        if self.location.as_ref() != Some(location) {
            *self = Self {
                location: Some(location.clone()),
                ..Default::default()
            };
        }
        let opener = reveal_focus(
            ui.selectable_label(self.expanded, l.t("Compare document", "Porównaj dokument")),
        );
        if std::mem::take(&mut self.return_focus) {
            opener.request_focus();
            opener.scroll_to_me(None);
        }
        if opener.clicked() {
            self.expanded = !self.expanded;
        }
        if !self.expanded {
            return None;
        }
        ui.weak(l.t(
            "Choose a retained snapshot. This does not change the save path in Setup.",
            "Wybierz zapis z kopiami źródeł. Ścieżka w konfiguracji pozostanie bez zmian.",
        ));
        if let Some(sample) = &location.sample {
            ui.label(format!(
                "{} · {sample}",
                l.t("Selected sample", "Wybrana próbka")
            ));
        }
        let changed = ui
            .add_enabled_ui(ready, |ui| {
                self.picker.fields(ui, l, setup, &settings.snapshots)
            })
            .inner;
        let file = self.picker.path(setup);
        if reveal_focus(ui.add_enabled(
            ready && !file.is_empty(),
            egui::Button::new(l.t("Run comparison", "Porównaj z archiwum")),
        ))
        .clicked()
        {
            self.expanded = false;
            return Some(Action::Compare(file.to_owned()));
        }
        changed.then_some(Action::Changed)
    }

    pub(super) fn closed(&mut self, ui: &Ui) {
        self.expanded = false;
        self.return_focus = true;
        ui.ctx().request_repaint();
    }
}

#[cfg(test)]
mod tests;
