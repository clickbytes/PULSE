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
    failure: Option<Failure>,
}

struct Failure {
    file: String,
    reason: String,
    focus_frame: Option<u64>,
}

pub(super) enum Action {
    Changed,
    Compare(String),
}

impl Actions {
    fn select(&mut self, location: &Location) {
        if self.location.as_ref() != Some(location) {
            *self = Self {
                location: Some(location.clone()),
                ..Default::default()
            };
        }
    }

    pub(in crate::solution) fn failed(
        &mut self,
        location: Location,
        file: String,
        reason: String,
        focus_frame: Option<u64>,
    ) {
        self.select(&location);
        self.failure = Some(Failure {
            file,
            reason,
            focus_frame,
        });
    }

    #[cfg(test)]
    pub(in crate::solution) fn failure_reason(&self) -> Option<&str> {
        self.failure.as_ref().map(|failure| failure.reason.as_str())
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        location: &Location,
        ready: bool,
        settings: &Preferences,
        setup: &str,
    ) -> Option<Action> {
        self.select(location);
        let opener = reveal_focus(
            ui.selectable_label(self.expanded, l.t("Compare document", "Porównaj dokument")),
        );
        let failure = self
            .failure
            .as_mut()
            .filter(|failure| failure.file == self.picker.path(setup));
        let focus_error = failure.as_ref().and_then(|failure| failure.focus_frame)
            == Some(ui.ctx().cumulative_frame_nr());
        if std::mem::take(&mut self.return_focus) || focus_error {
            opener.request_focus();
            opener.scroll_to_me(None);
        }
        if let Some(failure) = failure {
            failure.focus_frame = None;
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "Archive comparison failed",
                    "Nie udało się porównać archiwum",
                ),
            );
            ui.weak(l.t("Attempted archive", "Sprawdzane archiwum"));
            ui.add(egui::Label::new(&failure.file).wrap());
            ui.weak(&failure.reason);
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
            self.failure = None;
            return Some(Action::Compare(file.to_owned()));
        }
        if changed {
            self.failure = None;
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
