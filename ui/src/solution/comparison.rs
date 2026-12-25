//! A document comparison is attached to one key and one optional sample in the loaded view.
use super::*;
use pulse::solution::compare::*;
use std::cell::Cell;
use widgets::{card, identifier, reveal_focus, Lang};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    Setup,
    Research,
    Resume,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::solution) struct RetainedComparison {
    path: PathBuf,
    session: String,
    receipt_hash: String,
}

#[derive(Clone)]
pub(super) struct ComparisonPanel {
    file: String,
    session: String,
    workspace_session: String,
    diff: Arc<DocumentComparison>,
    entry: Entry,
    focus_close: Cell<Option<u64>>,
    retained: Option<RetainedComparison>,
    applied_at: Option<(std::sync::Weak<SolutionView>, pulse::command::Location)>,
}

pub(super) struct ArchiveFailure {
    workspace: std::sync::Weak<SolutionView>,
    location: pulse::command::Location,
    file: String,
    reason: Error,
    resume: bool,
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
        let file = self.save_path.trim().to_owned();
        self.read_comparison(w, file, key, sample, Entry::Setup, None);
    }

    pub(super) fn compare_archive(&mut self, w: &Arc<SolutionView>, file: String) {
        if self.pending.is_some() || file.trim().is_empty() {
            return;
        }
        let selection = &self.nav.current;
        let Some(key) = &selection.document else {
            return;
        };
        let Some(document) = w.view.documents.get(key) else {
            return;
        };
        if selection.experiment.is_some()
            || selection.sample.as_ref().is_some_and(|sample| {
                !document
                    .measurement
                    .as_ref()
                    .and_then(|series| w.view.series.get(series))
                    .is_some_and(|series| series.samples.contains_key(sample))
            })
        {
            return;
        }
        self.read_comparison(
            w,
            file,
            key.clone(),
            selection.sample.clone(),
            Entry::Research,
            None,
        );
    }

    pub(super) fn resume_archive_comparison(
        &mut self,
        w: &Arc<SolutionView>,
        location: pulse::command::Location,
        saved: RetainedComparison,
    ) {
        let Some(key) = location.document.clone() else {
            return;
        };
        self.read_comparison(
            w,
            saved.path.display().to_string(),
            key,
            location.sample.clone(),
            Entry::Resume,
            Some((location, saved)),
        );
    }

    fn read_comparison(
        &mut self,
        w: &Arc<SolutionView>,
        file: String,
        key: String,
        sample: Option<String>,
        entry: Entry,
        restore: Option<(pulse::command::Location, RetainedComparison)>,
    ) {
        let current = w.clone();
        let maps = (entry == Entry::Setup).then(|| self.prefs.maps.clone());
        let archive_location = restore
            .as_ref()
            .map(|(loc, _)| loc.clone())
            .or_else(|| (entry == Entry::Research).then(|| self.nav.current.clone()));
        self.comparison = None;
        self.run(move || {
            let empty = Mapping::default();
            let mut retained = None;
            let authorized_path = match &restore {
                Some((_, saved)) => saved.path.clone(),
                None => std::path::absolute(&file)?,
            };
            let result = current.compare_document_receipt_with(
                &authorized_path,
                &key,
                sample.as_deref(),
                |r| {
                    if entry != Entry::Setup && !r.retained {
                        return Err(Error(
                            "document archive comparison requires a retained receipt".into(),
                        ));
                    }
                    let m = Manifest::parse(&r.manifest)?;
                    if m.lab_id != current.manifest.lab_id
                        || m.solution_id != current.manifest.solution_id
                    {
                        return Err(Error("different solution identity".into()));
                    }
                    if r.retained {
                        retained = Some(RetainedComparison {
                            path: authorized_path.clone(),
                            session: r.session.clone(),
                            receipt_hash: digest(&serde_json::to_vec(r)?),
                        });
                    }
                    if let Some((_, saved)) = &restore {
                        if retained.as_ref() != Some(saved) {
                            return Err(Error("the comparison archive changed".into()));
                        }
                    }
                    Ok(maps
                        .as_ref()
                        .and_then(|maps| maps.get(&scope_key(&m, &r.manifest)))
                        .unwrap_or(&empty))
                },
            );
            let ReceiptComparison { session, diff } = match (result, archive_location) {
                (Ok(result), _) => result,
                (Err(reason), Some(location)) => {
                    return Ok(Outcome::ArchiveComparisonFailed(Box::new(ArchiveFailure {
                        workspace: Arc::downgrade(&current),
                        location,
                        file,
                        reason,
                        resume: entry == Entry::Resume,
                    })));
                }
                (Err(reason), None) => return Err(reason),
            };
            Ok(Outcome::DocumentDiff(Box::new(ComparisonPanel {
                file,
                session,
                workspace_session: current.receipt.session.clone(),
                diff: Arc::new(diff),
                entry,
                focus_close: Cell::new(None),
                retained,
                applied_at: restore.map(|(location, _)| (Arc::downgrade(&current), location)),
            })))
        })
    }

    fn comparison_unobscured(&self) -> bool {
        self.active && !self.startup.shown && self.wizard.is_none()
    }

    fn comparison_board_visible(&self) -> bool {
        self.comparison_unobscured()
            && !self.settings
            && !self.checks.shown
            && !self.drawer
            && !self.drafts.shown
            && !self.inbox.shown
    }

    pub(super) fn archive_comparison_failed(
        &mut self,
        failure: ArchiveFailure,
        ctx: &egui::Context,
    ) {
        if failure.resume {
            if self
                .workspace
                .as_ref()
                .is_some_and(|workspace| Arc::as_ptr(workspace) == failure.workspace.as_ptr())
                && self.workbench.active_compare_location() == Some(&failure.location)
            {
                let l = Lang(self.prefs.pl);
                let reason = format!(
                    "{} · {}",
                    l.t(
                        "Could not reopen the pinned comparison archive",
                        "Nie można otworzyć przypiętego archiwum porównania",
                    ),
                    failure.reason.0,
                );
                let mut workbench = std::mem::take(&mut self.workbench);
                self.resume_unavailable(reason, &mut workbench);
                self.workbench = workbench;
            }
            return;
        }
        if self.nav.current != failure.location
            || !self
                .workspace
                .as_ref()
                .is_some_and(|workspace| Arc::as_ptr(workspace) == failure.workspace.as_ptr())
        {
            return;
        }
        let focus = self
            .comparison_board_visible()
            .then(|| ctx.cumulative_frame_nr());
        self.comparison_actions
            .failed(failure.location, failure.file, failure.reason.0, focus);
    }

    pub(super) fn compared_document(&mut self, panel: Box<ComparisonPanel>, ctx: &egui::Context) {
        if let Some((pin, location)) = &panel.applied_at {
            if self
                .workspace
                .as_ref()
                .is_some_and(|w| Arc::as_ptr(w) == pin.as_ptr())
                && self.workbench.active_compare_location() == Some(location)
            {
                self.workbench.remember_comparison(location, &panel);
                self.comparison = Some(panel);
            }
            return;
        }
        if !self
            .workspace
            .as_ref()
            .is_some_and(|workspace| workspace.receipt.session == panel.workspace_session)
        {
            return;
        }
        let matches = panel.matches(&self.nav.current);
        if matches && self.comparison_unobscured() && panel.entry == Entry::Setup && self.settings {
            self.settings = false;
            self.inbox.close();
            self.drafts.shown = false;
            self.checks.shown = false;
            self.drawer = false;
        } else if matches && panel.entry == Entry::Research && self.comparison_board_visible() {
            panel.focus_close.set(Some(ctx.cumulative_frame_nr()));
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
        let retained = prior
            .receipt
            .retained
            .then(|| -> Result<_> {
                Ok(RetainedComparison {
                    path: std::path::absolute(&file)?,
                    session: prior.receipt.session.clone(),
                    receipt_hash: digest(&serde_json::to_vec(&prior.receipt)?),
                })
            })
            .transpose()?;
        Ok(Outcome::DocumentDiff(Box::new(Self {
            file,
            session: prior.receipt.session,
            workspace_session: current.receipt.session.clone(),
            diff: Arc::new(diff),
            entry: Entry::Setup,
            focus_close: Cell::new(None),
            retained,
            applied_at: None,
        })))
    }

    pub(super) fn retained_pin(&self) -> Option<RetainedComparison> {
        self.retained.clone()
    }

    pub fn matches(&self, loc: &pulse::command::Location) -> bool {
        loc.experiment.is_none()
            && loc.document.as_ref() == Some(&self.diff.key)
            && loc.sample == self.diff.sample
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
                        let button =
                            reveal_focus(ui.button(l.t("Close comparison", "Zamknij porównanie")));
                        if self.focus_close.take() == Some(ui.ctx().cumulative_frame_nr()) {
                            button.request_focus();
                            button.scroll_to_me(None);
                        }
                        close = button.clicked();
                        ui.label(&d.key);
                    });
                    ui.weak(l.t("Compared archive", "Porównane archiwum"));
                    ui.add(egui::Label::new(&self.file).wrap());
                    identifier(
                        ui,
                        l.t("Compared snapshot session", "Sesja porównywanego zapisu"),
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

impl RetainedComparison {
    pub(super) fn usable(&self) -> bool {
        self.path.is_absolute()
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
