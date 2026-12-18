//! A path override belongs to one explicitly loaded Inbox.
use super::*;

pub(super) type Chooser = widgets::ReceiptPicker;

fn show(picker: &mut Chooser, ui: &mut Ui, l: Lang, setup: &str, recent: &[String]) -> bool {
    if !widgets::disclosure(
        ui,
        "inbox-archive",
        l.t("Choose archive", "Wybierz archiwum"),
    ) {
        if picker.has_override() {
            let path = picker.path(setup);
            let path = if path.is_empty() {
                l.t("No archive selected", "Nie wybrano archiwum")
            } else {
                path
            };
            ui.weak(format!(
                "{} · {path}",
                l.t("Inbox only", "Tylko w sprawach")
            ));
        }
        return false;
    }
    ui.weak(l.t(
        "For this loaded Inbox only. Compare or inspect to read the file and verify its scope.",
        "Wybór dotyczy wczytanych spraw. Porównanie lub sprawdzenie danych odczyta plik i zweryfikuje zakres.",
    ));
    picker.fields(ui, l, setup, recent)
}

impl Studio {
    pub(super) fn choose_inbox_archive(&mut self, ui: &mut Ui, l: Lang) {
        let changed = ui
            .add_enabled_ui(self.pending.is_none(), |ui| {
                show(
                    &mut self.inbox.chooser,
                    ui,
                    l,
                    &self.save_path,
                    &self.prefs.snapshots,
                )
            })
            .inner;
        if changed {
            self.inbox.inspected = None;
            self.inbox.comparison = None;
        }
    }
}
