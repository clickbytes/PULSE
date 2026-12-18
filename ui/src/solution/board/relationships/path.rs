use super::*;

impl Board<'_> {
    pub(in crate::solution::board) fn path_report(&mut self, ui: &mut Ui) {
        if self.routes.from.is_none() {
            return;
        }
        let l = self.l;
        let panel = ui.group(|ui| {
            self.routes.controls(ui, l);
            let report = match self.routes.result.as_ref() {
                None => return,
                Some(Ok(report)) => report.clone(),
                Some(Err(error)) => {
                    ui.colored_label(theme::AMBER(), error.to_string());
                    return;
                }
            };
            identifier(ui, l.t("To", "Do"), &report.to.key);
            ui.strong(match report.outcome {
                PathOutcome::Found => format!(
                    "{} · {}",
                    l.t("Path found", "Znaleziono ścieżkę"),
                    report.steps.len()
                ),
                PathOutcome::Limited => l
                    .t("Search limit reached", "Osiągnięto limit wyszukiwania")
                    .into(),
                PathOutcome::NoPath => l
                    .t(
                        "No path in the filtered index",
                        "Brak ścieżki w przefiltrowanym indeksie",
                    )
                    .into(),
                PathOutcome::Cancelled => l.t("Search cancelled", "Anulowano wyszukiwanie").into(),
            });
            let s = &report.stats;
            ui.weak(format!(
                "{} {} · {} {} · {} {} · {} {}",
                s.discovered,
                l.t("nodes", "węzłów"),
                s.examined,
                l.t("edges checked", "sprawdzonych relacji"),
                s.known_filtered,
                l.t("filtered out", "odfiltrowanych"),
                s.known_unexamined,
                l.t("known unchecked", "znanych niesprawdzonych")
            ));
            if !self.w.view.unavailable.is_empty() || !self.w.view.problems.is_empty() {
                ui.colored_label(
                    theme::AMBER(),
                    l.t(
                        "Partial index · see provenance",
                        "Niepełny indeks · sprawdź pochodzenie",
                    ),
                );
            }
            for limit in &report.limits {
                let (label, value) = match limit {
                    PathLimit::Nodes => {
                        (l.t("Node budget", "Limit węzłów"), report.options.max_nodes)
                    }
                    PathLimit::Edges => (
                        l.t("Edge budget", "Limit relacji"),
                        report.options.max_edges,
                    ),
                    PathLimit::Depth => (
                        l.t("Depth limit", "Limit głębokości"),
                        report.options.max_depth,
                    ),
                };
                ui.label(format!("{label} · {value}"));
            }
            for (i, step) in report.steps.iter().enumerate() {
                let edge = &step.edge;
                let other = neighbor(edge, step.direction);
                ui.push_id((i, edge_key(edge)), |ui| {
                    ui.strong(format!(
                        "{}. {}",
                        i + 1,
                        caption(
                            l,
                            Category {
                                direction: step.direction,
                                kind: edge.kind()
                            }
                        )
                    ));
                    self.endpoint_row(ui, other);
                    let details = ui.collapsing(l.t("Step details", "Szczegóły kroku"), |ui| {
                        self.inspect_relationship(ui, edge, step.direction)
                    });
                    widgets::reveal_focus(details.header_response);
                });
            }
        });
        if std::mem::take(&mut self.routes.reveal) {
            panel.response.scroll_to_me(Some(egui::Align::TOP));
        }
        ui.separator();
    }
}
