//! Durable pointers into a live workspace. Preferences carry only navigation and source identities.
use super::page_sections::section;
use super::workbench::ClaimKey;
use super::*;
use crate::icons::Icon;
use crate::solution::look::{
    self,
    columns::{columns, Width},
};
use pulse::command::{ExperimentFocus, Location};

#[cfg(test)]
mod tests;

/// How many of the pages last opened are kept for one lab.
const RECENT: usize = 8;

/// The pages the Start page offers to open.
pub(super) struct StartPages {
    /// Where "Continue where you left off" leads.
    pub(super) target: Option<Page>,
    /// The pages last opened that are still there, the newest first.
    pub(super) recent: Vec<Page>,
    /// The pages that stand in tabs.
    pub(super) open: Vec<Page>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::solution) struct SavedResume {
    nav: Location,
    page: Option<Page>,
    selection: Option<TreeTarget>,
    run: Option<lineage::HistoryTarget>,
    tree: Option<explorer::SavedTree>,
    pins: Vec<SourcePin>,
    #[serde(default)]
    comparison: Option<comparison::RetainedComparison>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum SourcePin {
    File {
        repo: String,
        path: String,
        revision: String,
        hash: String,
    },
    Manifest(String),
}

fn file_pin(w: &SolutionView, repo: &str, path: &str) -> Option<SourcePin> {
    let version = w.receipt.versions.get(repo)?;
    Some(SourcePin::File {
        repo: repo.into(),
        path: path.into(),
        revision: version.revision.clone(),
        hash: version.files.get(path)?.hash.clone(),
    })
}

fn experiment_pins(w: &SolutionView, id: &str, pins: &mut Vec<SourcePin>) -> Option<()> {
    let exp = w.view.experiments.get(id)?;
    pins.push(file_pin(w, &exp.repo, &exp.manifest.path)?);
    pins.push(file_pin(w, &exp.repo, &exp.dataset.path)?);
    Some(())
}

fn location_pins(w: &SolutionView, loc: &Location, pins: &mut Vec<SourcePin>) -> Option<()> {
    if let Some(key) = &loc.document {
        let doc = w.view.documents.get(key)?;
        pins.push(file_pin(w, &doc.repo, &doc.path)?);
        if let Some((repo, path)) = doc.measurement.as_deref().and_then(|id| id.split_once('/')) {
            pins.push(file_pin(w, repo, path)?);
        }
    }
    if let Some(exp) = &loc.experiment {
        experiment_pins(w, &exp.id, pins)?;
    }
    Some(())
}

fn target_pins(w: &SolutionView, target: &TreeTarget, pins: &mut Vec<SourcePin>) -> Option<()> {
    use TreeTarget::*;
    match target {
        Lab => {}
        Study(node) | Group(node, _) => {
            w.manifest.nodes.iter().find(|item| item.id == *node)?;
        }
        Binding(..) | Directory(..) => {
            explorer::open_page(w, target)?;
            pins.push(SourcePin::Manifest(w.receipt.manifest_hash.clone()));
        }
        Question(_) | Experiment(_) => {
            let (_, repo, path) = explorer::source(w, target)?;
            if let Some(pin) = file_pin(w, repo, path) {
                pins.push(pin);
            }
            pins.push(SourcePin::Manifest(w.receipt.manifest_hash.clone()));
        }
        DeclaredData(_, id) => {
            let (_, repo, path) = explorer::source(w, target)?;
            let data = w.view.declared_data.get(id)?;
            pins.push(file_pin(w, repo, &data.descriptor_path)?);
            if path != data.descriptor_path {
                if let Some(pin) = file_pin(w, repo, path) {
                    pins.push(pin);
                }
            }
        }
        Dataset(id) | View(id, _) if w.view.experiments.contains_key(id) => {
            experiment_pins(w, id, pins)?;
        }
        Claim(key) | Finding(key, _) | Run(key, _) => {
            key.resolve(w)?;
            experiment_pins(w, &key.experiment, pins)?;
            let (_, repo, path) = explorer::source(w, target)?;
            pins.push(file_pin(w, repo, path)?);
        }
        _ => {
            let (_, repo, path) = explorer::source(w, target)?;
            pins.push(file_pin(w, repo, path)?);
        }
    }
    Some(())
}

/// The claim of the same name in the newly read lab; its rule file may hold new bytes.
fn reread_claim(key: &ClaimKey, new: &SolutionView) -> Option<ClaimKey> {
    let found = ClaimKey::new(new.view.experiments.get(&key.experiment)?);
    (found.node == key.node && found.label() == key.label()).then_some(found)
}

fn reread_run(run: &lineage::HistoryTarget, new: &SolutionView) -> Option<lineage::HistoryTarget> {
    lineage::experiment_runs(new.view.experiments.get(&run.experiment)?)
        .find(|(found, _)| found.id == run.run)
        .map(|(_, target)| target)
}

fn has_finding(key: &ClaimKey, finding: &str, new: &SolutionView) -> Option<()> {
    lineage::experiment_runs(key.resolve(new)?)
        .any(|(run, _)| run.finding == finding)
        .then_some(())
}

/// The location in the newly read lab; none when the thing it names is gone. A point that left
/// the measurements of a record still there is dropped from it.
fn reread_location(location: &Location, new: &SolutionView) -> Option<Location> {
    let mut found = location.clone();
    if let Some(key) = &location.document {
        let document = new.view.documents.get(key)?;
        found.node.clone_from(&document.node);
        let series = document
            .measurement
            .as_ref()
            .and_then(|id| new.view.series.get(id));
        found.sample = found
            .sample
            .take()
            .filter(|sample| series.is_some_and(|s| s.samples.contains_key(sample)));
    }
    new.manifest.nodes.iter().find(|n| n.id == found.node)?;
    if let Some(focus) = &mut found.experiment {
        let exp = new.view.experiments.get(&focus.id)?;
        let sample = focus.sample.as_deref().filter(|sample| !sample.is_empty());
        if !focus.view.is_empty() || sample.is_some() {
            let view = if focus.view.is_empty() {
                None
            } else {
                Some(exp.evaluation.views.get(&focus.view)?)
            };
            if let Some(sample) = sample {
                exp.evaluation.samples.get(sample)?;
                // The point may stand at another place in the new data.
                if focus.rank.is_some() {
                    focus.rank =
                        view.and_then(|view| view.ids.iter().position(|id| id.as_str() == sample));
                }
            }
        }
    }
    Some(found)
}

/// The page as it names the same thing in the newly read lab; none when that thing is gone.
/// Changed bytes alone close nothing, except the tab of a file, which shows those bytes.
pub(super) fn reread_page(page: &Page, old: &SolutionView, new: &SolutionView) -> Option<Page> {
    Some(match page {
        Page::Claim(key) => Page::Claim(reread_claim(key, new)?),
        Page::ClaimCompare(key) => Page::ClaimCompare(reread_claim(key, new)?),
        Page::ClaimImpact(key) => Page::ClaimImpact(reread_claim(key, new)?),
        Page::Finding(key, finding) => {
            let key = reread_claim(key, new)?;
            has_finding(&key, finding, new)?;
            Page::Finding(key, finding.clone())
        }
        Page::Review(key) => {
            // Task, attempt and finding are in the check database; the files tell the point.
            new.manifest.nodes.iter().find(|n| n.id == key.node)?;
            let scope = new.manifest.scope(&key.node);
            let computed = new.view.experiments.values().any(|exp| {
                scope.contains(&exp.node) && exp.evaluation.samples.contains_key(&key.sample)
            });
            let measured = new.view.documents.values().any(|document| {
                scope.contains(&document.node)
                    && document
                        .measurement
                        .as_ref()
                        .and_then(|id| new.view.series.get(id))
                        .is_some_and(|series| series.samples.contains_key(&key.sample))
            });
            (computed || measured).then(|| page.clone())?
        }
        Page::Run(key, run) => Page::Run(reread_claim(key, new)?, reread_run(run, new)?),
        Page::Sample(location, run) => {
            let claim = ClaimKey::new(old.view.experiments.get(&run.experiment)?);
            reread_claim(&claim, new)?;
            Page::Sample(reread_location(location, new)?, reread_run(run, new)?)
        }
        Page::Explorer(target, location) => {
            if matches!(target, TreeTarget::File(..)) && explorer::lost_pin(old, new, target) {
                return None;
            }
            let target = match target {
                TreeTarget::Claim(key) => TreeTarget::Claim(reread_claim(key, new)?),
                TreeTarget::Run(key, run) => {
                    TreeTarget::Run(reread_claim(key, new)?, reread_run(run, new)?)
                }
                TreeTarget::Finding(key, finding) => {
                    TreeTarget::Finding(reread_claim(key, new)?, finding.clone())
                }
                other => other.clone(),
            };
            explorer::open_page(new, &target)?;
            Page::Explorer(target, reread_location(location, new)?)
        }
        // A comparison was made from the old read.
        Page::Workspace(PageKind::Compare, _) => return None,
        Page::Workspace(kind, location) => {
            let mut location = location.clone();
            // The Start tab always stays; it belongs to the lab's entry.
            if *kind == PageKind::Start {
                location.node.clone_from(&new.manifest.entry);
            }
            Page::Workspace(*kind, reread_location(&location, new)?)
        }
    })
}

impl SavedResume {
    fn capture(w: &SolutionView, nav: &Navigation, workbench: &Workbench) -> Option<Self> {
        let page = workbench.segment.page().cloned();
        if page
            .as_ref()
            .is_some_and(|page| page.kind() == PageKind::Start)
        {
            return None;
        }
        let selection = workbench.segment.selection().cloned();
        let run = workbench.segment.run().cloned();
        let mut pins = Vec::new();
        location_pins(w, &nav.current, &mut pins)?;
        if let Some(page) = &page {
            let target = explorer::active_target(w, Some(page), &nav.current);
            match page {
                Page::Workspace(PageKind::Compare, loc) => {
                    location_pins(w, loc, &mut pins)?;
                    pins.push(SourcePin::Manifest(w.receipt.manifest_hash.clone()));
                }
                Page::Workspace(_, loc) if loc.document.is_some() => {
                    location_pins(w, loc, &mut pins)?
                }
                Page::Workspace(_, loc) | Page::Explorer(_, loc) => {
                    target_pins(w, &target, &mut pins)?;
                    location_pins(w, loc, &mut pins)?;
                }
                Page::Sample(loc, run) => {
                    location_pins(w, loc, &mut pins)?;
                    run.declared_run(w.view.experiments.get(&run.experiment)?)?;
                }
                _ => target_pins(w, &target, &mut pins)?,
            }
        }
        if let Some(target) = &selection {
            target_pins(w, target, &mut pins)?;
        }
        if let Some(run) = &run {
            run.declared_run(w.view.experiments.get(&run.experiment)?)?;
        }
        let comparison = workbench.active_compare_location().and_then(|location| {
            workbench
                .comparisons
                .iter()
                .find(|(loc, _)| loc == location)
                .and_then(|(_, panel)| panel.retained_pin())
        });
        Some(Self {
            nav: nav.current.clone(),
            page,
            selection,
            run,
            tree: Some(workbench.explorer.saved_position()),
            pins,
            comparison,
        })
    }

    fn navigation(&self, w: &SolutionView) -> Option<Navigation> {
        if let Some(Page::Workspace(PageKind::Compare, loc)) = &self.page {
            if loc.document.is_none() || self.comparison.as_ref().is_none_or(|pin| !pin.usable()) {
                return None;
            }
        }
        if !self.pins.iter().all(|pin| match pin {
            SourcePin::File { repo, path, .. } => file_pin(w, repo, path).as_ref() == Some(pin),
            SourcePin::Manifest(hash) => hash == &w.receipt.manifest_hash,
        }) {
            return None;
        }
        let mut nav = Navigation::default();
        nav.apply(w, Navigate::Node(self.nav.node.clone())).ok()?;
        if let Some(doc) = &self.nav.document {
            let command = self.nav.sample.as_ref().map_or_else(
                || Navigate::Document(doc.clone()),
                |sample| Navigate::DocumentSample {
                    document: doc.clone(),
                    sample: sample.clone(),
                },
            );
            nav.apply(w, command).ok()?;
        }
        if let Some(exp) = &self.nav.experiment {
            nav.apply(
                w,
                Navigate::Experiment {
                    node: self.nav.node.clone(),
                    focus: ExperimentFocus {
                        rank: None,
                        ..exp.clone()
                    },
                },
            )
            .ok()?;
        }
        if nav.current != self.nav {
            return None;
        }
        if self
            .page
            .as_ref()
            .is_some_and(|page| !w.manifest.nodes.iter().any(|node| node.id == page.node()))
        {
            return None;
        }
        let mut probe = Workbench::default();
        if let Some(page) = &self.page {
            probe.open(page.clone(), None);
        }
        if let Some(target) = &self.selection {
            probe.segment.select(target.clone());
        }
        if SavedResume::capture(w, &nav, &probe)?.pins != self.pins {
            return None;
        }
        if let Some(run) = &self.run {
            run.declared_run(w.view.experiments.get(&run.experiment)?)?;
        }
        nav.history.clear();
        nav.forward.clear();
        Some(nav)
    }
}

impl Studio {
    fn resume_key(&self, w: &SolutionView) -> Option<String> {
        let path = std::path::absolute(self.opened_from.manifest_path()?).ok()?;
        Some(at_path(visits::identity(&w.manifest), &path))
    }

    pub(super) fn resume_workbench(&mut self, w: &Arc<SolutionView>, workbench: &mut Workbench) {
        if !std::mem::take(&mut self.resume_pending) {
            return;
        }
        let Some(key) = self.resume_key(w) else {
            return;
        };
        // An entry this build cannot read counts as none here; it is still not written over.
        let Some(saved) = self
            .prefs
            .resume
            .get(&key)
            .and_then(SavedEntry::known)
            .cloned()
        else {
            let start = Location {
                node: w.manifest.entry.clone(),
                ..Location::default()
            };
            let claim = w
                .manifest
                .experiments
                .iter()
                .find_map(|listed| w.view.experiments.get(&listed.id))
                .map(ClaimKey::new);
            // Tabs kept over a re-read stay as they are.
            if workbench.tabs.is_empty() {
                workbench.open_first_view(start, claim);
            }
            return;
        };
        if let Some(nav) = saved.navigation(w) {
            let compare_location = match &saved.page {
                Some(Page::Workspace(PageKind::Compare, location)) => Some(location.clone()),
                _ => None,
            };
            self.nav = nav;
            workbench.restore_resume(saved.page, saved.selection, saved.run, w, &self.nav);
            if let Some(tree) = saved.tree {
                let selection = workbench.segment.selection().cloned();
                workbench.explorer.restore_position(
                    tree,
                    selection.as_ref(),
                    w,
                    widgets::Lang(self.prefs.pl),
                );
            }
            if let (Some(location), Some(comparison)) = (compare_location, saved.comparison) {
                self.resume_archive_comparison(w, location, comparison);
            }
        } else {
            let l = widgets::Lang(self.prefs.pl);
            let reason = if saved.comparison.is_none()
                && saved
                    .page
                    .as_ref()
                    .is_some_and(|page| page.kind() == PageKind::Compare)
            {
                l.t(
                    "Open the comparison archive again to continue.",
                    "Aby wznowić porównanie, otwórz ponownie jego archiwum.",
                )
            } else {
                l.t(
                    "The saved work position refers to an unavailable revision.",
                    "Zapisane miejsce pracy wskazuje niedostępną wersję.",
                )
            };
            self.resume_unavailable(reason, workbench);
        }
    }

    pub(in crate::solution) fn resume_unavailable(
        &mut self,
        reason: impl ToString,
        workbench: &mut Workbench,
    ) {
        self.error(reason);
        self.resume_fallback = Some(self.nav.current.clone());
        // A Start tab that is already there is brought to the front, not doubled.
        let start = workbench
            .tabs
            .iter()
            .find(|page| page.kind() == PageKind::Start)
            .cloned()
            .unwrap_or_else(|| Page::Workspace(PageKind::Start, self.nav.current.clone()));
        workbench.open(start, None);
    }

    pub(super) fn remember_workbench(&mut self, w: &Arc<SolutionView>, workbench: &Workbench) {
        let Some(key) = self.resume_key(w) else {
            return;
        };
        if self.resume_fallback.as_ref() == Some(&self.nav.current)
            && workbench.segment.page().is_none()
        {
            return;
        }
        if let Some(saved) = SavedResume::capture(w, &self.nav, workbench) {
            // While the archive worker runs the card has a location but no result.
            if self.pending.is_some()
                && workbench.active_compare_location().is_some()
                && saved.comparison.is_none()
            {
                return;
            }
            self.resume_fallback = None;
            self.remember_page(w, &key, workbench);
            if !matches!(
                self.prefs.resume.get(&key),
                Some(SavedEntry::Unsupported(_))
            ) {
                self.prefs.resume.insert(key, SavedEntry::Known(saved));
            }
        }
    }

    /// Puts the page in front at the head of the lab's recent pages, once. Entries this build
    /// cannot read are kept.
    fn remember_page(&mut self, w: &SolutionView, key: &str, workbench: &Workbench) {
        // With no tab and no record open the middle shows what a reload left there.
        if workbench.tabs.is_empty() && self.nav.current.document.is_none() {
            return;
        }
        let Some(page) = workbench.opened_page(&self.nav.current) else {
            return;
        };
        // A comparison is opened again from its archive, not from a list.
        if page.kind() == PageKind::Compare {
            return;
        }
        let mut probe = Workbench::default();
        probe.open(page, None);
        // Start is never captured, so it is never listed.
        let Some(saved) = SavedResume::capture(w, &self.nav, &probe) else {
            return;
        };
        let Some(page) = saved.page.clone() else {
            return;
        };
        let list = self.prefs.recent_pages.entry(key.to_owned()).or_default();
        list.retain(|entry| {
            entry
                .known()
                .and_then(|old| old.page.as_ref())
                .is_none_or(|old| !old.same_tab(&page))
        });
        list.insert(0, SavedEntry::Known(saved));
        let mut known = 0;
        list.retain(|entry| {
            known += usize::from(entry.known().is_some());
            entry.known().is_none() || known <= RECENT
        });
    }

    /// The recent pages of this lab whose sources are as they were when they were opened.
    pub(super) fn recent_pages(&self, w: &SolutionView) -> Vec<Page> {
        let Some(key) = self.resume_key(w) else {
            return Vec::new();
        };
        self.prefs
            .recent_pages
            .get(&key)
            .into_iter()
            .flatten()
            .filter_map(SavedEntry::known)
            .filter(|saved| saved.navigation(w).is_some())
            .filter_map(|saved| saved.page.clone())
            .collect()
    }
}

pub(super) fn start(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    pages: &StartPages,
    changes: Option<&Changes>,
    basis: &Basis,
    head: impl FnOnce(&mut Ui, &mut dyn FnMut(&mut Ui)),
) -> Option<(Page, egui::Id)> {
    let mut next = None;
    let target = pages.target.as_ref();
    head(ui, &mut |ui| {
        if let Some(page) = target {
            let label = format!(
                "{} · {}",
                l.t("Continue where you left off", "Wznów pracę"),
                page.title(l, w)
            );
            look::row::tools(ui, |ui| {
                let words = l.t("Continue where you left off", "Wznów pracę");
                let button = look::button(ui, words, look::ButtonStyle::Primary);
                // The page it opens stays in the name.
                let enabled = button.enabled();
                button
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
                if button.clicked() {
                    next = Some((page.clone(), button.id));
                }
                let opens = format!("{} {}", l.t("Opens", "Otwiera"), trail(l, w, page));
                ui.label(look::text(opens, 12.0, false).color(theme::TEXT_3()));
            });
        } else {
            ui.weak(l.t(
                "No place to continue from is saved yet",
                "Nie zapisano jeszcze miejsca, od którego można wznowić",
            ));
        }
    });
    let halves = [Width::Share(1.0), Width::Share(1.0)];
    columns(ui, &halves, 18.0, |ui, column| {
        if column == 0 {
            if let Some(opened) = left_off(ui, l, w, pages) {
                next = Some(opened);
            }
            if let Some(opened) = recent(ui, l, w, &pages.recent) {
                next = Some(opened);
            }
        } else {
            since(ui, l, w, changes, basis);
        }
    });
    // The help for a beginner comes after what changed, here and in "On this page".
    if let Some(help) = first_steps(ui, l, w) {
        next = Some(help);
    }
    next
}

/// A page said in words, with the version of a claim or the point it shows.
fn trail(l: Lang, w: &SolutionView, page: &Page) -> String {
    if matches!(page, Page::Claim(_)) {
        let (claim, version) = super::editor_strip::spoken(l, &page.title(l, w));
        return version.map_or_else(|| claim.clone(), |version| format!("{claim} · {version}"));
    }
    let point = match page {
        Page::Sample(location, _) | Page::Workspace(PageKind::Data, location) => location
            .experiment
            .as_ref()
            .and_then(|focus| focus.sample.as_deref())
            .filter(|sample| !sample.is_empty()),
        _ => None,
    };
    point.map_or_else(
        || page.title(l, w),
        |point| {
            format!(
                "{} · {} {point}",
                PageKind::Data.title(l),
                l.t("point", "punkt")
            )
        },
    )
}

/// The sign of a row and what the row is about.
fn row_head(ui: &mut Ui, icon: Icon, words: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14., 14.), egui::Sense::hover());
    crate::icons::paint(ui, icon, rect, theme::TEXT_2());
    ui.weak(words);
}

/// A page whose activity is made up says so wherever it is named.
fn example_said(l: Lang, page: &Page, words: String) -> String {
    if page.kind() == PageKind::Followups {
        format!("{words} · {}", l.t("example", "przykład"))
    } else {
        words
    }
}

fn page_link(ui: &mut Ui, page: &Page, words: &str, next: &mut Option<(Page, egui::Id)>) {
    let button = look::button(ui, words, look::ButtonStyle::Link);
    if button.clicked() {
        *next = Some((page.clone(), button.id));
    }
}

fn left_off(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    pages: &StartPages,
) -> Option<(Page, egui::Id)> {
    let title = l.t("Where you left off", "Gdzie skończyłeś");
    section(ui, title, Icon::Clock);
    look::card(ui, Some(Icon::Clock), title, None, |ui| {
        let mut next = None;
        let Some(page) = pages.target.as_ref() else {
            ui.weak(l.t("No page is saved yet", "Nie zapisano jeszcze strony"));
            return next;
        };
        look::row::tools(ui, |ui| {
            let (icon, _) = super::editor_strip::page_look(w, page);
            row_head(ui, icon, l.t("Last page", "Ostatnia strona"));
            let words = example_said(l, page, trail(l, w, page));
            page_link(ui, page, &words, &mut next);
        });
        look::hairline(ui);
        // No run of a check carries a time.
        look::row::tools(ui, |ui| {
            row_head(ui, Icon::Check, l.t("Last check", "Ostatnie sprawdzenie"));
            ui.label(l.t("not written down", "nie zapisano"));
        });
        if !pages.open.is_empty() {
            look::hairline(ui);
            look::row::tools(ui, |ui| {
                row_head(ui, Icon::File, l.t("Open pages", "Otwarte strony"));
                for (place, open) in pages.open.iter().enumerate() {
                    // The words of its tab: the two name one thing.
                    let words = super::workbench_navigation::tab_label(l, w, &pages.open, open);
                    ui.push_id(place, |ui| {
                        page_link(ui, open, &example_said(l, open, words), &mut next)
                    });
                }
            });
        }
        next
    })
}

/// The pages last opened in this lab, each a link with the name of its project.
fn recent(ui: &mut Ui, l: Lang, w: &SolutionView, pages: &[Page]) -> Option<(Page, egui::Id)> {
    let title = l.t("Recent", "Ostatnie");
    section(ui, title, Icon::Clock);
    look::card(ui, Some(Icon::Clock), title, None, |ui| {
        if pages.is_empty() {
            ui.weak(l.t(
                "No page you opened yourself yet",
                "Nie otwarto jeszcze samodzielnie żadnej strony",
            ));
        }
        let mut next = None;
        for page in pages {
            look::row::tools(ui, |ui| {
                let button = look::button(ui, &page.title(l, w), look::ButtonStyle::Link);
                let project = w.manifest.nodes.iter().find(|node| node.id == page.node());
                if let Some(project) = project {
                    ui.weak(&project.name);
                }
                if button.clicked() {
                    next = Some((page.clone(), button.id));
                }
            });
        }
        next
    })
}

/// The first questions of the Help page, where work starts.
fn first_steps(ui: &mut Ui, l: Lang, w: &SolutionView) -> Option<(Page, egui::Id)> {
    let title = l.t("First steps", "Pierwsze kroki");
    section(ui, title, Icon::Play);
    look::card(ui, Some(Icon::Play), title, None, |ui| {
        for (question, answer) in super::help_page::first_steps(l) {
            ui.label(question);
            ui.weak(answer);
        }
        let words = l.t("Open help", "Otwórz pomoc");
        let button = look::button(ui, words, look::ButtonStyle::Link);
        let at = Location {
            node: w.manifest.entry.clone(),
            ..Default::default()
        };
        button
            .clicked()
            .then_some((Page::Workspace(PageKind::Help, at), button.id))
    })
}

fn since(ui: &mut Ui, l: Lang, w: &SolutionView, changes: Option<&Changes>, basis: &Basis) {
    let title = l.t("Since you last looked", "Od ostatniego przeglądu");
    let count = changes.map(|changes| changes.repositories.len());
    section(ui, title, Icon::Clock);
    look::card(ui, Some(Icon::Clock), title, count, |ui| {
        look::label(ui, l.t("What changed", "Co się zmieniło"));
        what_changed(ui, l, w, changes, basis);
    });
}

fn what_changed(ui: &mut Ui, l: Lang, w: &SolutionView, changes: Option<&Changes>, basis: &Basis) {
    if let Some(changes) = changes {
        ui.weak(basis.title(l));
        ui.label(format!(
            "{} · {} / {}",
            l.t(
                "Changed sources and affected projects",
                "Zmienione źródła i objęte projekty"
            ),
            changes.repositories.len(),
            changes.affected.len()
        ));
        if changes.manifest_changed {
            ui.label(l.t(
                "Solution manifest changed",
                "Zmieniono manifest rozwiązania",
            ));
        }
        let projects = widgets::page_with_labels(
            ui,
            "start-affected",
            changes.affected.len(),
            l.t("Previous projects", "Poprzednie projekty"),
            l.t("Next projects", "Następne projekty"),
        );
        for name in &changes.affected[projects] {
            ui.label(explorer::title(l, w, &TreeTarget::Study(name.clone())));
        }
        let repositories = widgets::page_with_labels(
            ui,
            "start-repositories",
            changes.repositories.len(),
            l.t("Previous sources", "Poprzednie źródła"),
            l.t("Next sources", "Następne źródła"),
        );
        for repo in &changes.repositories[repositories] {
            let paths = changes.files.get(repo).map_or(&[][..], Vec::as_slice);
            let title = format!(
                "{repo} · {} · {}",
                l.t("Changed files", "Zmienione pliki"),
                paths.len()
            );
            ui.push_id(repo, |ui| {
                if paths.is_empty() {
                    ui.label(title);
                } else {
                    ui.collapsing(title, |ui| {
                        let files = widgets::page_with_labels(
                            ui,
                            "start-files",
                            paths.len(),
                            l.t("Previous files", "Poprzednie pliki"),
                            l.t("Next files", "Następne pliki"),
                        );
                        for path in &paths[files] {
                            ui.label(path);
                        }
                    });
                }
            });
        }
    } else if *basis == Basis::Unavailable {
        ui.weak(basis.title(l));
    } else {
        ui.weak(l.t(
            "No visit or previous read to compare yet",
            "Brak wizyty lub poprzedniego odczytu do porównania",
        ));
    }
}
