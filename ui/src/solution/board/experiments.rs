//! Signed experiment observations have their own units and decision rule.
//! A view changes coverage only. It never substitutes a sample or queues a check.
use super::*;
use pulse::{
    rules::{Evaluation, Method, Sample, SampleInput},
    solution::experiment::Experiment,
};
use widgets::{
    residuals::{residuals, Point},
    reveal_focus,
};

#[derive(Clone, Default)]
struct Cursor {
    view: String,
    selected: Option<String>,
    rank: Option<usize>,
}
impl Board<'_> {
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
        let picker = ui.make_persistent_id(("experiment", &self.nav.current.node));
        let mut selected = ui
            .data(|d| d.get_temp::<String>(picker))
            .filter(|id| refs.iter().any(|e| &e.id == id))
            .unwrap_or_else(|| refs[0].id.clone());
        ui.horizontal_wrapped(|ui| {
            for e in &refs {
                reveal_focus(ui.selectable_value(
                    &mut selected,
                    e.id.clone(),
                    format!("{} · {}", self.title(&e.node), e.id),
                ));
            }
        });
        ui.data_mut(|d| d.insert_temp(picker, selected.clone()));
        if let Some(exp) = self.w.view.experiments.get(&selected) {
            let revision = &self.w.receipt.versions[&exp.repo].revision;
            ui.push_id(
                (
                    &exp.id,
                    &exp.repo,
                    revision,
                    &exp.manifest.hash,
                    &exp.dataset.hash,
                ),
                |ui| experiment(ui, l, exp, revision),
            );
        } else {
            ui.colored_label(
                theme::AMBER(),
                l.t("Experiment unavailable", "Eksperyment niedostępny"),
            );
            if let Some(e) = self.w.view.experiment_problems.get(&selected) {
                ui.label(e);
            }
        }
        true
    }
}

fn experiment(ui: &mut Ui, l: Lang, exp: &Experiment, revision: &str) {
    let e = &exp.evaluation;
    let key = ui.make_persistent_id("cursor");
    let mut cursor = ui.data(|d| d.get_temp::<Cursor>(key)).unwrap_or_default();
    let Some(first) = e.views.keys().next() else {
        return;
    };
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
    let old = cursor.view.clone();
    ui.horizontal_wrapped(|ui| {
        for (name, v) in &e.views {
            reveal_focus(ui.selectable_value(
                &mut cursor.view,
                name.clone(),
                format!("{name} · {}", v.ids.len()),
            ));
        }
    });
    let v = &e.views[&cursor.view];
    let page_key = ("view-rows", &cursor.view);
    if cursor.view != old {
        cursor.rank = cursor
            .selected
            .as_ref()
            .and_then(|id| v.ids.iter().position(|k| k == id));
        if let Some(rank) = cursor.rank {
            widgets::show_item(ui, page_key, rank)
        }
    }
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
                cursor.selected = Some(v.ids[rank].clone());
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
                label: format!("{id} · {}", signed(s.value, unit)),
            }
        })
        .collect();
    let mut focus = residuals(
        ui,
        l,
        &points,
        cursor.selected.as_deref(),
        &limits,
        v.max_abs,
        unit,
    );
    ui.weak(l.t(
        "Dashed line · limit     Square · over limit",
        "Linia przerywana · próg     Kwadrat · przekroczenie",
    ));
    ui.horizontal_wrapped(|ui| {
        for (rank, p) in points.iter().enumerate() {
            let text = if p.exceeds {
                egui::RichText::new(format!("■ {}", p.label)).color(theme::ROSE())
            } else {
                egui::RichText::new(&p.label)
            };
            let response =
                reveal_focus(ui.selectable_label(cursor.selected.as_deref() == Some(p.id), text));
            if response.clicked() {
                focus = Some(rank)
            }
        }
    });
    if let Some(i) = focus {
        cursor.selected = Some(points[i].id.to_string());
        cursor.rank = Some(range.start + i);
    }
    if let Some(id) = &cursor.selected {
        if cursor.rank.is_none() {
            ui.colored_label(
                theme::AMBER(),
                format!(
                    "{} · {id}",
                    l.t("Absent from this view", "Brak w tym widoku")
                ),
            );
        } else {
            details(ui, l, e, &e.samples[id], unit);
        }
    }
    ui.data_mut(|d| d.insert_temp(key, cursor));
}

fn signed(value: f64, unit: &str) -> String {
    let short = if value == 0. {
        "0".to_owned()
    } else if value.abs() < 0.00005 || value.abs() >= 1e6 {
        format!("{value:+.3e}")
    } else {
        format!("{value:+.4}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    };
    format!("{short} {unit}")
}

fn details(ui: &mut Ui, l: Lang, e: &Evaluation, s: &Sample, unit: &str) {
    ui.separator();
    ui.strong(&s.identity);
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
