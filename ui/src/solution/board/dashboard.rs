use super::*;

impl Board<'_> {
    pub(super) fn widget(
        &mut self,
        ui: &mut Ui,
        kind: Widget,
        changes: Option<&Changes>,
        rows: &lists::Rows,
    ) {
        let l = self.l;
        match kind {
            Widget::Overview => {
                ui.horizontal_wrapped(|ui| {
                    metric(ui, l.t("Documents", "Dokumenty"), rows.unique.to_string());
                    metric(ui, l.t("Uses", "Użycia"), rows.uses.to_string());
                });
                let range =
                    widgets::page(ui, l, ("groups", &self.nav.current.node), rows.groups.len());
                for (k, group) in &rows.groups[range] {
                    ui.collapsing(format!("{} · {}", l.kind(k), group.len()), |ui| {
                        let range = widgets::page(ui, l, k, group.len());
                        for key in &group[range] {
                            self.row(ui, key);
                        }
                    });
                }
            }
            Widget::Measurements => {
                let experiments = self.experiments(ui);
                let range = widgets::page(
                    ui,
                    l,
                    ("measurements", &self.nav.current.node),
                    rows.measurements.len(),
                );
                for (id, scoped) in &rows.measurements[range] {
                    let uses = &self.w.view.consumers[id];
                    ui.weak(id);
                    if let Some((measurement, stats)) = self.w.view.series_with_stats(id) {
                        widgets::summary(ui, l, measurement, stats);
                    }
                    if uses.len() > 1 {
                        ui.colored_label(
                            theme::AMBER(),
                            format!(
                                "{} · {}",
                                l.t("Shared measurement", "Wspólny pomiar"),
                                uses.len()
                            ),
                        );
                    }
                    let range =
                        widgets::page(ui, l, ("uses", &self.nav.current.node, id), scoped.len());
                    for key in &scoped[range] {
                        self.row(ui, key)
                    }
                }
                if rows.measurements.is_empty() && !experiments {
                    ui.weak(l.t("No linked measurements", "Brak powiązanych pomiarów"));
                }
            }
            Widget::Queue | Widget::Timeline => {
                let docs = if kind == Widget::Queue {
                    &rows.queue
                } else {
                    &rows.timeline
                };
                if docs.is_empty() {
                    ui.weak("—");
                }
                let range = widgets::page(ui, l, ("events", &self.nav.current.node), docs.len());
                for key in &docs[range] {
                    let d = &self.w.view.documents[key];
                    ui.horizontal_wrapped(|ui| {
                        for k in ["date", "status"] {
                            if let Some(v) = d.fields.get(k) {
                                ui.weak(v);
                            }
                        }
                    });
                    self.row(ui, key);
                }
            }
            Widget::Dependencies => {
                for r in &self.w.manifest.repositories {
                    if !self
                        .w
                        .manifest
                        .uses(&r.id)
                        .any(|(n, _)| self.scope.contains(&n.id))
                    {
                        continue;
                    }
                    ui.strong(&r.name);
                    for (n, b) in self.w.manifest.uses(&r.id) {
                        action(
                            ui,
                            false,
                            &format!("{}  ·  {} / {}", n.name, l.role(b.role), b.root),
                            Navigate::Node(n.id.clone()),
                            &mut self.out,
                        );
                    }
                }
            }
            Widget::Changes => {
                if let Some(c) = changes {
                    if c.manifest_changed {
                        ui.label(l.t("Manifest changed", "Zmieniony opis"));
                    }
                    ui.label(format!(
                        "{} · {}",
                        l.t("Sources", "Źródła"),
                        c.repositories.len()
                    ));
                    for id in &c.repositories {
                        let files = &c.files[id];
                        ui.collapsing(format!("{id} · {}", files.len()), |ui| {
                            let range = widgets::page(ui, l, id, files.len());
                            for path in &files[range] {
                                ui.monospace(path);
                            }
                        });
                    }
                    for id in &c.affected {
                        if self.scope.contains(id) {
                            action(
                                ui,
                                false,
                                &self.title(id),
                                Navigate::Node(id.clone()),
                                &mut self.out,
                            );
                            let reasons = &c.reasons[id];
                            let range = widgets::page(ui, l, ("impact", id), reasons.len());
                            for reason in &reasons[range] {
                                match reason {
                                    Impact::BindingsChanged => {
                                        ui.weak(l.t(
                                            "Source bindings changed",
                                            "Zmienione powiązania źródeł",
                                        ));
                                    }
                                    Impact::Input { repo, path } => {
                                        ui.monospace(format!("{repo}/{path}"));
                                        let direct = format!(
                                            "{}/{id}/{repo}/{path}",
                                            self.w.manifest.lab_id
                                        );
                                        if self.w.view.documents.contains_key(&direct) {
                                            self.row(ui, &direct);
                                        }
                                        if let Some(keys) =
                                            self.w.view.consumers.get(&format!("{repo}/{path}"))
                                        {
                                            for key in keys
                                                .iter()
                                                .filter(|k| self.w.view.documents[*k].node == *id)
                                            {
                                                self.row(ui, key);
                                            }
                                        }
                                    }
                                    Impact::Availability { repo, available } => {
                                        let state = if *available {
                                            l.t("available", "dostępne")
                                        } else {
                                            l.t("unavailable", "niedostępne")
                                        };
                                        ui.weak(format!("{repo} · {state}"));
                                    }
                                }
                            }
                        } else if self.nav.current.node == self.w.manifest.entry {
                            ui.weak(format!(
                                "{} · {id}",
                                l.t("Removed study", "Usunięte badanie")
                            ));
                        }
                    }
                }
            }
        }
    }
}
