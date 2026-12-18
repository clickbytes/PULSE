//! An explicit, local review point is separate from the file visit.
use super::*;
use pulse::verification::editorial::{
    challenges::{ChallengeStatus, EditorialCut},
    EditorialChange, EditorialEvent, EditorialProjection,
};

#[derive(Default)]
pub(super) struct Controls {
    shown: bool,
    confirm: bool,
}

#[derive(Default)]
pub(super) struct Report {
    after: Option<u64>,
    error: Option<String>,
    changed: Vec<Row>,
    totals: ChallengeTotals,
}

#[derive(Clone, Copy, Default)]
pub(in crate::solution) struct ChallengeTotals {
    pub new: usize,
    pub updated: usize,
    pub removed: usize,
    pub transient: usize,
    pub unchanged: usize,
}

impl ChallengeTotals {
    fn count(&mut self, status: ChallengeStatus) {
        *match status {
            ChallengeStatus::New => &mut self.new,
            ChallengeStatus::Updated => &mut self.updated,
            ChallengeStatus::Removed => &mut self.removed,
            ChallengeStatus::Transient => &mut self.transient,
            ChallengeStatus::Unchanged => &mut self.unchanged,
        } += 1;
    }

    pub(in crate::solution) fn changed(self) -> usize {
        self.new + self.updated + self.removed + self.transient
    }
}

#[derive(Clone, Copy)]
pub(in crate::solution) enum ChallengeSummary<'a> {
    Unavailable,
    NoReviewPoint {
        through: u64,
    },
    Failed {
        through: u64,
        after: u64,
        reason: &'a str,
    },
    Compared {
        through: u64,
        after: u64,
        totals: ChallengeTotals,
    },
}

impl ChallengeSummary<'_> {
    pub(in crate::solution) fn can_open(self) -> bool {
        !matches!(self, Self::Unavailable)
    }
}

impl super::Panel {
    pub(in crate::solution) fn challenge_summary(&self) -> Option<ChallengeSummary<'_>> {
        let page = self.loaded.as_ref()?;
        let Some(history) = page
            .snapshot
            .editorial
            .as_ref()
            .filter(|h| h.store_id.is_some())
        else {
            return Some(ChallengeSummary::Unavailable);
        };
        let through = history.recorded_through;
        let Some(after) = page.report.after else {
            return Some(ChallengeSummary::NoReviewPoint { through });
        };
        Some(match &page.report.error {
            Some(reason) => ChallengeSummary::Failed {
                through,
                after,
                reason,
            },
            None => ChallengeSummary::Compared {
                through,
                after,
                totals: page.report.totals,
            },
        })
    }

    pub(in crate::solution) fn open_challenges(&mut self) {
        if self
            .challenge_summary()
            .is_some_and(ChallengeSummary::can_open)
        {
            self.open();
            self.challenges.shown = true;
            self.challenges.confirm = false;
        }
    }
}

struct Row {
    status: ChallengeStatus,
    root: u64,
    previous: Option<u64>,
    activation: Option<u64>,
    head: u64,
}

fn same(a: &EditorialCut, b: &EditorialCut) -> bool {
    a.scope() == b.scope() && a.store_id() == b.store_id()
}

impl Report {
    pub fn from_snapshot(
        records: &InboxSnapshot,
        points: &[SavedEntry<EditorialCut>],
    ) -> Result<Self> {
        let Some(projection) = &records.editorial else {
            return Ok(Self::default());
        };
        if projection.store_id.is_none() {
            return Ok(Self::default());
        }
        let mut report = Self::default();
        if let Some(point) = points.iter().filter_map(SavedEntry::known).find(|p| {
            p.scope() == &projection.scope && Some(p.store_id()) == projection.store_id.as_deref()
        }) {
            report.after = Some(point.through());
            match projection.challenge_changes(point) {
                Err(e) => report.error = Some(e.0),
                Ok(changes) => {
                    let links: std::collections::BTreeMap<_, _> = projection
                        .events
                        .iter()
                        .filter(|e| matches!(&e.change, EditorialChange::Link { .. }))
                        .map(|e| (e.link.as_str(), e.sequence))
                        .collect();
                    for c in changes.rows.into_iter().rev() {
                        report.totals.count(c.status);
                        if c.status == ChallengeStatus::Unchanged {
                            continue;
                        }
                        let root = *links
                            .get(c.link)
                            .ok_or_else(|| Error("missing challenge root".into()))?;
                        report.changed.push(Row {
                            status: c.status,
                            root,
                            previous: c.previous_head.map(|e| e.sequence),
                            activation: c.became_challenge.map(|e| e.sequence),
                            head: c.current_head.sequence,
                        });
                    }
                }
            }
        }
        Ok(report)
    }
}

fn caption(l: Lang, status: ChallengeStatus) -> &'static str {
    match status {
        ChallengeStatus::New => l.t("New challenge", "Nowe zakwestionowanie"),
        ChallengeStatus::Updated => l.t("Updated challenge", "Zmienione zakwestionowanie"),
        ChallengeStatus::Removed => l.t("No longer challenging", "Już nie podważa"),
        ChallengeStatus::Transient => l.t(
            "Raised and removed between reviews",
            "Dodano i zakończono w tym okresie",
        ),
        ChallengeStatus::Unchanged => l.t("Unchanged", "Bez zmian"),
    }
}

fn event(ui: &mut Ui, l: Lang, e: &EditorialEvent, label: &str) {
    let role = match &e.change {
        EditorialChange::Link { role, .. } | EditorialChange::Correct { role, .. } => {
            editorial::caption(l, *role)
        }
        EditorialChange::Withdraw { .. } => l.t("Withdrawn", "Wycofano"),
    };
    ui.strong(format!("{label} · #{} · {role}", e.sequence));
    ui.label(format!("{} · {}", e.editor, e.reason));
    widgets::identifier(ui, l.t("Decision", "Decyzja"), &e.id);
}

enum Action {
    Save,
    Source(Navigate),
    Compare(String),
    Inspect(wording::Selection),
    Row(InboxKey),
}

impl Row {
    fn show(
        &self,
        ui: &mut Ui,
        l: Lang,
        page: &Mounted,
        history: &EditorialProjection,
        w: &SolutionView,
        context: &wording::Context<'_>,
    ) -> Option<Action> {
        // Positions refer only to this mounted, contiguous, validated projection.
        let at = |n: u64| &history.events[n as usize - 1];
        let head = at(self.head);
        let EditorialChange::Link { claim, finding, .. } = &at(self.root).change else {
            return None;
        };
        let task = page.task(&finding.task)?;
        let caption = format!(
            "#{} · {} · {}",
            self.head,
            caption(l, self.status),
            task.target.sample()
        );
        ui.push_id(&head.id, |ui| {
            if !widgets::disclosure(ui, "challenge", &caption) {
                return None;
            }
            editorial::claim(ui, l, claim);
            if context.compare(ui,l,&head.link){return Some(Action::Compare(head.link.clone()));}
            if let Some(next) = context.reviews.dependents(ui,l,w,claim) {
                return Some(Action::Source(next));
            }
            if let Some(previous) = self.previous {
                event(ui, l, at(previous), l.t("At review", "W chwili przeglądu"));
            }
            let activation = self.activation.filter(|n| *n != self.head && Some(*n) != self.previous);
            if let Some(n) = activation {
                event(ui, l, at(n), l.t("Challenge recorded", "Zakwestionowano"));
            }
            event(ui, l, head, l.t("Latest decision", "Ostatnia decyzja"));
            ui.weak(l.t(
                "This role applies to the captured claim. Wider effects require a separate assessment.",
                "Ocena dotyczy zapisanej tezy. Dalsze skutki wymagają osobnej oceny.",
            ));
            let exact = page.inbox.row(&InboxKey::Check(finding.task.clone()))
                .is_some_and(|r| r.source == SourceAvailability::Exact);
            if exact {
                if let Some(exp) = task.target.experiment() {
                    coverage(ui, l, w, &exp.selection.experiment);
                }
            }
            if let Some(next) = detail::evidence(ui, l, task, &finding.attempt, exact) {
                return Some(Action::Source(next));
            }
            if let Some(selection) = context.inspect(ui, l, task, &finding.attempt) {
                return Some(Action::Inspect(selection));
            }
            let key = InboxKey::Editorial(head.link.clone());
            let button = l.t("Show active decision", "Pokaż aktywną decyzję");
            if page.inbox.row(&key).is_some() && reveal_focus(ui.button(button)).clicked() {
                return Some(Action::Row(key));
            }
            None
        }).inner
    }
}

fn coverage(ui: &mut Ui, l: Lang, w: &SolutionView, id: &str) {
    let Some(source) = w.view.experiments.get(id) else {
        return;
    };
    ui.weak(l.t("Coverage of this dataset", "Pokrycie tego zbioru danych"));
    let views = &source.evaluation.views;
    let range = widgets::page(ui, l, "challenge-coverage", views.len());
    for (name, view) in views.iter().skip(range.start).take(range.len()) {
        let c = &view.coverage;
        let count = match (c.grid_points_in_view, c.grid_points_declared) {
            (Some(n), Some(total)) => format!("{n} / {total}"),
            _ => c.samples.to_string(),
        };
        ui.label(format!("{name} · {count}"));
    }
}

impl Controls {
    pub(super) fn shown(&self) -> bool {
        self.shown
    }

    fn show(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        page: &Mounted,
        w: &SolutionView,
        context: &wording::Context<'_>,
    ) -> Option<Action> {
        let report = &page.report;
        let history = page.snapshot.editorial.as_ref()?;
        let store_id = history.store_id.as_deref()?;
        let title = l.t("Review challenges", "Przegląd zakwestionowanych tez");
        let label = if report.after.is_some() && report.error.is_none() {
            format!("{title} · {}", report.changed.len())
        } else {
            title.to_owned()
        };
        if reveal_focus(ui.selectable_label(self.shown, label)).clicked() {
            self.shown = !self.shown;
            self.confirm = false;
        }
        if !self.shown {
            return None;
        }
        let mut out = None;
        widgets::card(
            ui,
            l.t("Local editorial history", "Lokalna historia ocen"),
            |ui| {
                widgets::identifier(ui, l.t("Store", "Baza"), store_id);
                ui.label(format!(
                    "{} / {} · {} #{}",
                    history.scope.lab,
                    history.scope.solution,
                    l.t("Loaded through", "Wczytano do"),
                    history.recorded_through
                ));
                if let Some(error) = &report.error {
                    ui.colored_label(theme::AMBER(), error);
                } else if let Some(after) = report.after {
                    ui.label(format!(
                        "{} #{after} · {} {}",
                        l.t("Since review", "Od przeglądu"),
                        l.t("Unchanged", "Bez zmian"),
                        report.totals.unchanged
                    ));
                    for index in widgets::page(
                        ui,
                        l,
                        (
                            "challenges",
                            store_id,
                            &history.scope.lab,
                            &history.scope.solution,
                            history.recorded_through,
                            after,
                        ),
                        report.changed.len(),
                    ) {
                        if let Some(cmd) =
                            report.changed[index].show(ui, l, page, history, w, context)
                        {
                            out = Some(cmd);
                        }
                    }
                } else {
                    ui.label(l.t(
                        "Set a review point to compare later decisions in this store.",
                        "Ustaw punkt przeglądu, aby porównać późniejsze decyzje w tej bazie.",
                    ));
                }
                if self.confirm {
                    ui.label(l.t("Replace the review point for this store and solution with the loaded sequence?","Zastąpić punkt przeglądu dla tej bazy i rozwiązania numerem wczytanej decyzji?"));
                    ui.horizontal_wrapped(|ui| {
                        if reveal_focus(ui.button(format!(
                            "{} · #{}",
                            l.t("Confirm review point", "Potwierdź punkt przeglądu"),
                            history.recorded_through
                        )))
                        .clicked()
                        {
                            out = Some(Action::Save);
                        }
                        if reveal_focus(ui.button(l.t("Cancel", "Anuluj"))).clicked() {
                            self.confirm = false;
                        }
                    });
                } else if (report.after != Some(history.recorded_through) || report.error.is_some())
                    && reveal_focus(ui.button(l.t("Set review point", "Ustaw punkt przeglądu")))
                        .clicked()
                {
                    self.confirm = true;
                }
            },
        );
        out
    }
}

pub(in crate::solution) struct ReviewPoint {
    page: Arc<Mounted>,
    cut: EditorialCut,
}

impl Studio {
    pub(in crate::solution) fn review_point_ready(&mut self, point: ReviewPoint) {
        if !self
            .inbox
            .loaded
            .as_ref()
            .is_some_and(|p| Arc::ptr_eq(p, &point.page))
            || self.checks.database_epoch() != point.page.epoch
            || self.checks.path.trim() != point.page.path
        {
            self.error("Inbox changed. Reload it before setting a review point.");
            return;
        }
        let Some(w) = self.workspace.clone() else {
            return;
        };
        self.prefs
            .editorial_points
            .retain(|p| p.known().is_none_or(|old| !same(old, &point.cut)));
        self.prefs
            .editorial_points
            .push(SavedEntry::Known(point.cut));
        self.inbox.challenges.confirm = false;
        self.load_inbox(&w, None);
    }

    pub(super) fn challenge_controls(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        page: &Arc<Mounted>,
        w: &Arc<SolutionView>,
    ) -> bool {
        let action = ui
            .add_enabled_ui(self.pending.is_none(), |ui| {
                self.inbox.challenges.show(
                    ui,
                    l,
                    page,
                    w,
                    &wording::Context {
                        reviews: &self.reviews,
                        comparison: self.inbox.comparison.as_deref(),
                        inspected: self.inbox.inspected.as_deref(),
                        file: self.inbox.chooser.path(&self.save_path),
                        ready: self.pending.is_none(),
                    },
                )
            })
            .inner;
        match action {
            Some(Action::Save) => {
                let page = page.clone();
                self.run(move || {
                    let projection = page
                        .snapshot
                        .editorial
                        .as_ref()
                        .ok_or_else(|| Error("missing editorial history".into()))?;
                    let cut = EditorialCut::from_projection(projection)?;
                    Ok(Outcome::ReviewPoint(Box::new(ReviewPoint { page, cut })))
                });
            }
            Some(Action::Inspect(selection)) => self.inspect_retained(page, selection),
            Some(Action::Compare(link)) => self.compare_claim(w, page, link),
            Some(Action::Source(next)) => self.open_inbox_sample(w, next),
            Some(Action::Row(key)) => self.inbox.selected = Some(key),
            None => return self.inbox.challenges.shown,
        }
        true
    }
}
