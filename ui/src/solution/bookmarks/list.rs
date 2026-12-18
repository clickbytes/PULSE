use super::*;

fn label(selector: &PinSelector) -> String {
    match selector {
        PinSelector::Study { study } => study.clone(),
        PinSelector::Document { key, sample: None } => key.clone(),
        PinSelector::Document {
            key,
            sample: Some(sample),
        } => format!("{key} · {sample}"),
        PinSelector::Experiment {
            experiment,
            view,
            sample,
        } => format!("{experiment} / {view} · {sample}"),
    }
}

enum Action {
    Open,
    Compare,
    Remove,
}

impl Studio {
    fn can_compare(&self, pin: &SavedPin) -> bool {
        let Some(w) = &self.workspace else {
            return false;
        };
        let PinSelector::Document { key, sample } = pin.selector() else {
            return false;
        };
        let loc = &self.nav.current;
        w.manifest.lab_id == pin.lab()
            && w.manifest.solution_id == pin.solution()
            && loc.document.as_ref() == Some(key)
            && loc.sample == *sample
    }

    pub(in crate::solution) fn bookmark_button(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        w: &Arc<SolutionView>,
    ) {
        let Some(selector) = selected(w, &self.nav.current) else {
            return;
        };
        let path = match &self.opened_from {
            OpenedFrom::Receipt(file) => file.clone(),
            _ => PathBuf::from(self.save_path.trim()),
        };
        let enabled = !path.as_os_str().is_empty() && self.pending.is_none();
        if reveal_focus(ui.add_enabled(
            enabled,
            egui::Button::new(l.t("Pin selection", "Przypnij wybór")),
        ))
        .on_hover_text(format!("{}\n{}", label(&selector), path.display()))
        .on_disabled_hover_text(l.t("Save a snapshot first", "Najpierw zapisz sesję"))
        .clicked()
        {
            self.capture_bookmark(w.clone(), selector, path);
        }
    }

    pub(in crate::solution) fn bookmark_list(&mut self, ui: &mut Ui, l: Lang) {
        if self.prefs.bookmarks.is_empty() {
            return;
        }
        let mut action = None;
        card(ui, l.t("Pinned revisions", "Przypięte wersje"), |ui| {
            let range = widgets::page_with_labels(
                ui,
                "bookmarks",
                self.prefs.bookmarks.len(),
                l.t("Previous pins", "Poprzednie wersje"),
                l.t("Next pins", "Następne wersje"),
            );
            for index in range {
                let Slot::Known(pin) = &self.prefs.bookmarks[index] else {
                    ui.colored_label(
                        theme::AMBER(),
                        l.t(
                            "Unrecognized pin kept in preferences",
                            "Zachowano nierozpoznane przypięcie w ustawieniach",
                        ),
                    );
                    continue;
                };
                let compare = self.can_compare(pin);
                let key = (pin.receipt_digest(), pin.revision(), pin.path());
                ui.push_id(key, |ui| {
                    if let Some(cmd) = self.bookmarks.row(ui, l, pin, compare, index + 1) {
                        action = Some((index, cmd));
                    }
                });
            }
        });
        if let Some((index, cmd)) = action {
            let Slot::Known(pin) = self.prefs.bookmarks[index].clone() else {
                return;
            };
            match cmd {
                Action::Open => self.open_bookmark(pin, Mode::Open),
                Action::Compare => self.open_bookmark(pin, Mode::Compare),
                Action::Remove => {
                    self.prefs.bookmarks.remove(index);
                    self.bookmarks.removing = None;
                    if self
                        .bookmarks
                        .failed
                        .as_ref()
                        .is_some_and(|(p, _)| p == &pin)
                    {
                        self.bookmarks.failed = None;
                    }
                    self.message = l
                        .t(
                            "Pin removed. Snapshot kept.",
                            "Odpięto wersję. Zachowano zapis.",
                        )
                        .into();
                    self.failed = false;
                }
            }
        }
    }
}

impl Panel {
    fn row(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        pin: &SavedPin,
        compare: bool,
        number: usize,
    ) -> Option<Action> {
        ui.separator();
        ui.weak(format!("{} / {}", pin.lab(), pin.solution()));
        ui.strong(label(pin.selector()));
        ui.label(pin.path().display().to_string());
        identifier(ui, l.t("Revision", "Wersja"), pin.revision());
        if let Some((_, reason)) = self.failed.as_ref().filter(|(p, _)| p == pin) {
            ui.colored_label(theme::AMBER(), reason);
        }
        let suffix = format!("#{} · {}", number, &pin.revision()[..10]);
        ui.horizontal_wrapped(|ui| {
            if reveal_focus(ui.button(format!(
                "{} · {suffix}",
                l.t("Open pin", "Otwórz przypiętą wersję")
            )))
            .clicked()
            {
                return Some(Action::Open);
            }
            if compare
                && reveal_focus(ui.button(format!(
                    "{} · {suffix}",
                    l.t("Compare pin", "Porównaj wersję")
                )))
                .clicked()
            {
                return Some(Action::Compare);
            }
            if self.removing.as_ref() == Some(pin) {
                if reveal_focus(ui.button(l.t("Confirm unpin", "Potwierdź odpięcie"))).clicked() {
                    return Some(Action::Remove);
                }
                if reveal_focus(ui.button(l.t("Cancel", "Anuluj"))).clicked() {
                    self.removing = None;
                }
            } else if reveal_focus(ui.button(format!("{} · {suffix}", l.t("Unpin", "Odepnij"),)))
                .clicked()
            {
                self.removing = Some(pin.clone());
            }
            None
        })
        .inner
    }
}
