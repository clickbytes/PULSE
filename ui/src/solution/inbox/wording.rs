//! Bind both inbox presentations to the same loaded, validated link.
use super::*;
use pulse::verification::editorial::{wording, EditorialChange};

use pulse::verification::{retained, Task};
pub(in crate::solution) type ComparedClaim = Read<wording::ClaimComparison>;
pub(in crate::solution) type Inspected = Read<retained::Report>;
pub(in crate::solution) struct Read<T> {
    page: std::sync::Weak<Mounted>,
    key: String,
    file: String,
    result: Result<T>,
}

pub(super) struct Context<'a> {
    pub reviews: &'a reviews::Reviews,
    pub comparison: Option<&'a ComparedClaim>,
    pub inspected: Option<&'a Inspected>,
    pub file: &'a str,
    pub ready: bool,
}

impl Context<'_> {
    pub fn compare(&self, ui: &mut Ui, l: Lang, link: &str) -> bool {
        let title = l.t("Compare claim wording", "Porównaj treść tezy");
        if self.file.is_empty() {
            ui.weak(l.t(
                "To compare wording, choose a retained snapshot file in Setup.",
                "Aby porównać treść, wskaż plik zapisu z kopiami źródeł w Konfiguracji.",
            ));
            return false;
        }
        self.show(ui, l, title, link, self.comparison, wording_view::show)
    }

    pub fn inspect(&self, ui: &mut Ui, l: Lang, task: &Task) -> bool {
        if self.file.is_empty() {
            ui.weak(l.t(
                "To inspect the original inputs, choose a retained snapshot file in Setup.",
                "Aby sprawdzić pierwotne dane, wskaż plik zapisu z kopiami źródeł w Konfiguracji.",
            ));
            return false;
        }
        self.show(
            ui,
            l,
            l.t("Inspect retained inputs", "Sprawdź dane z archiwum"),
            task.target.hash(),
            self.inspected,
            retained_view::show,
        )
    }

    fn show<T>(
        &self,
        ui: &mut Ui,
        l: Lang,
        title: &str,
        key: &str,
        read: Option<&Read<T>>,
        render: impl FnOnce(&mut Ui, Lang, &T),
    ) -> bool {
        let pressed = reveal_focus(ui.add_enabled(self.ready, egui::Button::new(title))).clicked();
        ui.weak(self.file);
        if let Some(result) = read.filter(|c| c.key == key && c.file == self.file) {
            match &result.result {
                Ok(value) => render(ui, l, value),
                Err(error) => {
                    ui.colored_label(theme::AMBER(), &error.0);
                }
            }
        }
        pressed
    }
}

impl Studio {
    pub(super) fn compare_claim(
        &mut self,
        w: &Arc<SolutionView>,
        page: &Arc<Mounted>,
        link: String,
    ) {
        if self.pending.is_some() || self.save_path.trim().is_empty() {
            return;
        }
        self.inbox.comparison = None;
        let file = self.save_path.trim().to_owned();
        let page = page.clone();
        let workspace = w.clone();
        self.run(move || {
            let claim = page
                .snapshot
                .editorial
                .as_ref()
                .and_then(|projection| {
                    projection.events.iter().find_map(|e| match &e.change {
                        EditorialChange::Link { claim, .. } if e.link == link => Some(claim),
                        _ => None,
                    })
                })
                .ok_or_else(|| Error("Missing editorial link in loaded inbox".into()))?;
            let result = wording::compare(&workspace, &page.inbox.scope, claim, Path::new(&file));
            Ok(Outcome::ClaimCompared(Box::new(ComparedClaim {
                page: Arc::downgrade(&page),
                key: link,
                file,
                result,
            })))
        });
    }

    pub(in crate::solution) fn claim_compared(&mut self, response: Box<ComparedClaim>) {
        if self.applies_to_inbox(&response) {
            self.inbox.comparison = Some(response);
        }
    }

    pub(super) fn inspect_retained(&mut self, page: &Arc<Mounted>, task: String) {
        if self.pending.is_some() || self.save_path.trim().is_empty() {
            return;
        }
        self.inbox.inspected = None;
        let file = self.save_path.trim().to_owned();
        let page = page.clone();
        self.run(move || {
            let task = page
                .task(&task)
                .ok_or_else(|| Error("Missing check in loaded inbox".into()))?;
            let result = retained::inspect(&task.target, Path::new(&file));
            Ok(Outcome::EvidenceInspected(Box::new(Read {
                page: Arc::downgrade(&page),
                key: task.target.hash().to_owned(),
                file,
                result,
            })))
        });
    }

    pub(in crate::solution) fn evidence_inspected(&mut self, response: Box<Inspected>) {
        if self.applies_to_inbox(&response) {
            self.inbox.inspected = Some(response);
        }
    }

    fn applies_to_inbox<T>(&self, response: &Read<T>) -> bool {
        self.save_path.trim() == response.file
            && self.inbox.loaded.as_ref().is_some_and(|page| {
                response.page.as_ptr() == Arc::as_ptr(page)
                    && self.checks.database_epoch() == page.epoch
                    && self.checks.path.trim() == page.path
            })
    }
}
