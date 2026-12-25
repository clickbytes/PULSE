use super::*;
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
        let rows = lists.dashboard(self.w, &self.scope_node, &self.scope);
        for (group, records) in
            &rows.groups[widgets::page(ui, self.l, "records-groups", rows.groups.len())]
        {
            ui.collapsing(self.l.kind(group), |ui| {
                for key in &records[widgets::page(ui, self.l, group, records.len())] {
                    let doc = &self.w.view.documents[key];
                    if widgets::reveal_focus(ui.button(self.label(doc))).clicked() {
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

    pub(super) fn bottom_panel(&mut self, ui: &mut Ui, panel: Panel, out: &mut Option<Page>) {
        let l = self.l;
        match panel {
            Panel::Problems => {
                if self.w.view.unavailable.is_empty()
                    && self.w.view.problems.is_empty()
                    && self.w.view.experiment_problems.is_empty()
                {
                    ui.label(l.t(
                        "No source issues in this read",
                        "Brak problemów ze źródłami w tym odczycie",
                    ));
                }
                for (id, reason) in self
                    .w
                    .view
                    .unavailable
                    .iter()
                    .chain(&self.w.view.experiment_problems)
                {
                    ui.colored_label(theme::AMBER(), format!("{id} · {reason}"));
                }
                for problem in &self.w.view.problems {
                    ui.colored_label(theme::AMBER(), problem);
                }
                let affected: Vec<_> = self
                    .w
                    .manifest
                    .nodes
                    .iter()
                    .flat_map(|node| node.bindings.iter().map(move |binding| (node, binding)))
                    .filter(|(_, binding)| {
                        explorer::binding_availability(self.w, &binding.repo, &binding.root)
                            == Some(false)
                    })
                    .collect();
                let range = widgets::page(ui, l, "problem-bindings", affected.len());
                for (node, binding) in &affected[range] {
                    let target = TreeTarget::Binding(
                        node.id.clone(),
                        binding.repo.clone(),
                        binding.root.clone(),
                    );
                    if let Some(page) = explorer::open_page(self.w, &target) {
                        let label = format!("{} · {}/{}", node.name, binding.repo, binding.root);
                        self.utility_link(ui, Panel::Problems, &label, page);
                    }
                }
                if ui
                    .button(l.t("Inspect source details", "Sprawdź pochodzenie źródeł"))
                    .clicked()
                {
                    *out = Some(Page::Workspace(
                        PageKind::Lab,
                        Location {
                            node: self.w.manifest.entry.clone(),
                            ..Default::default()
                        },
                    ));
                }
            }
            Panel::Results => {
                self.experiments(ui);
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
            Panel::Decisions | Panel::Tasks => {
                let kind = if panel == Panel::Decisions {
                    "decisions"
                } else {
                    "tasks"
                };
                let records: Vec<_> = self
                    .w
                    .view
                    .documents
                    .iter()
                    .filter(|(_, doc)| doc.kind == kind && self.scope.contains(&doc.node))
                    .collect();
                if records.is_empty() {
                    ui.label(l.t("No matching records", "Brak pasujących rekordów"));
                }
                for (key, doc) in &records[widgets::page(ui, l, kind, records.len())] {
                    if widgets::reveal_focus(ui.button(self.label(doc))).clicked() {
                        *out = Some(Page::Workspace(
                            PageKind::Record,
                            Location {
                                node: doc.node.clone(),
                                document: Some((*key).clone()),
                                ..Default::default()
                            },
                        ));
                    }
                }
            }
            Panel::Log => self.provenance(ui),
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
                if let Some(page) = resume::start(
                    ui,
                    l,
                    self.w,
                    self.resume_target.as_ref(),
                    self.start_changes,
                    self.start_basis,
                ) {
                    self.page_out = Some(page);
                }
                visit_changes::offer(self, ui);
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
                crate::widgets::record_title(ui, kind.title(l));
                if let Some(key) = &loc.document {
                    self.relationships_page(ui, relations::EntityKind::Document, key);
                } else if let Some(experiment) = loc
                    .experiment
                    .as_ref()
                    .and_then(|focus| self.w.view.experiments.get(&focus.id))
                {
                    let key = workbench::ClaimKey::new(experiment);
                    ui.strong(key.label());
                    let mut findings = lineage::claim_findings(experiment).peekable();
                    if findings.peek().is_none() {
                        ui.label(l.t(
                            "No declared findings for this revision.",
                            "Brak zadeklarowanych wyników dla tej rewizji.",
                        ));
                    }
                    for relation in findings {
                        ui.horizontal_wrapped(|ui| {
                            let response = widgets::reveal_focus(ui.link(&relation.source));
                            if response.clicked() {
                                self.page_out = Some((
                                    Page::Finding(key.clone(), relation.source.clone()),
                                    response.id,
                                ));
                            }
                            ui.label(&relation.role);
                            ui.weak(&relation.qualification);
                        });
                    }
                } else {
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
                        if let Some(page) = formula::open_button(ui, l, exp) {
                            self.page_out = Some(page);
                        }
                        let source = format!("{}/{}", exp.repo, exp.dataset.path);
                        if let Some(schema) = self.w.view.declared_data.get(&source) {
                            if !schema.usable {
                                ui.colored_label(theme::AMBER(), l.t(
                                    "The declared schema has mismatches. Measurements use the pinned experiment contract.",
                                    "Zadeklarowany schemat ma rozbieżności. Pomiary korzystają z przypiętego kontraktu eksperymentu.",
                                ));
                            }
                            egui::CollapsingHeader::new(
                                l.t("Declared data schema", "Zadeklarowany schemat danych"),
                            )
                            .default_open(!schema.usable)
                            .show(ui, |ui| {
                                data_schema::show(ui, l, self.w, &source);
                            });
                        }
                        if !exp.evaluation.views.contains_key(&focus.view) {
                            ui.label(l.t("Select a data view", "Wybierz widok danych"));
                            for name in exp.evaluation.views.keys() {
                                if widgets::reveal_focus(ui.button(name)).clicked() {
                                    self.out = Some(Navigate::Experiment {
                                        node: exp.node.clone(),
                                        focus: pulse::command::ExperimentFocus {
                                            id: exp.id.clone(),
                                            view: name.clone(),
                                            ..Default::default()
                                        },
                                    });
                                }
                            }
                            return;
                        }
                        let revision = &self.w.receipt.versions[&exp.repo].revision;
                        let mut cursor = focus.clone();
                        if super::experiments::experiment(ui, l, exp, revision, &mut cursor, false)
                        {
                            self.out = Some(Navigate::Experiment {
                                node: loc.node.clone(),
                                focus: cursor,
                            });
                        }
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
            PageKind::History => {
                crate::widgets::record_title(ui, kind.title(l));
                if let Some(exp) = loc
                    .experiment
                    .as_ref()
                    .and_then(|focus| self.w.view.experiments.get(&focus.id))
                {
                    let revision = &self.w.receipt.versions[&exp.repo].revision;
                    if let Some(pick) =
                        lineage::history(ui, l, exp, revision, self.history_focus.as_ref())
                    {
                        self.history_origin = Some(pick.target);
                        self.out = Some(Navigate::Experiment {
                            node: loc.node.clone(),
                            focus: pick.focus,
                        });
                    }
                } else {
                    self.changes_note(ui);
                }
            }
            PageKind::Lab => lab_overview::show(self, ui),
            PageKind::Project => project_overview::show(self, ui, loc),
            PageKind::Help => {
                crate::widgets::record_title(ui, kind.title(l));
                ui.label(l.t("Ctrl+P · Open a page", "Ctrl+P · Otwórz stronę"));
                ui.label(l.t(
                    "Ctrl+Shift+P · Run a command",
                    "Ctrl+Shift+P · Uruchom polecenie",
                ));
                ui.label(l.t(
                    "Ctrl+\\ · Split the editor",
                    "Ctrl+\\ · Podziel obszar kart",
                ));
                ui.label(l.t("Alt+← / → · Back and Forward", "Alt+← / → · Wstecz i Dalej"));
            }
            _ => {
                ui.label(kind.title(l));
            }
        }
    }

    fn changes_note(&self, ui: &mut Ui) {
        ui.label(self.l.t(
            "Select an experiment to inspect its declared history.",
            "Wybierz eksperyment, aby zobaczyć jego zadeklarowaną historię.",
        ));
    }
}

fn record(ui: &mut Ui, l: Lang, w: &SolutionView, doc: &Document) {
    Board::document_title(ui, doc);
    if let Some(version) = w.receipt.versions.get(&doc.repo) {
        identifier(
            ui,
            l.t("Source revision", "Wersja źródła"),
            &version.revision,
        );
        if let Some(stamp) = version.files.get(&doc.path) {
            identifier(ui, l.t("File stamp", "Skrót pliku"), &stamp.hash);
        }
    }
    ui.separator();
    widgets::excerpt(
        ui,
        &doc.raw,
        l.t("Show full record", "Pokaż cały rekord"),
        l.t("Show excerpt", "Pokaż fragment"),
    );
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
            return workbench::claim(ui, b.l, b.w, key)
                .map(|(finding, id)| (Page::Finding(key.clone(), finding), Some(id)));
        }
        Page::Finding(key, finding) => {
            if let Some(exp) = key.resolve(b.w) {
                return lineage::finding_page(ui, b.l, exp, finding, false)
                    .map(|run| (Page::Run(key.clone(), run), ui.memory(|m| m.focused())));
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
            }
        }
    }
    None
}
