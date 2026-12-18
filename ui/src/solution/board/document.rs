use super::*;
use pulse::solution::Mention;

impl Board<'_> {
    pub(super) fn document_title(ui: &mut Ui, d: &Document) {
        crate::widgets::record_title(ui, d.fields.get("title").unwrap_or(&d.id));
        ui.weak(format!("{} / {}", d.repo, d.path));
    }

    pub(super) fn document(&mut self, ui: &mut Ui, d: &Document) {
        let l = self.l;
        if self.has_editorial {
            self.links =
                inbox::actions(ui, l, d.kind == "claims", self.nav.current.sample.is_some())
                    .map(|kind| (kind, None));
        }
        if let Some(key) = self.nav.current.document.as_deref() {
            self.relationships(ui, relations::EntityKind::Document, key);
        }
        if let Some((key, (measurement, stats))) = d
            .measurement
            .as_ref()
            .and_then(|key| self.w.view.series_with_stats(key).map(|pair| (key, pair)))
        {
            card(ui, key, |ui| {
                series(
                    ui,
                    l,
                    measurement,
                    stats,
                    self.nav.current.sample.as_deref(),
                    &mut self.out,
                );
                let uses = &self.w.view.consumers[key];
                self.relationships(ui, relations::EntityKind::Measurement, key);
                if uses.len() > 1 {
                    ui.colored_label(
                        theme::AMBER(),
                        l.t(
                            "Shared measurement · not independent evidence",
                            "Wspólny pomiar · brak niezależności danych",
                        ),
                    );
                    for k in uses {
                        if self.nav.current.document.as_ref() != Some(k) {
                            self.row(ui, k)
                        }
                    }
                }
            });
        } else if let Some(key) = d.fields.get("measurement") {
            ui.colored_label(
                theme::AMBER(),
                format!("{} · {key}", l.t("Unavailable", "Niedostępne")),
            );
        }
        if !d.fields.is_empty() {
            card(ui, l.t("Metadata", "Metadane"), |ui| {
                for (k, v) in &d.fields {
                    ui.horizontal_wrapped(|ui| {
                        ui.weak(l.kind(k));
                        ui.label(v);
                    });
                }
            });
        }
        let body = d
            .raw
            .split_once("\n---")
            .map(|(_, b)| b.trim())
            .filter(|_| !d.fields.is_empty())
            .unwrap_or(&d.raw);
        for line in body.lines() {
            if let Some(h) = line.strip_prefix("## ") {
                crate::widgets::section_caption(ui, h);
            } else if !line.is_empty() {
                ui.label(line);
            }
        }
        if !d.links.is_empty() {
            card(ui, l.t("Mentions", "Wzmianki"), |ui| {
                let range = widgets::page_with_labels(
                    ui,
                    ("mention-page", &d.node, &d.repo, &d.path),
                    d.links.len(),
                    l.t("Previous mentions", "Poprzednie wzmianki"),
                    l.t("Next mentions", "Następne wzmianki"),
                );
                ui.weak(format!(
                    "{}–{} / {} {}",
                    range.start + 1,
                    range.end,
                    d.links.len(),
                    l.t("mentions", "wzmianek"),
                ));
                for (alias, mention) in d.links.iter().skip(range.start).take(range.len()) {
                    match mention {
                        Mention::Missing => {
                            ui.weak(format!("{alias} · {}", l.t("Unavailable", "Niedostępne")));
                        }
                        Mention::Resolved { key } => self.row(ui, key),
                        Mention::Ambiguous { candidates } => {
                            ui.weak(format!(
                                "{alias} · {candidates} {}",
                                l.t("candidates in Relationships", "kandydatów w Relacjach")
                            ));
                        }
                    }
                }
            });
        }
        ui.collapsing(l.t("Original Markdown", "Oryginalny Markdown"), |ui| {
            ui.monospace(&d.raw);
        });
    }
}
