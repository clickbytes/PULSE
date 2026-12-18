//! Explicit local read. A row is revalidated against the current store before entering its desk.
use super::*;
use pulse::verification::{
    inbox::{project::*, HandoffPhase, InboxSnapshot},
    paths, VerificationStore,
};
use widgets::{reveal_focus, Lang};
mod challenges;
mod chooser;
mod context;
mod context_view;
pub(super) use challenges::{ChallengeSummary, ReviewPoint};
pub(super) use context_view::{actions, Selection};
mod detail;
mod list;
mod retained_view;
mod wording;
mod wording_view;
pub(super) use wording::{ComparedClaim, Inspected};
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Panel {
    pub shown: bool,
    pub requested: bool,
    pub focus: Option<InboxKey>,
    loaded: Option<Arc<Mounted>>,
    selected: Option<InboxKey>,
    draft_requested: bool,
    chooser: chooser::Chooser,
    matches: Option<context::Matches>,
    challenges: challenges::Controls,
    comparison: Option<Box<ComparedClaim>>,
    inspected: Option<Box<Inspected>>,
}
struct Mounted {
    epoch: u64,
    path: String,
    inbox: Inbox,
    snapshot: InboxSnapshot,
    report: challenges::Report,
}
pub(super) struct Response {
    mounted: Mounted,
    focus: Option<Destination>,
}

enum Destination {
    Review(InboxKey),
    Draft(InboxKey),
}

impl Destination {
    fn key(&self) -> &InboxKey {
        match self {
            Self::Review(key) | Self::Draft(key) => key,
        }
    }
}
impl Panel {
    pub fn review_counts(&self) -> Option<[usize; 3]> {
        let mounted = self.loaded.as_ref()?;
        let counts = &mounted.inbox.counts;
        Some([counts.decisions, counts.work, counts.blocked])
    }

    pub fn detail_open(&self) -> bool {
        self.selected.is_some()
    }
    pub fn available(&self) -> bool {
        self.loaded.is_some()
    }
    pub fn reset_if_changed(&mut self, epoch: u64) {
        if self.loaded.as_ref().is_some_and(|p| p.epoch != epoch) {
            *self = Self::default();
        }
    }
    // Only one worker can be pending. Leaving a detail consumes its intent,
    // even if the same item is selected again before the worker returns.
    pub fn cancel_attachment(&mut self) {
        self.draft_requested = false;
    }
    pub fn open(&mut self) {
        self.cancel_attachment();
        self.shown = true;
        self.matches = None;
        self.selected = None;
        self.focus = None;
    }
    pub fn close(&mut self) {
        self.cancel_attachment();
        self.shown = false;
        self.focus = None;
    }
    pub fn check(&self) -> Option<&str> {
        match &self.focus {
            Some(InboxKey::Check(id)) => Some(id),
            _ => None,
        }
    }
    pub fn handoff(&self) -> Option<&str> {
        match &self.focus {
            Some(InboxKey::Handoff(id)) => Some(id),
            _ => None,
        }
    }
    pub fn editorial(&self) -> Option<&str> {
        match &self.focus {
            Some(InboxKey::Editorial(id)) => Some(id),
            _ => None,
        }
    }
}
impl Studio {
    pub(super) fn load_inbox(&mut self, w: &Arc<SolutionView>, focus: Option<InboxKey>) {
        self.read_inbox(w, focus.map(Destination::Review));
    }

    fn read_inbox(&mut self, w: &Arc<SolutionView>, focus: Option<Destination>) {
        self.inbox.requested = false;
        if self.pending.is_some() || self.replay.is_some() {
            return;
        }
        self.inbox.draft_requested = matches!(focus, Some(Destination::Draft(_)));
        let old = self.inbox.loaded.clone();
        let points = self.prefs.editorial_points.clone();
        let epoch = self.checks.database_epoch();
        let path = self.checks.path.trim().to_owned();
        let origin = self.opened_from.clone();
        let snapshot = w.clone();
        self.run(move || {
            let file =
                paths::database_path(Path::new(&path), &snapshot.mapping, &origin.protected())?;
            let store = VerificationStore::open_read_only(&file)?;
            let records = store
                .inbox_snapshot(&snapshot)
                .map_err(|e| Error(e.to_string()))?;
            let inbox = Inbox::project(&snapshot, &records)?;
            if let Some(key) = focus.as_ref().map(Destination::key) {
                let stale = || Error("Inbox item changed. Reload the inbox before review.".into());
                let prior = old
                    .as_ref()
                    .filter(|old| {
                        old.epoch == epoch
                            && old.path == path
                            && old.inbox.store_id.is_some()
                            && old.inbox.store_id == inbox.store_id
                    })
                    .ok_or_else(stale)?;
                let a = prior.inbox.row(key).ok_or_else(stale)?;
                let b = inbox.row(key).ok_or_else(stale)?;
                if a.item != b.item
                    || a.status != b.status
                    || a.source != b.source
                    || a.reason != b.reason
                    || inbox.record(&records, key).is_none()
                {
                    return Err(stale());
                }
            }
            Ok(Outcome::Inbox(Box::new(Response {
                mounted: Mounted {
                    epoch,
                    path,
                    inbox,
                    report: challenges::Report::from_snapshot(&records, &points)?,
                    snapshot: records,
                },
                focus,
            })))
        });
    }
    pub(super) fn inbox_loaded(&mut self, response: Response) {
        let Response { mounted, focus } = response;
        if mounted.epoch != self.checks.database_epoch() || mounted.path != self.checks.path.trim()
        {
            return;
        }
        let Some(w) = self.workspace.clone() else {
            return;
        };
        if mounted.inbox.scope != pulse::verification::editorial::EditorialScope::from_workspace(&w)
        {
            return;
        }
        if let Some(Destination::Draft(key)) = &focus {
            if std::mem::take(&mut self.inbox.draft_requested)
                && self.inbox.shown
                && self.active
                && !self.startup.shown
                && self.wizard.is_none()
                && !self.settings
                && !self.drafts.shown
                && self.inbox.selected.as_ref() == Some(key)
            {
                if let Err(error) = self.use_finding(&w, &mounted, key) {
                    self.error(error);
                }
            }
            return;
        }
        if let Some(Destination::Review(key)) = focus {
            let prior = self.inbox.loaded.clone();
            let epoch = mounted.epoch;
            let path = mounted.path;
            let snapshot = mounted.snapshot;
            self.loaded_store(path.clone(), snapshot.tasks, snapshot.store_id);
            self.desk = exchange::Desk::loaded(&w, epoch, &path, snapshot.exchange);
            if let Some(page) = snapshot.editorial {
                self.editorial = editorial::Editor::latest(epoch, page);
            }
            self.inbox = Panel {
                focus: Some(key),
                loaded: prior,
                ..Default::default()
            };
            self.checks.shown = true;
        } else {
            self.inbox = Panel {
                shown: true,
                loaded: Some(Arc::new(mounted)),
                ..Default::default()
            };
            self.checks.shown = false;
        }
        self.settings = false;
    }

    pub(super) fn inbox_view(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        let Some(page) = self.inbox.loaded.clone() else {
            self.inbox.close();
            return;
        };
        let mut refresh = false;
        ui.horizontal_wrapped(|ui| {
            ui.strong(l.t("Research inbox", "Sprawy badawcze"));
            refresh = reveal_focus(ui.add_enabled(
                self.pending.is_none(),
                egui::Button::new(l.t("Reload inbox", "Wczytaj ponownie")),
            ))
            .clicked();
        });
        ui.weak(l.t(
            "Local snapshot · reload to see other operators’ changes",
            "Lokalny zapis · wczytaj ponownie, aby zobaczyć zmiany innych osób",
        ));
        if refresh {
            self.load_inbox(w, None);
            return;
        }
        if self.inbox.detail_open() || self.inbox.challenges.shown() {
            self.choose_inbox_archive(ui, l);
        }
        if let Some(key) = self.inbox.selected.clone() {
            let back = if self.inbox.matches.is_some() {
                l.t("Back to links", "Wróć do powiązań")
            } else {
                l.t("Back to inbox", "Wróć do spraw")
            };
            if reveal_focus(ui.button(back)).clicked() {
                self.inbox.cancel_attachment();
                self.inbox.selected = None;
                return;
            }
            let command = detail::show(
                ui,
                l,
                &page,
                &key,
                &wording::Context {
                    reviews: &self.reviews,
                    comparison: self.inbox.comparison.as_deref(),
                    inspected: self.inbox.inspected.as_deref(),
                    file: self.inbox.chooser.path(&self.save_path),
                    ready: self.pending.is_none(),
                },
                w,
            );
            match command {
                Some(detail::Command::Review) => self.load_inbox(w, Some(key)),
                Some(detail::Command::Draft) => self.read_inbox(w, Some(Destination::Draft(key))),
                Some(detail::Command::Inspect(task)) => self.inspect_retained(&page, task),
                Some(detail::Command::Compare(link)) => self.compare_claim(w, &page, link),
                Some(detail::Command::Source(next)) => self.open_inbox_sample(w, next),
                None => {}
            }
        } else if self.inbox.matches.is_some() {
            self.inbox.contextual_list(ui, l, &page);
        } else if !self.challenge_controls(ui, l, &page, w) {
            self.inbox.selected = list::show(ui, l, w, &self.nav.current.node, &page.inbox);
        }
    }
    fn open_inbox_sample(&mut self, w: &SolutionView, next: Navigate) {
        match self.nav.apply(w, next) {
            Ok(()) => {
                self.inbox.close();
                self.checks.shown = false;
                self.drawer = false;
            }
            Err(err) => self.error(err),
        }
    }

    fn use_finding(&mut self, w: &SolutionView, page: &Mounted, key: &InboxKey) -> Result<()> {
        let invalid = || Error("Draft requires an exact accepted finding".into());
        let row = page
            .inbox
            .row(key)
            .filter(|row| can_draft(row))
            .ok_or_else(invalid)?;
        let Some(InboxRecord::Check(task, _)) = page.inbox.record(&page.snapshot, &row.key) else {
            return Err(invalid());
        };
        if !task.target.matches_workspace(w) {
            return Err(invalid());
        }
        self.draft_from_finding(w, &task.target)
    }
}

fn can_draft(row: &InboxRow) -> bool {
    row.source == SourceAvailability::Exact
        && matches!(
            row.item,
            InboxItem::Check {
                phase: CheckPhase::Assessed(pulse::verification::Decision::Accept),
                ..
            }
        )
}
