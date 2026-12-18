use super::*;

impl Buffer {
    pub(super) fn invalidate(&mut self) {
        self.preview = None;
        self.discard = false;
        self.error = None;
    }

    pub(super) fn fields(&mut self, ui: &mut Ui, l: Lang, w: &SolutionView, location: &Location) {
        let c = &mut self.claim;
        let mut changed = false;
        card(ui, l.t("Research study", "Badanie"), |ui| {
            ui.horizontal_wrapped(|ui| {
                for n in w.manifest.nodes.iter().filter(|n| n.kind == Kind::Research) {
                    changed |= ui
                        .selectable_value(
                            &mut c.study,
                            n.id.clone(),
                            format!("{} · {}", n.name, n.id),
                        )
                        .changed();
                }
            });
            if let Some(pin) = &self.sample {
                ui.label(format!(
                    "{} · {} · {}",
                    l.t("Attached", "Załączono"),
                    pin.document(),
                    pin.sample()
                ));
                identifier(ui, l.t("Input", "Wejście"), pin.hash());
                if reveal_focus(ui.button(l.t("Detach sample", "Odłącz próbkę"))).clicked() {
                    self.sample = None;
                    changed = true;
                }
            } else if let Some(selected) = location
                .experiment
                .as_ref()
                .and_then(|e| e.sample.as_ref())
                .or(location.sample.as_ref())
            {
                if reveal_focus(ui.button(format!(
                    "{} · {selected}",
                    l.t("Attach sample", "Dołącz próbkę")
                )))
                .clicked()
                {
                    match pins::target(w, location, l) {
                        Some(Ok(sample)) => {
                            self.sample = Some(sample);
                            changed = true;
                        }
                        Some(Err(e)) => self.error = Some(e.0),
                        None => {}
                    }
                }
            }
        });
        card(ui, l.t("Claim details", "Treść tezy"), |ui| {
            for (index, (label, value, rows)) in [
                (l.t("Claim ID · C-0000", "ID tezy · C-0000"), &mut c.id, 1),
                (l.t("Title", "Tytuł"), &mut c.title, 1),
                (l.t("Statement", "Treść"), &mut c.statement, 2),
                (l.t("Quantifier", "Kwantyfikator"), &mut c.quantifier, 1),
                (l.t("Scope", "Zakres"), &mut c.scope, 2),
                (l.t("Criterion", "Kryterium"), &mut c.criterion, 2),
                (
                    l.t("Assumptions (optional)", "Założenia (opcjonalne)"),
                    &mut c.assumptions,
                    2,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                changed |= ui
                    .push_id(index, |ui| text_field(ui, label, value, rows))
                    .inner;
            }
        });
        if changed {
            self.invalidate();
        }
        if reveal_focus(ui.button(l.t("Preview claim", "Podgląd tezy"))).clicked() {
            self.invalidate();
            match self.claim.preview(w, self.sample.as_ref()) {
                Ok(p) => self.preview = Some(p),
                Err(e) => self.error = Some(e.0),
            }
        }
        if let Some(message) = &self.error {
            ui.colored_label(theme::ROSE(), message);
        }
    }

    pub(super) fn discard(&mut self, ui: &mut Ui, l: Lang) -> bool {
        if self.discard {
            ui.horizontal_wrapped(|ui| {
                if reveal_focus(ui.button(l.t("Keep editing", "Wróć do edycji"))).clicked() {
                    self.discard = false;
                }
                reveal_focus(ui.button(l.t("Confirm discard", "Potwierdź usunięcie"))).clicked()
            })
            .inner
        } else {
            self.discard = reveal_focus(ui.button(l.t("Discard draft", "Usuń szkic"))).clicked();
            false
        }
    }
}

pub(super) fn review(ui: &mut Ui, l: Lang, p: &ClaimDraftPreview, output: &mut String) -> bool {
    let mut export = false;
    card(ui, l.t("Markdown preview", "Podgląd Markdown"), |ui| {
        let t = p.target();
        ui.label(format!(
            "{} / {} / {} · {} / {}",
            t.lab, t.solution, t.study, t.repository, t.path
        ));
        if let Some(rev) = &t.revision {
            identifier(ui, l.t("Revision", "Wersja"), rev);
        }
        identifier(ui, "SHA-256", p.hash());
        ui.add(
            egui::Label::new(egui::RichText::new(p.markdown()).monospace())
                .wrap()
                .selectable(true),
        );
        match p.availability() {
            DraftAvailability::Unchecked { repositories } => {
                ui.colored_label(
                    theme::AMBER(),
                    format!(
                        "{} · {}",
                        l.t(
                            "Cannot check existing IDs",
                            "Nie można sprawdzić istniejących ID"
                        ),
                        repositories.join(", ")
                    ),
                );
            }
            DraftAvailability::Checked => {
                let name = t.path.rsplit('/').next().unwrap_or_default();
                text_field(
                    ui,
                    &format!(
                        "{} · {name}",
                        l.t("External file path", "Ścieżka poza repozytoriami")
                    ),
                    output,
                    1,
                );
                export = reveal_focus(ui.add_enabled(
                    !output.is_empty(),
                    egui::Button::new(l.t("Confirm export", "Potwierdź eksport")),
                ))
                .clicked();
            }
        }
    });
    export
}
