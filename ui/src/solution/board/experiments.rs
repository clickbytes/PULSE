//! Signed experiment observations have their own units and decision rule.
//! A view changes coverage only. It never substitutes a sample or queues a check.
use super::*;
use pulse::{
    rules::{Evaluation, Method, Sample, SampleInput},
    solution::experiment::Experiment,
};
use widgets::{
    residuals::{residuals, signed, Point},
    reveal_focus,
};

use pulse::command::ExperimentFocus;

#[cfg(test)]
mod tests;

impl Board<'_> {
    pub(super) fn workbench_sample(
        &self,
        ui: &mut Ui,
        target: &lineage::HistoryTarget,
        location: &pulse::command::Location,
        restore_view: Option<&str>,
    ) -> Option<ExperimentFocus> {
        let l = self.l;
        let Some((exp, cursor)) = self
            .w
            .view
            .experiments
            .get(&target.experiment)
            .zip(location.experiment.as_ref())
            .filter(|(exp, cursor)| {
                exp.node == target.node && exp.id == cursor.id && target.focus(exp).is_some()
            })
        else {
            ui.label(l.t(
                "Exact view or sample unavailable",
                "Dokładny widok lub próbka są niedostępne",
            ));
            return None;
        };
        let e = &exp.evaluation;
        crate::widgets::record_title(
            ui,
            if cursor.sample.is_some() {
                l.t("Recomputed observation", "Przeliczona obserwacja")
            } else {
                l.t("Recomputed view", "Przeliczony widok")
            },
        );
        ui.label(format!(
            "{} · {} · {}",
            self.title(&exp.node),
            exp.id,
            cursor.sample.as_deref().unwrap_or(&cursor.view)
        ));
        ui.weak(format!(
            "{} · {}",
            l.t(
                "Opened from declared run",
                "Otwarto z zadeklarowanego przebiegu"
            ),
            target.run
        ));
        let mut next = cursor.clone();
        ui.horizontal_wrapped(|ui| {
            for (name, view) in &e.views {
                let response = reveal_focus(ui.selectable_value(
                    &mut next.view,
                    name.clone(),
                    format!("{name} · {}", view.ids.len()),
                ));
                if restore_view == Some(name) {
                    response.request_focus();
                    response.scroll_to_me(None);
                }
            }
        });
        if let Some(view) = e.views.get(&cursor.view) {
            if let (Some(n), Some(total)) = (
                view.coverage.grid_points_in_view,
                view.coverage.grid_points_declared,
            ) {
                ui.label(format!(
                    "{} · {n} / {total}",
                    l.t("Grid coverage", "Pokrycie siatki")
                ));
            }
            if let Some(id) = &cursor.sample {
                if let Some(sample) = cursor.visible_sample().and_then(|id| e.samples.get(id)) {
                    let (unit, threshold) = match e.method {
                        Method::ExpV1 => ("%", format!("±{}%", e.threshold)),
                        Method::BudgetV1 => ("ms", format!("{} ms", e.threshold)),
                    };
                    ui.label(format!("{} · {threshold}", l.t("Threshold", "Próg")));
                    details(ui, l, e, sample, unit);
                } else {
                    ui.colored_label(
                        theme::AMBER(),
                        format!(
                            "{} · {id}",
                            l.t("Absent from this view", "Brak w tym widoku")
                        ),
                    );
                }
            }
        } else {
            ui.label(l.t(
                "Exact view or sample unavailable",
                "Dokładny widok lub próbka są niedostępne",
            ));
        }
        card(ui, l.t("Data source", "Źródło danych"), |ui| {
            ui.label(format!("{} / {}", exp.repo, exp.dataset.path));
            if let Some(version) = self.w.receipt.versions.get(&exp.repo) {
                identifier(
                    ui,
                    l.t("Source revision", "Wersja źródła"),
                    &version.revision,
                );
            }
            identifier(ui, "CSV SHA-256", &e.dataset.sha256);
        });
        (next.view != cursor.view).then_some(next)
    }

    pub(super) fn experiments(&mut self, ui: &mut Ui) -> bool {
        let l = self.l;
        let refs: Vec<_> = self
            .w
            .manifest
            .experiments
            .iter()
            .filter(|e| self.scope.contains(&e.node))
            .collect();
        if refs.is_empty() {
            return false;
        }
        ui.strong(l.t("Experiment results", "Wyniki eksperymentów"));
        let current = self.nav.current.experiment.as_ref();
        let initial = current.map_or(&refs[0].id, |c| &c.id);
        let mut selected = initial.clone();
        ui.horizontal_wrapped(|ui| {
            for e in &refs {
                reveal_focus(ui.selectable_value(
                    &mut selected,
                    e.id.clone(),
                    format!("{} · {}", self.title(&e.node), e.id),
                ));
            }
        });
        let switched = &selected != initial;
        let prior = if switched {
            self.nav
                .history
                .iter()
                .rev()
                .filter_map(|loc| loc.experiment.as_ref())
                .find(|c| c.id == selected)
        } else {
            current
        };
        let mut cursor = prior.cloned().unwrap_or_else(|| ExperimentFocus {
            id: selected.clone(),
            ..Default::default()
        });
        let mut changed = switched;
        if let Some(exp) = self.w.view.experiments.get(&selected) {
            let revision = &self.w.receipt.versions[&exp.repo].revision;
            let edit = ui.push_id(
                (
                    &exp.id,
                    &exp.repo,
                    revision,
                    &exp.manifest.hash,
                    &exp.dataset.hash,
                ),
                |ui| {
                    if self.has_editorial {
                        self.links = inbox::actions(
                            ui,
                            l,
                            true,
                            !switched && current.is_some_and(|e| e.visible_sample().is_some()),
                        )
                        .map(|kind| (kind, Some(exp.id.clone())));
                    }
                    let pick = self.lineage.draw(ui, l, &exp.id);
                    let history =
                        lineage::history(ui, l, exp, revision, self.history_focus.as_ref());
                    let edited = experiment(
                        ui,
                        l,
                        exp,
                        revision,
                        &mut cursor,
                        self.experiment_result_focus,
                    );
                    if let Some(pick) = history {
                        self.history_origin = Some(pick.target);
                        cursor = pick.focus;
                        true
                    } else if let Some(sample) = pick {
                        cursor = sample;
                        true
                    } else {
                        edited
                    }
                },
            );
            changed |= edit.inner;
        } else {
            ui.colored_label(
                theme::AMBER(),
                l.t("Experiment unavailable", "Eksperyment niedostępny"),
            );
            if let Some(e) = self.w.view.experiment_problems.get(&selected) {
                ui.label(e);
            }
        }
        if changed {
            self.out = Some(Navigate::Experiment {
                node: self.nav.current.node.clone(),
                focus: cursor,
            });
        }
        true
    }
}

pub(super) fn experiment(
    ui: &mut Ui,
    l: Lang,
    exp: &Experiment,
    revision: &str,
    cursor: &mut ExperimentFocus,
    result_focus: bool,
) -> bool {
    let e = &exp.evaluation;
    let Some(first) = e.views.keys().next() else {
        return false;
    };
    let old = cursor.view.clone();
    if !e.views.contains_key(&cursor.view) {
        cursor.view = first.clone()
    }
    ui.strong(format!(
        "{}/{} · {}@{}",
        e.scope.lab, e.scope.project, e.claim.alias, e.claim.revision
    ));
    ui.label(&e.claim.text);
    let unit = match e.method {
        Method::ExpV1 => "%",
        Method::BudgetV1 => "ms",
    };
    let (test, limits) = match e.method {
        Method::ExpV1 => (
            format!("|Δ| ≤ {} {unit}", e.threshold),
            vec![-e.threshold, e.threshold],
        ),
        Method::BudgetV1 => (format!("Δ ≤ {} {unit}", e.threshold), vec![e.threshold]),
    };
    ui.monospace(format!(
        "{} · Δ = {} · {test}",
        e.method.id(),
        e.method.formula()
    ));
    ui.collapsing(l.t("Experiment inputs", "Wejścia eksperymentu"), |ui| {
        ui.label(format!(
            "{}@{} · {}",
            e.dataset.alias, e.dataset.revision, exp.repo
        ));
        identifier(ui, l.t("Source revision", "Wersja źródła"), revision);
        identifier(ui, &exp.manifest.path, &exp.manifest.hash);
        identifier(ui, &exp.dataset.path, &exp.dataset.hash);
        identifier(ui, "CSV SHA-256", &e.dataset.sha256);
    });
    let original = cursor.clone();
    ui.horizontal_wrapped(|ui| {
        for (name, v) in &e.views {
            let response = reveal_focus(ui.selectable_value(
                &mut cursor.view,
                name.clone(),
                format!("{name} · {}", v.ids.len()),
            ));
            if result_focus && cursor.sample.is_none() && name == &cursor.view {
                response.request_focus();
                response.scroll_to_me(None);
            }
        }
    });
    let v = &e.views[&cursor.view];
    let page_key = ("view-rows", &cursor.view);
    if cursor.view != old {
        cursor.rank = cursor
            .sample
            .as_ref()
            .and_then(|id| v.ids.iter().position(|k| k == id));
    }
    widgets::follow_selection(ui, "experiment-sample-anchor", page_key, cursor.rank);
    let coverage = &v.coverage;
    ui.horizontal_wrapped(|ui| {
        ui.label(format!(
            "{} · {}",
            l.t("Observed", "Obserwacje"),
            coverage.samples
        ));
        if let (Some(n), Some(total)) =
            (coverage.grid_points_in_view, coverage.grid_points_declared)
        {
            ui.label(format!(
                "{} · {n} / {total}",
                l.t("Grid coverage", "Pokrycie siatki")
            ));
        }
        ui.strong(format!(
            "{} · {}",
            l.t("Over limit", "Przekroczenia"),
            v.exceedances.len()
        ));
        if let Some(&rank) = v.exceedances.first() {
            if reveal_focus(ui.button(l.t("First exceedance", "Pierwsze przekroczenie"))).clicked()
            {
                cursor.sample = Some(v.ids[rank].clone());
                cursor.rank = Some(rank);
                widgets::show_item(ui, page_key, rank);
            }
        }
    });
    let range = widgets::page(ui, l, page_key, v.ids.len());
    let points: Vec<_> = v.ids[range.clone()]
        .iter()
        .map(|id| {
            let s = &e.samples[id];
            Point {
                id,
                value: s.value,
                exceeds: s.exceeds,
                signed_value: signed(s.value, unit),
            }
        })
        .collect();
    let mut focus = residuals(
        ui,
        l,
        &points,
        cursor.sample.as_deref(),
        &limits,
        v.max_abs,
        unit,
    );
    widgets::tiles(ui, points.len(), 126.0, |ui, rank| {
        let p = &points[rank];
        let (marker, color) = if p.exceeds {
            ("■ ", theme::ROSE())
        } else {
            ("", ui.visuals().text_color())
        };
        let text = sample_text(ui, marker, p.id, &format!(" · {}", p.signed_value), color);
        let selected = cursor.sample.as_deref() == Some(p.id);
        let response = ui
            .push_id(("experiment-sample", p.id), |ui| {
                reveal_focus(ui.add(egui::Button::selectable(selected, text).wrap()))
            })
            .inner;
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, p.label())
        });
        if result_focus && selected {
            response.request_focus();
            response.scroll_to_me(None);
        }
        if response.clicked() {
            focus = Some(rank)
        }
    });
    super::measurements::table(ui, l, exp, cursor);
    if let Some(i) = focus {
        cursor.sample = Some(points[i].id.to_string());
        cursor.rank = Some(range.start + i);
    }
    if let Some(id) = &cursor.sample {
        if cursor.rank.is_none() {
            let before = format!("{} · ", l.t("Absent from this view", "Brak w tym widoku"));
            ui.label(sample_text(ui, &before, id, "", theme::AMBER()));
        } else {
            details(ui, l, e, &e.samples[id], unit);
        }
    }
    original != *cursor
}

fn sample_text(
    ui: &Ui,
    before: &str,
    id: &str,
    after: &str,
    color: egui::Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let body = egui::TextFormat {
        font_id: egui::TextStyle::Body.resolve(ui.style()),
        color,
        ..Default::default()
    };
    job.append(before, 0., body.clone());
    job.append(
        id,
        0.,
        egui::TextFormat {
            font_id: crate::widgets::id_font(),
            ..body.clone()
        },
    );
    job.append(after, 0., body);
    job
}

fn details(ui: &mut Ui, l: Lang, e: &Evaluation, s: &Sample, unit: &str) {
    ui.separator();
    ui.label(
        egui::RichText::new(&s.identity)
            .font(crate::widgets::id_font())
            .strong(),
    );
    ui.label(match s.input {
        SampleInput::Exponential { s, observed } => format!("s = {s} · observed = {observed}"),
        SampleInput::Budget {
            latency_ms,
            limit_ms,
        } => format!("latency = {latency_ms} ms · limit = {limit_ms} ms"),
    });
    let result = if s.exceeds {
        l.t("Over limit", "Przekroczenie")
    } else {
        l.t("Within limit", "W granicach progu")
    };
    ui.label(format!("{result} · {}", signed(s.value, unit)));
    ui.collapsing(l.t("Unrounded result", "Wynik bez zaokrąglenia"), |ui| {
        ui.monospace(format!("{} · Δ = {:+} {unit}", e.method.id(), s.value));
    });
}
