mod comparison_actions;
pub(super) use comparison_actions::Actions as ComparisonActions;
mod dashboard;
mod document;
mod experiments;
mod provenance;
mod relationships;
use super::*;
use navigation::{BoardState, BrowserTarget, Focus, HistoryStep};
use std::collections::BTreeSet;
use widgets::{action, card, identifier, metric, series, Lang};

struct Board<'a> {
    w: &'a SolutionView,
    graph: &'a relations::RelationshipIndex,
    routes: &'a mut routes::Routes,
    lineage: &'a mut lineage::Panel,
    l: Lang,
    nav: &'a Navigation,
    out: Option<Navigate>,
    has_editorial: bool,
    links: Option<(inbox::Selection, Option<String>)>,
    scope: BTreeSet<String>,
    browser_focus: Option<BrowserTarget>,
    browser_origin: Option<BrowserTarget>,
    browser_search: Option<egui::Id>,
    history_focus: Option<lineage::HistoryTarget>,
    history_origin: Option<lineage::HistoryTarget>,
    experiment_result_focus: bool,
}
impl Studio {
    pub(super) fn board(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        self.routes.poll(ui);
        let scope = ui.make_persistent_id((
            "solution-board",
            &w.manifest.lab_id,
            &w.manifest.solution_id,
        ));
        ui.scope_builder(egui::UiBuilder::new().scope_id(scope), |ui| {
            self.board_contents(ui, l, w);
        });
        self.routes.start(ui, w, &self.reviews);
        self.project_lineage(w);
    }

    fn board_contents(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        let state_id = ui.make_persistent_id("solution-navigation");
        let mut state = BoardState::take(ui, w, &self.nav, state_id);
        let narrow = ui.available_width() < crate::NARROW_WIDTH;
        state.search_keys(ui, narrow, &mut self.drawer);
        let focus = state.focus.take();
        let restore_dashboard = matches!(focus, Some(Focus::Dashboard));
        let mut recovered_dashboard = false;
        let restore_content = matches!(focus, Some(Focus::Content));
        let history_focus = match &focus {
            Some(Focus::ExperimentHistory(target)) => Some(target.clone()),
            _ => None,
        };
        let experiment_result_focus = matches!(focus, Some(Focus::ExperimentResult));
        let browser_focus = match focus {
            Some(Focus::Browser(target)) => Some(target),
            Some(Focus::Content) if !narrow && self.nav.current.document.is_none() => {
                Some(BrowserTarget::location(&self.nav.current))
            }
            _ => None,
        };
        let mut b = Board {
            graph: self.reviews.graph(w),
            routes: &mut self.routes,
            lineage: &mut self.lineage,
            w,
            l,
            nav: &self.nav,
            has_editorial: self.inbox.has_editorial(),
            links: None,
            out: super::navigation::history_shortcut(ui),
            scope: w.manifest.scope(&self.nav.current.node),
            browser_focus,
            browser_origin: None,
            browser_search: None,
            history_focus,
            history_origin: None,
            experiment_result_focus,
        };
        let mut restore_drawer = true;
        ui.horizontal_wrapped(|ui| {
            let back = ui
                .add_enabled(
                    !self.nav.history.is_empty(),
                    egui::Button::new(l.t("Back", "Wstecz")),
                )
                .on_hover_text("Alt+←");
            if back.clicked() {
                b.out = Some(Navigate::Back);
                restore_drawer = !back.clicked_by(egui::PointerButton::Primary);
            }
            if ui
                .add_enabled(
                    !self.nav.forward.is_empty(),
                    egui::Button::new(l.t("Forward", "Dalej")),
                )
                .on_hover_text("Alt+→")
                .clicked()
            {
                b.out = Some(Navigate::Forward)
            }
            if narrow {
                let browse = widgets::reveal_focus(ui.button(l.t("Browse", "Przeglądaj")))
                    .on_hover_text(l.t("Search research · Ctrl+K", "Szukaj w badaniach · Ctrl+K"));
                if restore_content && self.nav.current.document.is_none() {
                    browse.request_focus();
                }
                if browse.clicked() {
                    state.toggle_drawer(&mut self.drawer);
                }
            }
            ui.strong(b.title(&self.nav.current.node));
            for key in &self.nav.tabs {
                if let Some(d) = w.view.documents.get(key) {
                    let active = self.nav.current.document.as_ref() == Some(key);
                    let tab = ui.make_persistent_id(("tab", key));
                    let response = ui
                        .scope_builder(egui::UiBuilder::new().scope_id(tab), |ui| {
                            ui.selectable_label(active, b.label(d))
                        })
                        .inner;
                    if active && restore_content {
                        response.request_focus();
                    }
                    if response.clicked() {
                        b.out = Some(Navigate::Document(key.clone()));
                    }
                    if ui
                        .small_button("×")
                        .on_hover_text(l.t("Close", "Zamknij"))
                        .clicked()
                    {
                        b.out = Some(Navigate::Close(key.clone()))
                    }
                }
            }
        });
        let mut compare = None;
        let mut content = |ui: &mut Ui, b: &mut Board<'_>, lists: &mut lists::Lists| {
            let current = &b.nav.current;
            let key = (
                "content",
                &current.node,
                &current.document,
                current
                    .experiment
                    .as_ref()
                    .map(|experiment| (&experiment.id, &experiment.view)),
            );
            scroll(ui, key, |ui| {
                b.path_report(ui);
                if let Some(cmd) = self.reviews.display(ui, l, w) {
                    b.out = Some(cmd)
                }
                if let Some(d) = b
                    .nav
                    .current
                    .document
                    .as_ref()
                    .and_then(|k| w.view.documents.get(k))
                {
                    Board::document_title(ui, d);
                    match self.comparison_actions.show(
                        ui,
                        l,
                        current,
                        self.pending.is_none(),
                        &self.prefs,
                        &self.save_path,
                    ) {
                        Some(comparison_actions::Action::Compare(path)) => compare = Some(path),
                        Some(comparison_actions::Action::Changed)
                            if self.comparison.as_ref().is_some_and(|c| c.matches(current)) =>
                        {
                            self.comparison = None;
                        }
                        _ => {}
                    }
                    if self
                        .comparison
                        .as_ref()
                        .is_some_and(|c| c.matches(&b.nav.current) && c.show(ui, l))
                    {
                        self.comparison = None;
                        self.comparison_actions.closed(ui);
                    }
                    b.document(ui, d)
                } else {
                    let m = &w.manifest;
                    b.relationships(
                        ui,
                        relations::EntityKind::Study,
                        &format!("{}/{}/{}", m.lab_id, m.solution_id, b.nav.current.node),
                    );
                    let rows = lists.dashboard(w, &b.nav.current.node, &b.scope);
                    let mut shown = false;
                    for kind in layout::visible(
                        &w.manifest.widgets,
                        &self.prefs.hidden,
                        b.nav.current.experiment.is_some(),
                        self.basis != Basis::Previous,
                    ) {
                        let focus_heading = restore_dashboard && !shown;
                        shown = true;
                        ui.push_id(kind as u8, |ui| {
                            let title = if kind == Widget::Changes {
                                self.basis.title(l)
                            } else {
                                l.title(kind)
                            };
                            widgets::dashboard_card(ui, title, focus_heading, |ui| {
                                if kind == Widget::Changes && self.changes.is_none() {
                                    if self.basis == Basis::Unavailable {
                                        ui.weak(l.t(
                                            "Check the saved snapshot in Setup.",
                                            "Sprawdź zapis w konfiguracji.",
                                        ));
                                    } else {
                                        ui.weak(l.t("First load", "Pierwszy odczyt"));
                                    }
                                } else {
                                    b.widget(ui, kind, self.changes.as_ref(), rows);
                                }
                            });
                        });
                    }
                    if !shown && layout::empty(ui, l) {
                        layout::restore(&mut self.prefs.hidden, &w.manifest.widgets);
                        recovered_dashboard = true;
                        ui.ctx().request_repaint();
                    }
                }
                if narrow {
                    b.provenance(ui)
                }
            });
        };
        if narrow {
            if self.drawer {
                scroll(ui, "drawer", |ui| {
                    b.browser(ui, w, &mut self.query, &mut self.global, &mut self.lists)
                });
            } else {
                content(ui, &mut b, &mut self.lists)
            }
        } else {
            let size = ui.available_size();
            let side = (size.x * 0.24).clamp(212., 310.);
            ui.horizontal_top(|ui| {
                let mut pane = |width, f: &mut dyn FnMut(&mut Ui)| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, size.y),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_max_width(width);
                            f(ui);
                        },
                    );
                };
                pane(side, &mut |ui| {
                    scroll(ui, "browser", |ui| {
                        b.browser(ui, w, &mut self.query, &mut self.global, &mut self.lists)
                    })
                });
                pane(size.x - 2. * side - 18., &mut |ui| {
                    content(ui, &mut b, &mut self.lists)
                });
                pane(side, &mut |ui| {
                    scroll(ui, "provenance", |ui| b.provenance(ui))
                });
            });
        }
        state.search_field = b.browser_search;
        if state.search_field.is_some() {
            state.focus = b.browser_focus.take().map(Focus::Browser);
        }
        if recovered_dashboard {
            state.focus = Some(Focus::Dashboard);
        }
        if let Some(path) = compare {
            self.compare_archive(w, path);
        } else if let Some((selection, experiment)) = b.links {
            if let Err(e) = self.inspect_links(w, l, selection, experiment.as_deref()) {
                self.error(e)
            }
        } else if let Some(cmd) = b.out {
            let history_step = match cmd {
                Navigate::Back => Some(HistoryStep::Back { restore_drawer }),
                Navigate::Forward => Some(HistoryStep::Forward),
                _ => None,
            };
            let origin = b.history_origin.map(Focus::ExperimentHistory).or_else(|| {
                if narrow {
                    b.browser_origin.map(Focus::Browser)
                } else {
                    None
                }
            });
            let previous = self.nav.current.clone();
            if let Err(e) = self.nav.apply(w, cmd) {
                self.error(e)
            } else if previous != self.nav.current || history_step.is_none() {
                self.drawer = state.moved(&self.nav, previous, history_step, origin) && narrow;
                ui.ctx().request_repaint();
            }
        }
        ui.data_mut(|data| data.insert_temp(state_id, state));
    }
}
fn scroll(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, draw: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(ui, draw);
}

impl Board<'_> {
    fn title(&self, id: &str) -> String {
        self.w
            .manifest
            .nodes
            .iter()
            .find(|n| n.id == id)
            .map_or_else(|| id.to_owned(), |n| n.name.clone())
    }
    fn label(&self, d: &Document) -> String {
        format!("{} · {} · {}", d.id, self.title(&d.node), d.repo)
    }
    fn row(&mut self, ui: &mut Ui, key: &str) {
        self.document_row(ui, key, false);
    }

    fn document_row(&mut self, ui: &mut Ui, key: &str, browser: bool) {
        let d = &self.w.view.documents[key];
        let label = self.label(d);
        ui.push_id(key, |ui| {
            let selected = self.nav.current.document.as_deref() == Some(key);
            let command = Navigate::Document(key.to_owned());
            if browser {
                self.browser_action(
                    ui,
                    selected,
                    &label,
                    command,
                    BrowserTarget::Document(key.into()),
                );
            } else {
                action(ui, selected, &label, command, &mut self.out);
            }
            if let Some(title) = d.fields.get("title") {
                ui.weak(title);
            }
        });
    }
    fn browser(
        &mut self,
        ui: &mut Ui,
        w: &Arc<SolutionView>,
        q: &mut String,
        all: &mut bool,
        lists: &mut lists::Lists,
    ) {
        let l = self.l;
        card(ui, l.t("Research", "Badania"), |ui| {
            let mut seen = BTreeSet::new();
            let mut stack = vec![(&self.w.manifest.entry, 0)];
            while let Some((id, level)) = stack.pop() {
                let Some(n) = self.w.manifest.nodes.iter().find(|n| &n.id == id) else {
                    continue;
                };
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(level.min(5) as f32 * 9.);
                    self.browser_action(
                        ui,
                        self.nav.current.node == n.id && self.nav.current.document.is_none(),
                        &n.name,
                        Navigate::Node(n.id.clone()),
                        BrowserTarget::Study(n.id.clone()),
                    );
                });
                if seen.insert(id) {
                    stack.extend(n.children.iter().rev().map(|k| (k, level + 1)))
                }
            }
        });
        let search = widgets::reveal_focus(ui.add(
            egui::TextEdit::singleline(q)
                .hint_text(l.t("Search…", "Szukaj…"))
                .desired_width(f32::INFINITY),
        )).accessible_name(l.t("Search research", "Szukaj w badaniach")).on_hover_text(l.t(
            "Ctrl+K · Search documents, experiments, claims, studies, views, or exact sample IDs",
            "Ctrl+K · Szukaj dokumentów, eksperymentów, twierdzeń, badań, widoków lub dokładnego ID próbki",
        ));
        self.browser_search = Some(search.id);
        if self.browser_focus == Some(BrowserTarget::Search) {
            Self::restore_browser_focus(search.clone());
            self.browser_focus = None;
        }
        let scope_changed =
            widgets::reveal_focus(ui.checkbox(all, l.t("Whole solution", "Całe rozwiązanie")))
                .changed();
        if search.changed() || scope_changed {
            self.browser_focus = None;
        }
        let scope = if *all {
            &self.w.manifest.entry
        } else {
            &self.nav.current.node
        };
        let hits = match lists.search(ui.ctx(), w, scope, q) {
            lists::Status::Ready(hits) => hits,
            lists::Status::Searching => {
                ui.label(l.t("Searching research…", "Wyszukiwanie w badaniach…"));
                return;
            }
            lists::Status::Unavailable => {
                ui.label(l.t("Search unavailable", "Wyszukiwanie niedostępne"));
                if self.browser_focus.take().is_some() {
                    Self::restore_browser_focus(search);
                }
                return;
            }
        };
        if !self.w.manifest.experiments.is_empty() {
            let hits = &hits.experiments;
            ui.weak(format!(
                "{} · {}",
                l.t("Experiment results", "Wyniki eksperymentów"),
                hits.len()
            ));
            let page = ("experiment-results", scope, q.trim());
            if let Some(BrowserTarget::Experiment(id, view, sample)) = &self.browser_focus {
                if let Some(rank) = hits.iter().position(|hit| {
                    &hit.experiment == id && &hit.view == view && &hit.sample == sample
                }) {
                    widgets::show_item(ui, page, rank);
                }
            }
            let range = widgets::page_with_labels(
                ui,
                page,
                hits.len(),
                l.t("Previous experiments", "Poprzednie eksperymenty"),
                l.t("Next experiments", "Następne eksperymenty"),
            );
            for hit in &hits[range] {
                self.experiment_hit(ui, hit);
            }
        }
        let hits = &hits.documents;
        ui.weak(format!(
            "{} · {}",
            l.t("Documents", "Dokumenty"),
            hits.len()
        ));
        let page = (&scope, q.as_str());
        if let Some(BrowserTarget::Document(key)) = &self.browser_focus {
            if let Some(rank) = hits.iter().position(|hit| hit == key) {
                widgets::show_item(ui, page, rank);
            }
        }
        let range = widgets::page(ui, l, page, hits.len());
        for k in &hits[range] {
            self.document_row(ui, k, true);
        }
        if self.browser_focus.take().is_some() {
            Self::restore_browser_focus(search);
        }
    }

    fn experiment_hit(&mut self, ui: &mut Ui, hit: &lists::ExperimentHit) {
        use pulse::command::ExperimentFocus;

        let detail = hit.claim.as_ref().map_or_else(
            || hit.study.clone(),
            |claim| format!("{} · {claim}", hit.study),
        );
        let label = if let Some(sample) = &hit.sample {
            format!("{} · {} · {sample}", hit.experiment, hit.view)
        } else if hit.view.is_empty() {
            format!(
                "{} · {}",
                hit.experiment,
                self.l.t("Unavailable", "Niedostępny")
            )
        } else {
            format!("{} · {}", hit.experiment, hit.view)
        };
        let selected = self.nav.current.experiment.as_ref().is_some_and(|focus| {
            focus.id == hit.experiment && focus.view == hit.view && focus.sample == hit.sample
        });
        ui.push_id((&hit.experiment, &hit.view, &hit.sample), |ui| {
            self.browser_action(
                ui,
                selected,
                &label,
                Navigate::Experiment {
                    node: hit.node.clone(),
                    focus: ExperimentFocus {
                        id: hit.experiment.clone(),
                        view: hit.view.clone(),
                        sample: hit.sample.clone(),
                        rank: None,
                    },
                },
                BrowserTarget::Experiment(
                    hit.experiment.clone(),
                    hit.view.clone(),
                    hit.sample.clone(),
                ),
            );
            ui.weak(detail);
        });
    }

    fn browser_action(
        &mut self,
        ui: &mut Ui,
        selected: bool,
        label: &str,
        command: Navigate,
        target: BrowserTarget,
    ) {
        let response = widgets::reveal_focus(ui.selectable_label(selected, label));
        if self.browser_focus.as_ref() == Some(&target) {
            Self::restore_browser_focus(response.clone());
            self.browser_focus = None;
        }
        if response.clicked() {
            self.out = Some(command);
            self.browser_origin = Some(target);
        }
    }

    fn restore_browser_focus(response: egui::Response) {
        response.request_focus();
        response.scroll_to_me(None);
    }
}
