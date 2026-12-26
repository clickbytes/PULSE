use super::*;
use crate::solution::look::{self, Ink};
use pulse::command::Location;
mod palette;
pub(super) use palette::{context, native_page, palette_items, preview};

impl Board<'_> {
    pub(super) fn record_list(
        &mut self,
        ui: &mut Ui,
        lists: &mut lists::Lists,
        out: &mut Option<Page>,
    ) {
        // The folding heads run from edge to edge and touch; what else stands here is inset.
        ui.spacing_mut().item_spacing.y = 0.0;
        let rows = lists.dashboard(self.w, &self.scope_node, &self.scope);
        let title = self.title(&self.scope_node);
        crate::solution::look::stack::words(ui, |ui| {
            let name = format!("{} · {title}", self.l.t("Records", "Rekordy"));
            crate::solution::look::label(ui, &name);
        });
        if rows.groups.is_empty() {
            crate::solution::look::empty(
                ui,
                self.l.t(
                    "No records are written here. Claims and results from the lab files are in the Lab tree.",
                    "Nie zapisano tu rekordów. Tezy i wyniki z plików laboratorium są w drzewie Lab.",
                ),
            );
            return;
        }
        let shown = crate::solution::look::stack::words(ui, |ui| {
            widgets::page(ui, self.l, "records-groups", rows.groups.len())
        });
        for (group, records) in &rows.groups[shown] {
            let count = records.len().to_string();
            let kind = self.l.kind(group);
            crate::solution::look::view_pane::show(ui, group, kind, Some(&count), false, |ui| {
                let range = crate::solution::look::stack::words(ui, |ui| {
                    widgets::page(ui, self.l, group, records.len())
                });
                for key in &records[range] {
                    let doc = &self.w.view.documents[key];
                    let label = self.label(doc);
                    let mut row = crate::solution::look::result_row::ResultRow::new(&label);
                    row.icon = Some((
                        crate::icons::of(crate::icons::Thing::File),
                        crate::solution::look::Ink::Other,
                    ));
                    if crate::solution::look::result_row::result_row(ui, &row).clicked() {
                        *out = Some(Page::Workspace(
                            PageKind::Record,
                            Location {
                                node: doc.node.clone(),
                                document: Some(key.clone()),
                                ..Default::default()
                            },
                        ));
                    }
                }
            });
        }
    }

    pub(super) fn bottom_panel(&mut self, ui: &mut Ui, panel: Panel) {
        let l = self.l;
        match panel {
            Panel::Problems => problems::show(self, ui),
            Panel::Results => {
                // The stack reaches the edges; what stands in it brings its own inset. The
                // section of old results also stands on other pages, so it gets its inset here
                // and keeps its own gaps.
                let gap = ui.spacing().item_spacing.y;
                ui.spacing_mut().item_spacing.y = 0.0;
                crate::solution::look::stack::words(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = gap;
                    old_results::section(self, ui);
                });
                checks_overview::show_results(self, ui);
            }
            Panel::Work => {
                let location = Location {
                    node: self.scope_node.clone(),
                    ..Default::default()
                };
                if let Some(page) =
                    work_demo::panel(ui, l, self.w, &location, self.restore_work_focus)
                {
                    self.page_out = Some(page);
                }
            }
            Panel::Decisions => decisions::show(self, ui),
            Panel::Tasks => todo::show(self, ui),
            Panel::Log => work_log::show(self, ui),
            _ => {}
        }
    }

    pub(super) fn workspace_page(&mut self, ui: &mut Ui, kind: PageKind, loc: &Location) {
        let l = self.l;
        let doc = loc
            .document
            .as_deref()
            .and_then(|key| self.w.view.documents.get(key));
        match kind {
            PageKind::Start => {
                let tasks = self.tasks.map(|tasks| tasks.all());
                let last = self
                    .start_pages
                    .target
                    .as_ref()
                    .map(|page| page.node().to_owned());
                let made = (
                    problems::made(self.w, tasks, self.staleness, l),
                    self.attention,
                    last.clone(),
                );
                let summary =
                    review_queue::kept(ui, egui::Id::unique("start-summary"), made, || {
                        start_summary::Summary::read(
                            l,
                            self.w,
                            tasks,
                            self.staleness,
                            self.attention,
                            last.as_deref(),
                        )
                    });
                let mut wanted = false;
                if let Some(page) = resume::start(
                    ui,
                    l,
                    self.w,
                    &self.start_pages,
                    self.start_changes,
                    self.start_basis,
                    |ui, back| wanted = start_summary::show(ui, l, &summary, back),
                ) {
                    self.page_out = Some(page);
                }
                if wanted {
                    self.panel_request = Some(Panel::Problems);
                }
                if self
                    .staleness
                    .is_some_and(|staleness| old_results::count(staleness) > 0)
                {
                    old_results::section(self, ui);
                }
                // The What changed panel, when it stands beside the page, has this button already.
                let beside = ui.ctx().content_rect().width() >= workbench_layout::NARROW
                    && self.layout.visible(Place::Left)
                    && self.layout.active(Place::Left) == Panel::Changes;
                if !beside {
                    visit_changes::offer(self, ui);
                }
                let overview = widgets::reveal_focus(ui.button(PageKind::Lab.title(l)));
                if overview.clicked() {
                    self.page_out = explorer::open_page(self.w, &TreeTarget::Lab)
                        .map(|page| (page, overview.id));
                }
            }
            PageKind::Followups => work_demo::page(ui, l, self.w, loc),
            PageKind::Formula => {
                if let Some(page) = formula::show(ui, l, self.w, loc) {
                    self.page_out = Some(page);
                }
            }
            PageKind::Record => {
                if let Some(doc) = doc {
                    record(ui, l, self.w, doc);
                } else {
                    ui.label(l.t("Record unavailable", "Rekord niedostępny"));
                }
            }
            PageKind::Graph => {
                let w = self.w;
                look::page_title(ui, "", kind.title(l), |_| {});
                if let Some(key) = &loc.document {
                    self.relationships_page(ui, relations::EntityKind::Document, key);
                } else if let Some(experiment) = loc
                    .experiment
                    .as_ref()
                    .and_then(|focus| w.view.experiments.get(&focus.id))
                {
                    map_page::show(self, ui, experiment);
                } else if map_page::show_scope(self, ui, &loc.node) == 0 {
                    ui.label(l.t(
                        "No claim with results is loaded here, so there is no map of results and data. Below are the links written between studies.",
                        "Nie wczytano tu tezy z wynikami, więc nie ma mapy wyników i danych. Poniżej powiązania zapisane między badaniami.",
                    ));
                    let m = &self.w.manifest;
                    self.relationships_page(
                        ui,
                        relations::EntityKind::Study,
                        &format!("{}/{}/{}", m.lab_id, m.solution_id, loc.node),
                    );
                }
            }
            PageKind::Data => {
                if let Some(focus) = &loc.experiment {
                    if let Some(exp) = self.w.view.experiments.get(&focus.id) {
                        let (title, line) = measurements::heading(l, exp);
                        let source = format!("{}/{}", exp.repo, exp.dataset.path);
                        let schema = self.w.view.declared_data.get(&source);
                        // What the file holds stands open from the start when the data do not
                        // fit what was declared.
                        let about = egui::Id::unique(("measurements-about", &source));
                        let mut open = schema.is_some_and(|schema| {
                            ui.data(|data| data.get_temp::<bool>(about))
                                .unwrap_or(!schema.usable)
                        });
                        let mut rule = None;
                        look::page_title(ui, "", &title, |ui| {
                            if schema.is_some() {
                                let words = l.t("What is in this file?", "Co jest w tym pliku?");
                                if look::toggle_button(ui, words, open).clicked() {
                                    open = !open;
                                    ui.data_mut(|data| data.insert_temp(about, open));
                                }
                            }
                            rule = formula::open_button(ui, l, exp);
                        });
                        ui.weak(&line);
                        if let Some(page) = rule {
                            self.page_out = Some(page);
                        }
                        if schema.is_some_and(|schema| !schema.usable) {
                            look::notice(ui, Ink::Amber, "", l.t(
                                "The declared schema has mismatches. Measurements use the pinned experiment contract.",
                                "Zadeklarowany schemat ma rozbieżności. Pomiary korzystają z przypiętego kontraktu eksperymentu.",
                            ));
                        }
                        if open {
                            data_schema::show(ui, l, self.w, &source);
                        }
                        // A data set opened as a whole names no view: its measurements show at
                        // once, in the view with the most points. The page and its row in the
                        // tree stay as they are.
                        let views = &exp.evaluation.views;
                        let mut shown = focus.clone();
                        if !views.contains_key(&shown.view) {
                            if let Some((name, view)) =
                                views.iter().max_by_key(|(_, view)| view.ids.len())
                            {
                                shown.view.clone_from(name);
                                shown.rank = shown
                                    .sample
                                    .as_ref()
                                    .and_then(|id| view.ids.iter().position(|row| row == id));
                            }
                        }
                        if views.is_empty() {
                            ui.label(l.t("Measurements unavailable", "Pomiary niedostępne"));
                        }
                        let revision = &self.w.receipt.versions[&exp.repo].revision;
                        let mut cursor = shown.clone();
                        let mut changed = super::experiments::experiment(
                            ui,
                            l,
                            exp,
                            revision,
                            &mut cursor,
                            false,
                            super::experiments::Place::Tab,
                            schema,
                        );
                        // Each opens by its own button, as on the card: one click.
                        let sample = self.lineage.draw(ui, l, &exp.id);
                        let back = self.history_focus.as_ref();
                        let history = lineage::history(ui, l, exp, revision, back);
                        if let Some(pick) = history {
                            cursor = pick.focus;
                            changed = true;
                        } else if let Some(sample) = sample {
                            cursor = sample;
                            changed = true;
                        }
                        // The tab carries its own place: a choice made on it opens the same
                        // page at the new place, as a step that Back undoes.
                        if changed {
                            let mut at = loc.clone();
                            at.experiment = Some(cursor);
                            let origin =
                                ui.memory(|m| m.focused()).unwrap_or_else(|| ui.scope_id());
                            self.page_out = Some((Page::Workspace(kind, at), origin));
                        }
                        // The point's own page answers this, as claim and result pages do.
                        trust::focus_section(self, ui, &shown, trust::Room::Page);
                        return;
                    }
                }
                if let Some((key, (values, stats))) = doc
                    .and_then(|doc| doc.measurement.as_ref())
                    .and_then(|key| {
                        self.w
                            .view
                            .series_with_stats(key)
                            .map(|values| (key, values))
                    })
                {
                    card(ui, key, |ui| {
                        series(ui, l, values, stats, loc.sample.as_deref(), &mut self.out)
                    });
                } else {
                    ui.label(l.t("Measurements unavailable", "Pomiary niedostępne"));
                }
            }
            PageKind::History => history_page::show(self, ui, loc),
            PageKind::Framework => window_guide::show(self, ui),
            PageKind::Lab => lab_overview::show(self, ui),
            PageKind::Project => project_overview::show(self, ui, loc),
            PageKind::Help => help_page::show(self, ui),
            _ => {
                ui.label(kind.title(l));
            }
        }
    }
}

fn record(ui: &mut Ui, l: Lang, w: &SolutionView, doc: &Document) {
    Board::document_title(ui, doc);
    crate::solution::look::hairline(ui);
    widgets::excerpt(
        ui,
        &doc.raw,
        l.t("Show full record", "Pokaż cały rekord"),
        l.t("Show excerpt", "Pokaż fragment"),
    );
    if let Some(version) = w.receipt.versions.get(&doc.repo) {
        crate::solution::look::hairline(ui);
        let origin = l.t("Where this comes from", "Skąd to pochodzi");
        crate::solution::look::label(ui, origin);
        identifier(
            ui,
            l.t("Source revision", "Wersja źródła"),
            &version.revision,
        );
        if let Some(stamp) = version.files.get(&doc.path) {
            identifier(ui, l.t("File stamp", "Skrót pliku"), &stamp.hash);
        }
    }
}

pub(super) fn secondary(
    ui: &mut Ui,
    b: &mut Board<'_>,
    page: &Page,
) -> Option<(Page, Option<egui::Id>)> {
    match page {
        Page::Workspace(kind, location) => b.workspace_page(ui, *kind, location),
        Page::Explorer(target, _) => {
            if let TreeTarget::DeclaredData(_, key) = target {
                if data_schema::show(ui, b.l, b.w, key) {
                    return None;
                }
            }
            let (target, action, origin) =
                explorer::details(ui, b.l, b.w, target, explorer::Surface::Page)?;
            let next = match explorer::dispatch(b.w, &target, action)? {
                explorer::Dispatch::Page(page) => page,
                explorer::Dispatch::Navigate(_) => explorer::open_page(b.w, &target)?,
                _ => return None,
            };
            return Some((next, Some(origin)));
        }
        Page::Sample(location, target) => {
            if let Some(mut focus) = b.workbench_sample(ui, target, location, None) {
                if let Some(view) =
                    b.w.view
                        .experiments
                        .get(&focus.id)
                        .and_then(|exp| exp.evaluation.views.get(&focus.view))
                {
                    focus.rank = focus
                        .sample
                        .as_ref()
                        .and_then(|id| view.ids.iter().position(|row| row == id));
                }
                let mut next = location.clone();
                next.experiment = Some(focus);
                return Some((
                    Page::Sample(next, target.clone()),
                    ui.memory(|m| m.focused()),
                ));
            }
        }
        Page::Claim(key) => {
            let next = claim_page::show(b, ui, key)
                .map(|(finding, id)| (Page::Finding(key.clone(), finding), Some(id)));
            trust::section(b, ui, &TreeTarget::Claim(key.clone()), trust::Room::Page);
            return next;
        }
        Page::ClaimCompare(key) => claim_compare::show(b, ui, key),
        Page::ClaimImpact(key) => claim_impact::show(b, ui, key),
        Page::Review(key) => review_page::show(b, ui, key),
        Page::Finding(key, finding) => {
            if let Some(exp) = key.resolve(b.w) {
                let next = lineage::finding_page(ui, b.l, exp, finding, false)
                    .map(|run| (Page::Run(key.clone(), run), ui.memory(|m| m.focused())));
                record_page::section(b, ui, key, finding);
                independence::section(b, ui, key, finding);
                trust::section(
                    b,
                    ui,
                    &TreeTarget::Finding(key.clone(), finding.clone()),
                    trust::Room::Page,
                );
                return next;
            }
        }
        Page::Run(key, target) => {
            if let Some(exp) = key.resolve(b.w) {
                if let Some(focus) = lineage::run_page(ui, b.l, exp, target, false) {
                    b.out = Some(Navigate::Experiment {
                        node: key.node.clone(),
                        focus,
                    });
                }
                record_page::run_section(b, ui, key, target);
            }
        }
    }
    None
}
