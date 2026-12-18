//! Explicit local read. A row is revalidated against the current store before entering its desk.
use super::*;
use pulse::verification::{
    inbox::{project::*, HandoffPhase, InboxSnapshot},
    paths, VerificationStore,
};
use widgets::{reveal_focus, Lang};
mod challenges;
pub(super) use challenges::ReviewPoint;
mod detail;
mod list;
mod wording;
mod wording_view;
pub(super) use wording::ComparedClaim;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Panel {
    pub shown: bool,
    pub requested: bool,
    pub focus: Option<InboxKey>,
    loaded: Option<Arc<Mounted>>,
    selected: Option<InboxKey>,
    challenges: challenges::Controls,
    comparison: Option<Box<ComparedClaim>>,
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
    focus: Option<InboxKey>,
}
impl Panel {
    pub fn review_counts(&self) -> Option<[usize; 3]> {
        let mounted = self.loaded.as_ref()?;
        let mut totals = [0; 3];
        for g in &mounted.inbox.groups {
            totals[0] += g.counts.decisions;
            totals[1] += g.counts.work;
            totals[2] += g.counts.blocked;
        }
        Some(totals)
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
    pub fn open(&mut self) {
        self.shown = true;
        self.selected = None;
        self.focus = None;
    }
    pub fn close(&mut self) {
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
        self.inbox.requested = false;
        if self.pending.is_some() || self.replay.is_some() {
            return;
        }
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
            if let Some(key) = &focus {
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
        if let Some(key) = focus {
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
        if let Some(key) = self.inbox.selected.clone() {
            if reveal_focus(ui.button(l.t("Back to inbox", "Wróć do spraw"))).clicked() {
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
                    file: self.save_path.trim(),
                    ready: self.pending.is_none(),
                },
                w,
            );
            match command {
                Some(detail::Command::Review) => self.load_inbox(w, Some(key)),
                Some(detail::Command::Compare(link)) => self.compare_claim(w, &page, link),
                Some(detail::Command::Source(next)) => self.open_inbox_sample(w, next),
                None => {}
            }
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
}
