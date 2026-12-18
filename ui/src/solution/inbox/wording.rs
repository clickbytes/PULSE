//! Bind both inbox presentations to the same loaded, validated link.
use super::*;
use pulse::verification::editorial::{wording, EditorialChange};

pub(in crate::solution) struct ComparedClaim {
    page: std::sync::Weak<Mounted>,
    link: String,
    file: String,
    result: Result<wording::ClaimComparison>,
}

pub(super) struct Context<'a> {
    pub reviews: &'a reviews::Reviews,
    pub comparison: Option<&'a ComparedClaim>,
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
        let pressed = reveal_focus(ui.add_enabled(self.ready, egui::Button::new(title))).clicked();
        ui.weak(self.file);
        if let Some(result) = self
            .comparison
            .filter(|c| c.link == link && c.file == self.file)
        {
            match &result.result {
                Ok(value) => wording_view::show(ui, l, value),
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
                link,
                file,
                result,
            })))
        });
    }

    pub(in crate::solution) fn claim_compared(&mut self, response: Box<ComparedClaim>) {
        if self.save_path.trim() == response.file
            && self.inbox.loaded.as_ref().is_some_and(|page| {
                response.page.as_ptr() == Arc::as_ptr(page)
                    && self.checks.database_epoch() == page.epoch
                    && self.checks.path.trim() == page.path
            })
        {
            self.inbox.comparison = Some(response);
        }
    }
}
