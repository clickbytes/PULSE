//! A path override belongs to one explicitly loaded Inbox.
//! Selecting a file never mounts a workspace or touches the Setup save target.
use super::*;

#[derive(Default)]
pub(super) struct Chooser {
    selected: Option<String>,
}

impl Chooser {
    pub(super) fn path<'a>(&'a self, setup: &'a str) -> &'a str {
        self.selected.as_deref().unwrap_or(setup).trim()
    }

    fn show(&mut self, ui: &mut Ui, l: Lang, setup: &str, recent: &[String]) -> bool {
        let open = widgets::disclosure(
            ui,
            "inbox-archive",
            l.t("Choose archive", "Wybierz archiwum"),
        );
        if !open {
            if let Some(path) = &self.selected {
                ui.weak(format!(
                    "{} · {}",
                    l.t("Inbox only", "Tylko w sprawach"),
                    path
                ));
            }
            return false;
        }
        let mut changed = false;
        ui.weak(l.t(
            "For this loaded Inbox only. Compare or inspect to read the file and verify its scope.",
            "Wybór dotyczy wczytanych spraw. Porównanie lub sprawdzenie danych odczyta plik i zweryfikuje zakres.",
        ));
        let mut input = self.selected.as_deref().unwrap_or(setup).to_owned();
        if widgets::text_field(ui, l.t("Archive path", "Ścieżka archiwum"), &mut input, 1) {
            self.selected = Some(input);
            changed = true;
        }
        if self.selected.is_some()
            && reveal_focus(ui.button(l.t("Use Setup path", "Użyj ścieżki z konfiguracji")))
                .clicked()
        {
            self.selected = None;
            changed = true;
        }
        if !recent.is_empty() {
            ui.weak(l.t(
                "Recent snapshots on this device",
                "Ostatnie zapisy na tym urządzeniu",
            ));
            for (index, path) in recent.iter().take(12).enumerate() {
                ui.push_id(index, |ui| {
                    let label = format!("{} · #{}", l.t("Use archive", "Użyj archiwum"), index + 1);
                    ui.horizontal_wrapped(|ui| {
                        if reveal_focus(ui.selectable_label(self.path(setup) == path.trim(), label))
                            .clicked()
                        {
                            self.selected = Some(path.clone());
                            changed = true;
                        }
                        ui.add(egui::Label::new(path.as_str()).wrap());
                    });
                });
            }
        }
        changed
    }
}

impl Studio {
    pub(super) fn choose_inbox_archive(&mut self, ui: &mut Ui, l: Lang) {
        let changed = ui
            .add_enabled_ui(self.pending.is_none(), |ui| {
                self.inbox
                    .chooser
                    .show(ui, l, &self.save_path, &self.prefs.snapshots)
            })
            .inner;
        if changed {
            self.inbox.inspected = None;
            self.inbox.comparison = None;
        }
    }
}
