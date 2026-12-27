//! Independent, read-only editorial history. The sequence cut never changes a checkout.
use super::*;
mod dependents;
mod impact;
#[cfg(test)]
mod tests;
use pulse::solution::relations::{Endpoint, EntityKind};
use pulse::solution::timeline::{ReviewChange, ReviewEvent, ReviewJournal};
use widgets::{field, identifier, Lang};

#[derive(Default, Clone)]
pub(super) struct Reviews {
    path: String,
    cut: String,
    latest: bool,
    loaded: Option<Arc<ReviewPage>>,
    /// A journal has just arrived and the window has not yet shown it.
    show: bool,
}
pub(super) struct ReviewPage {
    /// Differs for every journal that was read.
    serial: u64,
    graph: evidence::ReviewGraph,
    hash: String,
    cut: u64,
    historical: Vec<ReviewEvent>,
    through: u64,
    later: Vec<impact::Later>,
}
impl ReviewPage {
    fn read(path: &Path, w: &SolutionView, cut: u64, latest: bool) -> Result<Self> {
        let bytes = std::fs::read(path)?;
        let journal: ReviewJournal = serde_json::from_slice(&bytes)?;
        let view = journal.at(&w.manifest.lab_id, &w.manifest.solution_id, cut, u64::MAX)?;
        let graph = journal.graph(w, if latest { u64::MAX } else { cut })?;
        let time = journal.impact_at_changes(
            &w.manifest.lab_id,
            &w.manifest.solution_id,
            cut,
            u64::MAX,
        )?;
        if time.changes.len() != view.subsequent.len()
            || !time
                .changes
                .iter()
                .map(|c| c.event.id.as_str())
                .eq(view.subsequent.iter().map(|c| c.event.id.as_str()))
        {
            return Err(Error("review event sequence mismatch".into()));
        }
        static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Ok(Self {
            serial: SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            through: time.through_sequence,
            graph,
            hash: digest(&bytes),
            cut,
            historical: view.historical_active.into_iter().cloned().collect(),
            later: view
                .subsequent
                .into_iter()
                .zip(time.changes)
                .map(|(impact, change)| impact::Later {
                    event: impact.event.clone(),
                    original: impact.dependents,
                    before_sequence: change.before_sequence,
                    before: change.before,
                    through: change.through,
                    added: change.added_by_through,
                    removed: change.removed_by_through,
                })
                .collect(),
        })
    }
}

impl Studio {
    pub(super) fn review_form(&mut self, ui: &mut Ui, l: Lang) {
        widgets::card(ui, l.t("Review journal", "Dziennik ocen"), |ui| {
            field(
                ui,
                l.t("Journal file", "Plik dziennika"),
                &mut self.reviews.path,
            );
            field(
                ui,
                l.t("Recorded through sequence", "Do numeru wpisu"),
                &mut self.reviews.cut,
            );
            ui.checkbox(
                &mut self.reviews.latest,
                l.t(
                    "Use latest recorded assessments in graph",
                    "Pokaż najnowsze oceny na grafie",
                ),
            );
            if self.reviews.loaded.is_some()
                && ui
                    .button(l.t("Detach journal", "Odłącz dziennik"))
                    .clicked()
            {
                self.reviews.invalidate();
                self.routes = Default::default();
            }
            if ui
                .button(l.t("Show later corrections", "Pokaż późniejsze korekty"))
                .clicked()
            {
                let path = self.reviews.path.clone();
                let cut = self.reviews.cut.clone();
                let Some(w) = self.workspace.clone() else {
                    return;
                };
                let latest = self.reviews.latest;
                self.reviews.invalidate();
                self.routes = Default::default();
                self.run(move || {
                    let cut = cut
                        .trim()
                        .parse()
                        .map_err(|_| Error("invalid review sequence".into()))?;
                    Ok(Outcome::Reviews(Box::new(ReviewPage::read(
                        Path::new(path.trim()),
                        &w,
                        cut,
                        latest,
                    )?)))
                });
            }
        });
    }
    pub(super) fn reviewed(&mut self, page: Box<ReviewPage>) {
        self.routes = Default::default();
        self.reviews.loaded = Some(Arc::from(page));
        self.settings = false;
        self.checks.shown = false;
        // Over the inbox or the drafts the person stays where Setup was opened from.
        self.reviews.show = self.board_shown();
    }
}

impl Reviews {
    pub fn invalidate(&mut self) {
        self.loaded = None;
        self.show = false;
    }
    /// True once for each journal that arrived where the research window is in front.
    pub(super) fn take_show(&mut self) -> bool {
        std::mem::take(&mut self.show)
    }
    /// Zero when no journal is attached.
    pub fn serial(&self) -> u64 {
        self.loaded.as_ref().map_or(0, |page| page.serial)
    }
    pub fn graph<'a>(&'a self, w: &'a SolutionView) -> &'a relations::RelationshipIndex {
        self.loaded
            .as_ref()
            .map_or(&w.relationships, |p| &p.graph.index)
    }
    pub(super) fn display(&self, ui: &mut Ui, l: Lang, w: &SolutionView) -> Option<Navigate> {
        let page = self.loaded.as_ref()?;
        let mut out = None;
        widgets::card(ui, l.t("Review journal", "Dziennik ocen"), |ui| {
            let g = &page.graph;
            ui.strong(format!(
                "{} #{} · {} / {}",
                l.t("Graph through entry", "Graf do wpisu"),
                g.recorded_through,
                g.active - g.unavailable.len(),
                g.active
            ));
            impact::cycles(ui, l, w, g, &mut out);
            if !g.unavailable.is_empty() {
                ui.colored_label(
                    theme::AMBER(),
                    format!(
                        "{} · {}",
                        l.t(
                            "Assessments missing exact inputs",
                            "Oceny bez zgodnych wersji wejść"
                        ),
                        g.unavailable.len()
                    ),
                );
                ui.collapsing(l.t("Missing revisions", "Brakujące wersje"), |ui| {
                    for skipped in
                        &g.unavailable[widgets::page(ui, l, "skipped", g.unavailable.len())]
                    {
                        ui.strong(&skipped.event);
                        for input in &skipped.missing[widgets::page(
                            ui,
                            l,
                            ("missing", &skipped.event),
                            skipped.missing.len(),
                        )] {
                            target(ui, l, w, input, &mut out);
                        }
                    }
                });
            }
            ui.collapsing(l.t("History and corrections", "Historia i korekty"), |ui| {
                identifier(ui, "SHA-256", &page.hash);
                ui.strong(format!(
                    "{} {} · {}",
                    l.t("Active at sequence", "Aktywne przy wpisie"),
                    page.cut,
                    page.historical.len()
                ));
                let range = widgets::page(ui, l, "prior", page.historical.len());
                for event in &page.historical[range] {
                    row(ui, l, w, event, &mut out)
                }
                ui.separator();
                ui.strong(format!(
                    "{} · {}",
                    l.t("Recorded later", "Zapisane później"),
                    page.later.len()
                ));
                let range = widgets::page(ui, l, "later", page.later.len());
                for change in &page.later[range] {
                    change.display(ui, l, w, page, &mut out);
                }
            });
        });
        out
    }
}

fn target(ui: &mut Ui, l: Lang, w: &SolutionView, e: &Endpoint, out: &mut Option<Navigate>) {
    let exact = w.relationships.endpoints(e.kind, &e.key).any(|p| p == e);
    if exact && e.kind == EntityKind::Document {
        widgets::action(ui, false, &e.key, Navigate::Document(e.key.clone()), out);
    } else {
        ui.label(&e.key);
        if !exact {
            ui.colored_label(
                theme::AMBER(),
                l.t("Revision unavailable here", "Ta wersja jest niedostępna"),
            );
        }
    }
    identifier(ui, l.t("Revision", "Wersja"), &e.revision);
}
fn row(ui: &mut Ui, l: Lang, w: &SolutionView, event: &ReviewEvent, out: &mut Option<Navigate>) {
    ui.push_id(&event.id, |ui| {
        ui.weak(format!(
            "#{} · {} · {} → {}",
            event.sequence, event.id, event.author, event.reviewer
        ));
        target(ui, l, w, &event.claim, out);
        let (name, reason, basis) = match &event.change {
            ReviewChange::Record {
                role,
                basis,
                reason,
            } => (format!("{role:?}"), reason, basis.as_slice()),
            ReviewChange::Correct {
                role,
                basis,
                reason,
                supersedes,
            } => (format!("{supersedes} → {role:?}"), reason, basis.as_slice()),
            ReviewChange::Withdraw { supersedes, reason } => (
                format!("{} · {supersedes}", l.t("Withdrawn", "Wycofano")),
                reason,
                &[][..],
            ),
        };
        ui.strong(name);
        ui.label(reason);
        ui.collapsing(l.t("Inputs and time", "Wejścia i czas"), |ui| {
            ui.monospace(format!("Unix UTC · {}", event.occurred_at));
            for e in &basis[widgets::page(ui, l, ("inputs", &event.id), basis.len())] {
                target(ui, l, w, e, out)
            }
        });
    });
}
