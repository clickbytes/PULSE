//! Exact links in the operator's last explicitly loaded local Inbox.
use super::*;
use context_view::{ResultAction, Results};

pub(super) struct Matches {
    source: String,
    selection: Selection,
    keys: Vec<InboxKey>,
}

impl Panel {
    pub(in crate::solution) fn has_editorial(&self) -> bool {
        self.loaded
            .as_ref()
            .is_some_and(|page| page.inbox.editorial_available && page.inbox.store_id.is_some())
    }

    pub(super) fn contextual_list(&mut self, ui: &mut Ui, l: Lang, page: &Mounted) {
        let (Some(matches), Some(store), Some(projection)) = (
            &self.matches,
            &page.inbox.store_id,
            &page.snapshot.editorial,
        ) else {
            self.matches = None;
            return;
        };
        let results = Results {
            source: &matches.source,
            selection: matches.selection,
            store_id: store,
            recorded_through: projection.recorded_through,
            keys: &matches.keys,
        };
        match context_view::show(ui, l, results, &page.inbox) {
            Some(ResultAction::Back) => self.open(),
            Some(ResultAction::Inspect(key)) => self.selected = Some(key),
            None => {}
        }
    }
}

impl Studio {
    pub(in crate::solution) fn inspect_links(
        &mut self,
        w: &SolutionView,
        l: Lang,
        selection: Selection,
        experiment: Option<&str>,
    ) -> Result<()> {
        let invalid = || {
            Error(
                l.t(
                    "Reload the inbox and check the selection.",
                    "Wczytaj ponownie sprawy i sprawdź wybór.",
                )
                .into(),
            )
        };
        let page = self
            .inbox
            .loaded
            .as_ref()
            .filter(|p| {
                p.epoch == self.checks.database_epoch() && p.path == self.checks.path.trim()
            })
            .ok_or_else(invalid)?;
        let current = &self.nav.current;
        let sample;
        let (source, selector) = match selection {
            Selection::Claim => {
                if let Some(id) = experiment {
                    let claim = &w
                        .view
                        .experiments
                        .get(id)
                        .ok_or_else(invalid)?
                        .evaluation
                        .claim;
                    (
                        format!("{} · {}@{}", id, claim.alias, claim.revision),
                        EditorialSelection::Experiment(id),
                    )
                } else {
                    let key = current.document.as_deref().ok_or_else(invalid)?;
                    (key.to_owned(), EditorialSelection::Document(key))
                }
            }
            Selection::Sample => {
                sample = pins::target(w, current, l).ok_or_else(invalid)??;
                let label = if let Some(e) = &current.experiment {
                    format!("{} · {} · {}", e.id, e.view, sample.sample())
                } else {
                    format!("{} · {}", sample.document(), sample.sample())
                };
                (label, EditorialSelection::Sample(&sample))
            }
        };
        let keys = page.inbox.editorial_for(&page.snapshot, w, selector)?;
        self.inbox.open();
        self.inbox.matches = Some(Matches {
            selection,
            source,
            keys,
        });
        Ok(())
    }
}
