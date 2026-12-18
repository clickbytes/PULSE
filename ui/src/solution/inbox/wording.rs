//! Bind both inbox presentations to the same loaded, validated link.
use super::*;
use pulse::verification::editorial::{wording, EditorialChange};

use pulse::verification::{retained, Observation, ProposedFinding, Task};
pub(in crate::solution) type ComparedClaim = Read<wording::ClaimComparison>;
pub(in crate::solution) type Inspected = Read<retained::Report, Selection>;
pub(in crate::solution) struct Read<T, K = String> {
    page: std::sync::Weak<Mounted>,
    key: K,
    file: String,
    result: Result<T>,
}

pub(in crate::solution) struct Selection {
    task: String,
    attempt: String,
    finding: String,
    input_hash: String,
}

fn recorded<'a>(task: &'a Task, id: &str) -> Option<(&'a ProposedFinding, &'a Observation)> {
    let attempt = task.attempts.iter().find(|attempt| attempt.id == id)?;
    let finding = attempt.finding.as_ref()?;
    let observation = attempt.observation.as_ref()?;
    (observation.input_hash == task.target.hash()).then_some((finding, observation))
}

impl Selection {
    fn matches(&self, task: &Task, attempt: &str, finding: &ProposedFinding) -> bool {
        self.task == task.id
            && self.attempt == attempt
            && self.finding == finding.id
            && self.input_hash == task.target.hash()
    }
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
                "Choose an archive in Inbox or Setup.",
                "Wybierz archiwum w Sprawach lub Konfiguracji.",
            ));
            return false;
        }
        let comparison = self.comparison.filter(|read| read.key == link);
        self.show(ui, l, title, comparison, wording_view::show)
    }

    pub fn inspect(&self, ui: &mut Ui, l: Lang, task: &Task, attempt: &str) -> Option<Selection> {
        let (finding, observation) = recorded(task, attempt)?;
        retained_view::recorded(ui, l, observation);
        if self.file.is_empty() {
            ui.weak(l.t(
                "Choose an archive in Inbox or Setup.",
                "Wybierz archiwum w Sprawach lub Konfiguracji.",
            ));
            return None;
        }
        let inspected = self
            .inspected
            .filter(|read| read.key.matches(task, attempt, finding));
        self.show(
            ui,
            l,
            l.t("Inspect retained inputs", "Sprawdź dane z archiwum"),
            inspected,
            retained_view::show,
        )
        .then(|| Selection {
            task: task.id.clone(),
            attempt: attempt.into(),
            finding: finding.id.clone(),
            input_hash: observation.input_hash.clone(),
        })
    }

    fn show<T, K>(
        &self,
        ui: &mut Ui,
        l: Lang,
        title: &str,
        read: Option<&Read<T, K>>,
        render: impl FnOnce(&mut Ui, Lang, &T),
    ) -> bool {
        let pressed = reveal_focus(ui.add_enabled(self.ready, egui::Button::new(title))).clicked();
        ui.weak(self.file);
        if let Some(result) = read.filter(|c| c.file == self.file) {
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
        let file = self.inbox.chooser.path(&self.save_path).to_owned();
        if self.pending.is_some() || file.is_empty() {
            return;
        }
        self.inbox.comparison = None;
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

    pub(super) fn inspect_retained(&mut self, page: &Arc<Mounted>, selection: Selection) {
        let file = self.inbox.chooser.path(&self.save_path).to_owned();
        if self.pending.is_some() || file.is_empty() {
            return;
        }
        self.inbox.inspected = None;
        let page = page.clone();
        self.run(move || {
            let task = page
                .task(&selection.task)
                .ok_or_else(|| Error("Missing check in loaded inbox".into()))?;
            recorded(task, &selection.attempt)
                .filter(|(finding, _)| selection.matches(task, &selection.attempt, finding))
                .ok_or_else(|| {
                    Error("Selected finding or observation unavailable in loaded inbox".into())
                })?;
            let result = retained::inspect(&task.target, Path::new(&file));
            Ok(Outcome::EvidenceInspected(Box::new(Read {
                page: Arc::downgrade(&page),
                key: selection,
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

    fn applies_to_inbox<T, K>(&self, response: &Read<T, K>) -> bool {
        self.inbox.chooser.path(&self.save_path) == response.file
            && self.inbox.loaded.as_ref().is_some_and(|page| {
                response.page.as_ptr() == Arc::as_ptr(page)
                    && self.checks.database_epoch() == page.epoch
                    && self.checks.path.trim() == page.path
            })
    }
}
