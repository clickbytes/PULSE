//! A bounded view of the same directed edge sets returned by the CLI.
mod graph;
mod path;

use super::*;
use pulse::solution::relations::*;

pub(super) fn relation_word(l: Lang, kind: RelationKind) -> &'static str {
    match kind {
        RelationKind::Contains => l.t("Membership", "Przynależność"),
        RelationKind::Mention => l.t("Mention", "Wzmianka"),
        RelationKind::AmbiguousMention => l.t("Ambiguous mention", "Niejednoznaczna wzmianka"),
        RelationKind::MeasurementLineage => l.t("Measurement", "Pomiar"),
        RelationKind::Evidence(role) | RelationKind::CircularEvidence(role) => match role {
            EvidenceRole::Challenges => l.t("Challenges", "Podważa"),
            EvidenceRole::Supports => l.t("Supports", "Wspiera"),
            EvidenceRole::Inconclusive => l.t("Inconclusive", "Nierozstrzygające"),
            EvidenceRole::OutsideScope => l.t("Outside scope", "Poza zakresem"),
        },
    }
}

fn caption(l: Lang, c: Category) -> String {
    let dir = match c.direction {
        Direction::Outgoing => l.t("To", "Do"),
        Direction::Incoming => l.t("From", "Od"),
    };
    let label = relation_word(l, c.kind);
    if matches!(c.kind, RelationKind::CircularEvidence(_)) {
        format!("{dir} · {} · {label}", l.t("Circular", "Cykl"))
    } else {
        format!("{dir} · {label}")
    }
}

impl Board<'_> {
    pub(super) fn relationships(&mut self, ui: &mut Ui, kind: EntityKind, key: &str) {
        self.relationships_view(ui, kind, key, false);
    }

    pub(super) fn relationships_page(&mut self, ui: &mut Ui, kind: EntityKind, key: &str) {
        self.relationships_view(ui, kind, key, true);
    }

    fn relationships_view(&mut self, ui: &mut Ui, kind: EntityKind, key: &str, page: bool) {
        let graph = self.graph;
        let Some(endpoint) = graph.endpoints(kind, key).next() else {
            return;
        };
        let Some(counts) = graph.neighbors(endpoint, None, 0, 0) else {
            return;
        };
        // A fold with nothing in it says nothing; a page opened for the links still says zero.
        if counts.total == 0 && !page {
            return;
        }
        let l = self.l;
        let label = match kind {
            EntityKind::Study => l.t("Study relationships", "Relacje badania"),
            EntityKind::Document => l.t("Relationships", "Relacje"),
            EntityKind::Measurement => l.t("Measurement relationships", "Relacje pomiaru"),
        };
        ui.push_id(("links", kind as u8, key, &endpoint.revision), |ui| {
            egui::CollapsingHeader::new(format!("{label} · {}", counts.total))
                .default_open(page)
                .show(ui, |ui| {
                    if !self.w.view.unavailable.is_empty() || !self.w.view.problems.is_empty() {
                        ui.colored_label(
                            theme::AMBER(),
                            if self.w.view.unavailable.is_empty() {
                                l.t(
                                    "Source warnings · see provenance",
                                    "Ostrzeżenia dotyczące źródeł · sprawdź pochodzenie",
                                )
                            } else {
                                l.t(
                                    "Partial index · see provenance",
                                    "Niepełny indeks · sprawdź pochodzenie",
                                )
                            },
                        );
                    }
                    self.routes.selector(ui, l, endpoint);
                    let id = ui.make_persistent_id("category");
                    let mut filter = ui.data(|d| d.get_temp::<Category>(id));
                    if !counts.categories.iter().any(|g| Some(g.category) == filter) {
                        filter = None;
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut filter, None, l.t("All", "Wszystkie"));
                        for group in &counts.categories {
                            ui.selectable_value(
                                &mut filter,
                                Some(group.category),
                                format!("{} · {}", caption(l, group.category), group.total),
                            );
                        }
                    });
                    ui.data_mut(|d| {
                        if let Some(c) = filter {
                            d.insert_temp(id, c);
                        } else {
                            d.remove::<Category>(id)
                        }
                    });
                    let mode = ui.make_persistent_id("relationship-view");
                    let mut graph_mode = ui.data(|d| d.get_temp::<bool>(mode)).unwrap_or(page);
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut graph_mode, false, l.t("Table", "Tabela"));
                        ui.selectable_value(&mut graph_mode, true, l.t("Graph", "Graf"));
                    });
                    ui.data_mut(|d| d.insert_temp(mode, graph_mode));
                    let matching: usize = counts
                        .categories
                        .iter()
                        .filter(|group| filter.is_none_or(|f| f == group.category))
                        .map(|group| group.total)
                        .sum();
                    ui.weak(format!(
                        "{matching} / {} {}",
                        counts.total,
                        l.t("relationships match the filter", "relacji pasuje do filtra"),
                    ));
                    let selection = ui.make_persistent_id("inspected-relationship");
                    let mut inspected =
                        ui.data(|d| d.get_temp::<(Direction, Relationship)>(selection));
                    let mut selected_visible = false;
                    let mut inspect_requested = false;
                    for group in &counts.categories {
                        let c = group.category;
                        if filter.is_some_and(|f| f != c) {
                            continue;
                        }
                        ui.separator();
                        ui.strong(caption(l, c));
                        let category_key = format!("{c:?}");
                        let range = widgets::page(ui, l, &category_key, group.total);
                        let Some(slice) =
                            graph.neighbors(endpoint, Some(c), range.start, range.len())
                        else {
                            continue;
                        };
                        ui.weak(format!(
                            "{}–{} / {}",
                            range.start + 1,
                            range.end,
                            group.total
                        ));
                        let rows = &slice
                            .categories
                            .iter()
                            .find(|group| group.category == c)
                            .expect("category came from this index")
                            .rows;
                        let clicked = if graph_mode {
                            let focus = self.endpoint_name(endpoint);
                            graph::show(ui, l, &focus, c, rows, inspected.as_ref(), |end| {
                                self.endpoint_name(end)
                            })
                        } else {
                            let mut clicked = None;
                            for edge in rows {
                                let row = ui
                                    .push_id(("edge", &category_key, edge_key(edge)), |ui| {
                                        self.relationship_row(ui, c, edge)
                                    });
                                if row.inner {
                                    clicked = Some(edge.as_ref());
                                }
                            }
                            clicked
                        };
                        if let Some(edge) = clicked {
                            inspected = Some((c.direction, edge.clone()));
                            inspect_requested = true;
                        }
                        selected_visible |= inspected.as_ref().is_some_and(|(direction, edge)| {
                            *direction == c.direction && rows.iter().any(|row| row.as_ref() == edge)
                        });
                    }
                    if let Some((direction, edge)) = inspected.filter(|_| selected_visible) {
                        if inspect_requested {
                            ui.scroll_to_cursor(Some(egui::Align::Min));
                        }
                        self.inspect_relationship(ui, &edge, direction);
                        ui.data_mut(|d| d.insert_temp(selection, (direction, edge)));
                    } else {
                        ui.data_mut(|d| d.remove::<(Direction, Relationship)>(selection));
                    }
                });
        });
    }

    fn relationship_row(&mut self, ui: &mut Ui, category: Category, edge: &Relationship) -> bool {
        let l = self.l;
        let other = neighbor(edge, category.direction);
        self.endpoint_row(ui, other);
        identifier(ui, l.t("Revision", "Wersja"), &other.revision);
        let label = l.t("Inspect edge", "Sprawdź relację");
        let name = self.endpoint_name(other);
        let inspect = ui.small_button(label).on_hover_text(&name);
        inspect.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                ui.is_enabled(),
                format!("{label} · {} · {name}", caption(l, category)),
            )
        });
        if let Origin::Assessed {
            author,
            reason,
            review,
            reviewer,
            ..
        } = &edge.origin
        {
            ui.label(reason);
            ui.weak(format!(
                "{author} · {review:?} · {}",
                reviewer.as_deref().unwrap_or("—")
            ));
        }
        if let Origin::Journal { entry } = &edge.origin {
            ui.label(&entry.reason);
            ui.weak(format!(
                "#{} · {} → {}",
                entry.sequence, entry.author, entry.reviewer
            ));
        }
        inspect.clicked()
    }

    fn endpoint_name(&self, end: &Endpoint) -> String {
        match end.kind {
            EntityKind::Study => end
                .key
                .rsplit_once('/')
                .map_or_else(|| end.key.clone(), |(_, id)| self.title(id)),
            EntityKind::Document => self
                .w
                .view
                .documents
                .get(&end.key)
                .map_or_else(|| end.key.clone(), |d| self.label(d)),
            EntityKind::Measurement => end.key.clone(),
        }
    }

    fn endpoint_row(&mut self, ui: &mut Ui, end: &Endpoint) {
        match end.kind {
            EntityKind::Study if end.revision == self.w.receipt.manifest_hash => {
                if let Some((_, node)) = end.key.rsplit_once('/') {
                    if self.w.manifest.nodes.iter().any(|n| n.id == node) {
                        action(
                            ui,
                            false,
                            &self.title(node),
                            Navigate::Node(node.into()),
                            &mut self.out,
                        );
                        return;
                    }
                }
            }
            EntityKind::Document => {
                if let Some(doc) = self.w.view.documents.get(&end.key) {
                    if self
                        .w
                        .receipt
                        .versions
                        .get(&doc.repo)
                        .is_some_and(|version| version.revision == end.revision)
                    {
                        self.row(ui, &end.key);
                        return;
                    }
                }
            }
            EntityKind::Measurement => {
                ui.monospace(&end.key);
                return;
            }
            _ => {}
        }
        ui.label(self.endpoint_name(end));
        ui.weak(self.l.t(
            "Endpoint revision unavailable",
            "Wersja punktu relacji niedostępna",
        ));
    }

    fn inspect_relationship(&mut self, ui: &mut Ui, edge: &Relationship, direction: Direction) {
        let l = self.l;
        card(
            ui,
            l.t("Relationship details", "Szczegóły relacji"),
            |ui| {
                ui.strong(caption(
                    l,
                    Category {
                        direction,
                        kind: edge.kind(),
                    },
                ));
                for (name, endpoint) in [
                    (l.t("Source", "Źródło"), &edge.source),
                    (l.t("Target", "Cel"), &edge.target),
                ] {
                    ui.push_id(name, |ui| {
                        ui.weak(name);
                        self.endpoint_row(ui, endpoint);
                        identifier(ui, l.t("Revision", "Wersja"), &endpoint.revision);
                    });
                }
                match &edge.origin {
                    Origin::Contains => {
                        ui.label(l.t(
                            "Document membership in the study",
                            "Przynależność dokumentu do badania",
                        ));
                    }
                    Origin::Mention { alias, ambiguous } => {
                        ui.label(format!(
                            "{} · {alias}",
                            l.t("Mentioned identifier", "Identyfikator wzmianki")
                        ));
                        if *ambiguous {
                            ui.weak(l.t(
                                "Multiple endpoints match this mention",
                                "Wzmianka pasuje do wielu punktów relacji",
                            ));
                        }
                    }
                    Origin::MeasurementLineage => {
                        ui.label(l.t(
                            "Measurement input declared by the document",
                            "Pomiar wskazany jako wejście w dokumencie",
                        ));
                    }
                    Origin::Journal { entry } => {
                        if !entry.circular_basis.is_empty() {
                            ui.colored_label(
                                theme::AMBER(),
                                l.t(
                                    "Circular basis. Inspect the cycle in the journal.",
                                    "Cykliczna podstawa oceny. Sprawdź cykl w dzienniku.",
                                ),
                            );
                        }
                        identifier(ui, l.t("Recorded assessment", "Zapisana ocena"), &entry.id);
                        ui.label(&entry.reason);
                        ui.weak(format!(
                            "#{} · {} → {} · Unix UTC {}",
                            entry.sequence, entry.author, entry.reviewer, entry.occurred_at
                        ));
                        ui.label(l.t("Joint basis", "Wspólna podstawa oceny"));
                        let range = widgets::page(ui, l, ("basis", &entry.id), entry.basis.len());
                        for input in &entry.basis[range] {
                            identifier(ui, &self.endpoint_name(input), &input.revision);
                        }
                    }
                    Origin::Assessed {
                        id,
                        author,
                        reason,
                        basis,
                        reviewer,
                        review,
                        ..
                    } => {
                        identifier(ui, l.t("Assessment", "Ocena"), id);
                        ui.label(reason);
                        ui.weak(format!(
                            "{author} · {review:?} · {}",
                            reviewer.as_deref().unwrap_or("—")
                        ));
                        for input in basis {
                            identifier(ui, &self.endpoint_name(input), &input.revision);
                        }
                    }
                }
            },
        );
    }
}

fn neighbor(edge: &Relationship, direction: Direction) -> &Endpoint {
    match direction {
        Direction::Outgoing => &edge.target,
        Direction::Incoming => &edge.source,
    }
}

fn edge_key(edge: &Relationship) -> impl egui::AsIdSalt + '_ {
    let distinct = match &edge.origin {
        Origin::Journal { entry } => &entry.id,
        Origin::Assessed { id, .. } => id.as_str(),
        Origin::Mention { alias, .. } => alias.as_str(),
        _ => "",
    };
    (
        &edge.source.key,
        &edge.source.revision,
        &edge.target.key,
        &edge.target.revision,
        distinct,
    )
}
