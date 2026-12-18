use super::*;

impl Board<'_> {
    pub(super) fn widget(&mut self, ui: &mut Ui, kind: Widget, changes: Option<&Changes>) {
        let l = self.l;
        let mut docs: Vec<_> = self
            .w
            .view
            .documents
            .iter()
            .filter(|(_, d)| self.scope.contains(&d.node))
            .collect();
        match kind {
            Widget::Overview => {
                let unique: BTreeSet<_> = docs.iter().map(|(_, d)| (&d.repo, &d.path)).collect();
                ui.horizontal_wrapped(|ui| {
                    metric(ui, l.t("Documents", "Dokumenty"), unique.len().to_string());
                    metric(ui, l.t("Uses", "Użycia"), docs.len().to_string());
                });
                let mut groups = std::collections::BTreeMap::new();
                for (key, d) in docs {
                    groups
                        .entry(self.w.manifest.group_by.value(d))
                        .or_insert_with(Vec::new)
                        .push(key);
                }
                for (k, group) in groups {
                    ui.collapsing(format!("{} · {}", l.kind(k), group.len()), |ui| {
                        let range = widgets::page(ui, l, k, group.len());
                        for key in &group[range] {
                            self.row(ui, key);
                        }
                    });
                }
            }
            Widget::Measurements => {
                let keys: BTreeSet<_> = docs
                    .iter()
                    .filter_map(|(_, d)| d.measurement.as_ref())
                    .collect();
                for id in keys {
                    let uses = &self.w.view.consumers[id];
                    ui.weak(id);
                    widgets::summary(ui, l, &self.w.view.series[id]);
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
                    for key in uses {
                        if self.scope.contains(&self.w.view.documents[key].node) {
                            self.row(ui, key)
                        }
                    }
                }
                if !docs.iter().any(|(_, d)| d.measurement.is_some()) {
                    ui.weak(l.t("No linked measurements", "Brak powiązanych pomiarów"));
                }
            }
            Widget::Queue | Widget::Timeline => {
                docs.retain(|(_, d)| {
                    if kind == Widget::Queue {
                        d.kind == "tasks"
                    } else {
                        matches!(d.kind.as_str(), "iterations" | "decisions")
                    }
                });
                docs.sort_by_key(|(_, d)| d.fields.get("date"));
                if docs.is_empty() {
                    ui.weak("—");
                }
                for (key, d) in docs {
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
