//! A document comparison is attached to one key and one optional sample in the loaded view.
use super::*;
use pulse::solution::compare::*;
use widgets::{card, identifier, reveal_focus, Lang};

pub(super) struct ComparisonPanel {
    file: String,
    session: String,
    diff: DocumentComparison,
}

impl Studio {
    pub(super) fn compare_selected(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        let Some(key) = self.nav.current.document.clone() else {
            return;
        };
        let sample = self.nav.current.sample.clone();
        let label = l.t("Compare selected document", "Porównaj wybrany dokument");
        if !reveal_focus(
            ui.add_enabled(
                self.pending.is_none() && !self.save_path.trim().is_empty(),
                egui::Button::new(label),
            )
            .on_hover_text(&key),
        )
        .clicked()
        {
            return;
        }
        let current = w.clone();
        let file = self.save_path.trim().to_owned();
        let maps = self.prefs.maps.clone();
        self.comparison = None;
        self.run(move || {
            let empty = Mapping::default();
            let ReceiptComparison { session, diff } = current.compare_document_receipt_with(
                Path::new(&file),
                &key,
                sample.as_deref(),
                |r| {
                    let m = Manifest::parse(&r.manifest)?;
                    if m.lab_id != current.manifest.lab_id
                        || m.solution_id != current.manifest.solution_id
                    {
                        return Err(Error("different solution identity".into()));
                    }
                    Ok(maps.get(&scope_key(&m, &r.manifest)).unwrap_or(&empty))
                },
            )?;
            Ok(Outcome::DocumentDiff(Box::new(ComparisonPanel {
                file,
                session,
                diff,
            })))
        })
    }

    pub(super) fn compared_document(&mut self, panel: Box<ComparisonPanel>) {
        if panel.matches(&self.nav.current) {
            self.settings = false;
            self.checks.shown = false;
            self.drawer = false;
        } else {
            self.message = format!(
                "{} · {}",
                widgets::Lang(self.prefs.pl).t("Comparison ready", "Porównanie gotowe"),
                panel.diff.key
            );
        }
        self.comparison = Some(panel);
    }
}
impl ComparisonPanel {
    pub(super) fn prepare(
        current: &SolutionView,
        prior: Workspace,
        file: String,
        key: &str,
        sample: Option<&str>,
    ) -> Result<Outcome> {
        let diff = current.compare_document(&prior, key, sample)?;
        Ok(Outcome::DocumentDiff(Box::new(Self {
            file,
            session: prior.receipt.session,
            diff,
        })))
    }

    pub fn matches(&self, loc: &pulse::command::Location) -> bool {
        loc.document.as_ref() == Some(&self.diff.key) && loc.sample == self.diff.sample
    }

    pub fn show(&self, ui: &mut Ui, l: Lang) -> bool {
        let d = &self.diff;
        let mut close = false;
        ui.push_id(("document-diff", &d.key, &self.session, &d.sample), |ui| {
            card(
                ui,
                l.t("Document comparison", "Porównanie dokumentu"),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        close =
                            reveal_focus(ui.button(l.t("Close comparison", "Zamknij porównanie")))
                                .clicked();
                        ui.label(&d.key);
                    });
                    ui.weak(&self.file);
                    identifier(
                        ui,
                        l.t("Earlier session", "Poprzednia sesja"),
                        &self.session,
                    );
                    let before = l.t("Snapshot", "Zapis");
                    let after = l.t("Loaded view", "Wczytany widok");
                    if ui.available_width() >= 600. {
                        ui.columns(2, |cols| {
                            side(&mut cols[0], l, before, &d.before);
                            side(&mut cols[1], l, after, &d.after);
                        });
                    } else {
                        side(ui, l, before, &d.before);
                        ui.separator();
                        side(ui, l, after, &d.after);
                    }
                    if let Some(id) = &d.sample {
                        let msg = match d.sample_comparison {
                            SampleComparison::NotRequested => "",
                            SampleComparison::Unavailable => l.t(
                                "Values unavailable for comparison",
                                "Brak wartości do porównania",
                            ),
                            SampleComparison::DifferentMeasurement => {
                                l.t("Different measurement sources", "Różne źródła pomiaru")
                            }
                            SampleComparison::DifferentUnit => {
                                l.t("Different units", "Różne jednostki")
                            }
                            SampleComparison::Comparable => {
                                l.t("Same measurement and unit", "Ten sam pomiar i jednostka")
                            }
                        };
                        ui.strong(format!("{id} · {msg}"));
                    }
                    fields(ui, l, d.fields.as_ref());
                    markdown(ui, l, d.markdown.as_ref());
                },
            )
        });
        close
    }
}

fn provenance(ui: &mut Ui, l: Lang, loc: &SourceLocation) {
    ui.label(format!("{}/{}", loc.repo, loc.path));
    if let Some(rev) = &loc.revision {
        identifier(ui, l.t("Revision", "Wersja"), rev)
    }
    if let Some(hash) = &loc.hash {
        identifier(ui, l.t("File digest", "Skrót pliku"), hash)
    }
}
fn side(ui: &mut Ui, l: Lang, title: &str, side: &DocumentSide) {
    ui.push_id(title, |ui| {
        ui.strong(title);
        identifier(ui, l.t("Manifest", "Opis"), &side.manifest_hash);
        provenance(ui, l, &side.location);
        match &side.state {
            DocumentState::Absent { reason } => {
                ui.weak(match reason {
                    Absence::Unbound => l.t("Outside source bindings", "Poza zakresem źródeł"),
                    Absence::FileAbsent => l.t("File absent", "Brak pliku"),
                });
            }
            DocumentState::Unavailable { reason } => {
                ui.colored_label(
                    theme::AMBER(),
                    format!(
                        "{} · {reason}",
                        l.t("Source unavailable", "Brak dostępu do źródła")
                    ),
                );
            }
            DocumentState::Present {
                alias,
                kind,
                measurement,
            } => {
                ui.label(format!("{alias} · {}", l.kind(kind)));
                match measurement.as_ref() {
                    MeasurementState::Unlinked => {
                        ui.weak(l.t("No linked measurement", "Brak powiązanego pomiaru"));
                    }
                    MeasurementState::Unavailable {
                        key,
                        reason,
                        source,
                    } => {
                        ui.colored_label(theme::AMBER(), format!("{key} · {reason}"));
                        if let Some(loc) = source {
                            provenance(ui, l, loc)
                        }
                    }
                    MeasurementState::Present {
                        source,
                        unit,
                        threshold,
                        sample,
                        ..
                    } => {
                        if let Some(v) = sample {
                            ui.strong(match v {
                                ComparedSample::Absent => l.t("Row absent", "Brak wiersza").into(),
                                ComparedSample::Null => l
                                    .t("Row present without a value", "Wiersz bez wartości")
                                    .into(),
                                ComparedSample::Value { value } => format!("{value} {unit}"),
                            });
                        }
                        ui.label(format!("{} · {threshold} {unit}", l.t("Threshold", "Próg")));
                        ui.collapsing(l.t("Measurement source", "Źródło pomiaru"), |ui| {
                            provenance(ui, l, source)
                        });
                    }
                }
            }
        }
    });
}
fn excerpt(e: &Excerpt) -> String {
    if e.truncated {
        format!("{}…", e.text)
    } else {
        e.text.clone()
    }
}
fn fields(ui: &mut Ui, l: Lang, fields: Option<&FieldDiff>) {
    let Some(f) = fields else { return };
    ui.collapsing(
        format!(
            "{} · {}",
            l.t("Changed fields", "Zmienione pola"),
            f.changed
        ),
        |ui| {
            if f.truncated {
                ui.weak(l.t("Partial field preview", "Skrócony podgląd pól"));
            }
            for r in &f.rows {
                ui.strong(excerpt(&r.name));
                for (sign, value) in [("−", &r.before), ("+", &r.after)] {
                    if let Some(v) = value {
                        ui.monospace(format!("{sign} {}", excerpt(v)));
                    }
                }
            }
        },
    );
}
fn markdown(ui: &mut Ui, l: Lang, md: Option<&MarkdownDiff>) {
    let Some(md) = md else {
        ui.weak(l.t(
            "Text comparison unavailable",
            "Tekst niedostępny do porównania",
        ));
        return;
    };
    if !md.changed {
        ui.weak(l.t("Markdown unchanged", "Tekst Markdown bez zmian"));
        return;
    }
    ui.strong(format!(
        "Markdown · {} → {} B",
        md.before_bytes, md.after_bytes
    ));
    if md.summary_only {
        ui.weak(l.t(
            "Line limit exceeded. Only totals are shown.",
            "Przekroczony limit wierszy. Pokazano tylko sumy.",
        ));
    } else if md.truncated {
        ui.colored_label(
            theme::AMBER(),
            format!(
                "{} · {}",
                l.t(
                    "Partial preview. Omitted blocks",
                    "Skrócony podgląd. Pominięte bloki"
                ),
                md.omitted_blocks
            ),
        );
    }
    for block in &md.blocks {
        ui.separator();
        for (prefix, range, color) in [
            ("−", &block.before, theme::ROSE()),
            ("+", &block.after, theme::GREEN()),
        ] {
            for (i, line) in range.lines.iter().enumerate() {
                let text = excerpt(line).replace("\r", "␍").replace("\n", "␊");
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!("{prefix} {}  {text}", range.start + i))
                            .monospace()
                            .color(color),
                    )
                    .wrap(),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests;
