mod dashboard;
mod document;
mod provenance;
use super::*;
use std::collections::BTreeSet;
use widgets::{action, card, identifier, metric, series, Lang};

struct Board<'a> {
    w: &'a SolutionView,
    l: Lang,
    nav: &'a Navigation,
    out: Option<Navigate>,
    scope: BTreeSet<String>,
}
impl Studio {
    pub(super) fn board(&mut self, ui: &mut Ui, l: Lang, w: &SolutionView) {
        let mut b = Board {
            w,
            l,
            nav: &self.nav,
            out: None,
            scope: w.manifest.scope(&self.nav.current.node),
        };
        let narrow = ui.available_width() < crate::NARROW_WIDTH;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !self.nav.history.is_empty(),
                    egui::Button::new(l.t("Back", "Wstecz")),
                )
                .clicked()
            {
                b.out = Some(Navigate::Back)
            }
            if narrow && ui.button(l.t("Browse", "Przeglądaj")).clicked() {
                self.drawer = !self.drawer
            }
            ui.strong(b.title(&self.nav.current.node));
            for key in &self.nav.tabs {
                if let Some(d) = w.view.documents.get(key) {
                    action(
                        ui,
                        self.nav.current.document.as_ref() == Some(key),
                        &b.label(d),
                        Navigate::Document(key.clone()),
                        &mut b.out,
                    );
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
        let content = |ui: &mut Ui, b: &mut Board<'_>| {
            let key = b
                .nav
                .current
                .document
                .as_deref()
                .unwrap_or(&b.nav.current.node);
            scroll(ui, key, &mut |ui| {
                if let Some(d) = b
                    .nav
                    .current
                    .document
                    .as_ref()
                    .and_then(|k| w.view.documents.get(k))
                {
                    b.document(ui, d)
                } else {
                    let kinds = if w.manifest.widgets.is_empty() {
                        Widget::ALL.as_slice()
                    } else {
                        w.manifest.widgets.as_slice()
                    };
                    for &kind in kinds {
                        if self.prefs.hidden.contains(&kind) {
                            continue;
                        }
                        ui.push_id(kind as u8, |ui| {
                            card(ui, l.title(kind), |ui| {
                                b.widget(ui, kind, self.changes.as_ref())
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
                    b.browser(ui, &mut self.query, &mut self.global)
                });
            } else {
                content(ui, &mut b)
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
                        b.browser(ui, &mut self.query, &mut self.global)
                    })
                });
                pane(size.x - 2. * side - 18., &mut |ui| content(ui, &mut b));
                pane(side, &mut |ui| {
                    scroll(ui, "provenance", &mut |ui| b.provenance(ui))
                });
            });
        }
        if let Some(cmd) = b.out {
            self.drawer = false;
            if let Err(e) = self.nav.apply(w, cmd) {
                self.error(e)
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
    fn browser(&mut self, ui: &mut Ui, q: &mut String, all: &mut bool) {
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
        ui.add(
            egui::TextEdit::singleline(q)
                .hint_text(l.t("Search…", "Szukaj…"))
                .desired_width(f32::INFINITY),
        );
        ui.checkbox(all, l.t("Whole solution", "Całe rozwiązanie"));
        let scope = if *all {
            self.w.manifest.scope(&self.w.manifest.entry)
        } else {
            self.scope.clone()
        };
        let hits = self.w.view.search(&scope, q);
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
}
