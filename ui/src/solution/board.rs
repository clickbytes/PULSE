mod dashboard;
mod document;
mod experiments;
mod provenance;
mod relationships;
use super::*;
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
    scope: BTreeSet<String>,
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
        let history_focus = ui.make_persistent_id("solution-history-focus");
        let restore_focus =
            ui.data_mut(|d| d.remove_temp::<bool>(history_focus).unwrap_or_default());
        let mut b = Board {
            graph: self.reviews.graph(w),
            routes: &mut self.routes,
            lineage: &mut self.lineage,
            w,
            l,
            nav: &self.nav,
            out: super::navigation::history_shortcut(ui),
            scope: w.manifest.scope(&self.nav.current.node),
        };
        let narrow = ui.available_width() < crate::NARROW_WIDTH;
        ui.horizontal_wrapped(|ui| {
            let back = ui
                .add_enabled(
                    !self.nav.history.is_empty(),
                    egui::Button::new(l.t("Back", "Wstecz")),
                )
                .on_hover_text("Alt+←");
            if back.clicked() {
                b.out = Some(Navigate::Back)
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
            if narrow && ui.button(l.t("Browse", "Przeglądaj")).clicked() {
                self.drawer = !self.drawer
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
                    if active && restore_focus {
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
        let scroll = |ui: &mut Ui, id: &str, f: &mut dyn FnMut(&mut Ui)| {
            egui::ScrollArea::vertical()
                .id_salt(id)
                .auto_shrink([false, false])
                .show(ui, f);
        };
        let mut content = |ui: &mut Ui, b: &mut Board<'_>, lists: &mut lists::Lists| {
            let key = b
                .nav
                .current
                .document
                .as_deref()
                .unwrap_or(&b.nav.current.node);
            scroll(ui, key, &mut |ui| {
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
                    if self
                        .comparison
                        .as_ref()
                        .is_some_and(|c| c.matches(&b.nav.current) && c.show(ui, l))
                    {
                        self.comparison = None;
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
                    let kinds = if w.manifest.widgets.is_empty() {
                        Widget::ALL.as_slice()
                    } else {
                        w.manifest.widgets.as_slice()
                    };
                    let pinned = b.nav.current.experiment.is_some();
                    let priority = [
                        pinned.then_some(Widget::Measurements),
                        (self.basis != Basis::Previous).then_some(Widget::Changes),
                    ];
                    let order = priority.into_iter().flatten().chain(
                        kinds
                            .iter()
                            .copied()
                            .filter(|k| !priority.contains(&Some(*k))),
                    );
                    for kind in order {
                        if self.prefs.hidden.contains(&kind)
                            && !(kind == Widget::Measurements && pinned)
                        {
                            continue;
                        }
                        ui.push_id(kind as u8, |ui| {
                            let title = if kind == Widget::Changes {
                                self.basis.title(l)
                            } else {
                                l.title(kind)
                            };
                            card(ui, title, |ui| {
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
                }
                if narrow {
                    b.provenance(ui)
                }
            });
        };
        if narrow {
            if self.drawer {
                scroll(ui, "drawer", &mut |ui| {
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
                    scroll(ui, "browser", &mut |ui| {
                        b.browser(ui, w, &mut self.query, &mut self.global, &mut self.lists)
                    })
                });
                pane(size.x - 2. * side - 18., &mut |ui| {
                    content(ui, &mut b, &mut self.lists)
                });
                pane(side, &mut |ui| {
                    scroll(ui, "provenance", &mut |ui| b.provenance(ui))
                });
            });
        }
        if let Some(cmd) = b.out {
            self.drawer = false;
            let moved_in_history = matches!(cmd, Navigate::Back | Navigate::Forward);
            let previous = moved_in_history.then(|| self.nav.current.clone());
            if let Err(e) = self.nav.apply(w, cmd) {
                self.error(e)
            } else if previous.is_some_and(|location| location != self.nav.current) {
                ui.data_mut(|d| d.insert_temp(history_focus, true));
                ui.ctx().request_repaint();
            }
        }
    }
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
        let d = &self.w.view.documents[key];
        let label = self.label(d);
        ui.push_id(key, |ui| {
            action(
                ui,
                self.nav.current.document.as_deref() == Some(key),
                &label,
                Navigate::Document(key.to_owned()),
                &mut self.out,
            );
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
                    action(
                        ui,
                        self.nav.current.node == n.id && self.nav.current.document.is_none(),
                        &n.name,
                        Navigate::Node(n.id.clone()),
                        &mut self.out,
                    );
                });
                if seen.insert(id) {
                    stack.extend(n.children.iter().rev().map(|k| (k, level + 1)))
                }
            }
        });
        let search = ui.add(
            egui::TextEdit::singleline(q)
                .hint_text(l.t("Search…", "Szukaj…"))
                .desired_width(f32::INFINITY),
        );
        if !self.w.manifest.experiments.is_empty() {
            search.on_hover_text(l.t(
                "Search experiment, claim, study, view, or exact sample ID",
                "Szukaj eksperymentu, twierdzenia, badania, widoku lub dokładnego ID próbki",
            ));
        }
        ui.checkbox(all, l.t("Whole solution", "Całe rozwiązanie"));
        let scope = if *all {
            &self.w.manifest.entry
        } else {
            &self.nav.current.node
        };
        if !self.w.manifest.experiments.is_empty() {
            let hits = lists.experiments(w, scope, q);
            ui.weak(format!(
                "{} · {}",
                l.t("Experiment results", "Wyniki eksperymentów"),
                hits.len()
            ));
            let range = widgets::page_with_labels(
                ui,
                ("experiment-results", scope, q.trim()),
                hits.len(),
                l.t("Previous experiments", "Poprzednie eksperymenty"),
                l.t("Next experiments", "Następne eksperymenty"),
            );
            for hit in &hits[range] {
                self.experiment_hit(ui, hit);
            }
        }
        let hits = lists.search(self.w, scope, q);
        ui.weak(format!(
            "{} · {}",
            l.t("Documents", "Dokumenty"),
            hits.len()
        ));
        let range = widgets::page(ui, l, (&scope, q.as_str()), hits.len());
        for k in &hits[range] {
            self.row(ui, k)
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
            action(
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
                &mut self.out,
            );
            ui.weak(detail);
        });
    }
}
