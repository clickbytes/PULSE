//! An explicit, read-only projection of the selected experiment's mounted bytes.
use super::*;
use experiment::lineage::{ExperimentLineage, ViewOverlap, ViewSummary};
use pulse::command::ExperimentFocus;
use widgets::{identifier, reveal_focus, Lang};
mod history;
pub(super) use history::{
    claim_findings, experiment_runs, finding_page, finding_words, history, run_page, HistoryTarget,
};

#[cfg(test)]
mod tests;

/// Whether a declared result of the experiment disagrees with its claim.
pub(super) fn disagrees(
    experiment: &pulse::solution::experiment::Experiment,
    finding: &str,
) -> bool {
    claim_findings(experiment)
        .any(|relation| relation.source == finding && relation.role == "challenges")
}

#[derive(Default)]
pub(super) struct Panel {
    request: Option<Request>,
    report: Option<Box<Report>>,
}
struct Request {
    experiment: String,
    pair: Option<(String, String)>,
}

pub(super) struct Report {
    lineage: ExperimentLineage,
    overlap: Option<ViewOverlap>,
}

impl Studio {
    pub(super) fn project_lineage(&mut self, w: &Arc<SolutionView>) {
        if self.pending.is_some() {
            return;
        }
        let Some(request) = self.lineage.request.take() else {
            return;
        };
        let snapshot = w.clone();
        self.run(move || {
            let lineage = snapshot.experiment_lineage(&request.experiment)?;
            let pair = request.pair.or_else(|| {
                let [a, b, ..] = lineage.views.as_slice() else {
                    return None;
                };
                Some((a.name.clone(), b.name.clone()))
            });
            let overlap = pair
                .map(|(left, right)| {
                    snapshot.experiment_overlap(&request.experiment, &left, &right)
                })
                .transpose()?;
            Ok(Outcome::Lineage(Box::new(Report { lineage, overlap })))
        });
    }
    pub(super) fn lineaged(&mut self, report: Box<Report>) {
        self.lineage.report = Some(report);
    }
}

impl Panel {
    pub fn draw(&mut self, ui: &mut Ui, l: Lang, id: &str) -> Option<ExperimentFocus> {
        let Some(report) = self
            .report
            .as_deref()
            .filter(|r| r.lineage.pin.experiment == id)
        else {
            if reveal_focus(
                ui.button(l.t("Show protocol and coverage", "Pokaż protokół i pokrycie")),
            )
            .clicked()
            {
                self.request = Some(Request {
                    experiment: id.into(),
                    pair: None,
                });
            }
            return None;
        };
        let mut next = None;
        let mut close = false;
        ui.group(|ui| {
            let lineage = &report.lineage;
            ui.horizontal_wrapped(|ui| {
                ui.strong(l.t("Protocol and coverage", "Protokół i pokrycie"));
                close = reveal_focus(ui.button(l.t("Hide protocol", "Ukryj protokół"))).clicked();
            });
            if let Some(note) = &lineage.authored {
                if let Some(q) = &note.question {
                    ui.label(format!("{} · {}", q.id, q.text));
                }
                if let Some(p) = &note.protocol {
                    ui.label(format!("{}@{} · {}", p.id, p.revision, p.description));
                }
                ui.weak(l.t(
                    "Notes from the solution manifest",
                    "Opis z manifestu rozwiązania",
                ));
            }
            let protocol = &lineage.protocol;
            ui.monospace(format!(
                "{} · {} · {}",
                protocol.method.id(),
                protocol.formula,
                protocol.unit
            ));
            if let Some(grid) = protocol.declared_grid {
                ui.label(format!(
                    "{} · {} … {} · {} {}",
                    l.t("Declared grid", "Zadeklarowana siatka"),
                    grid.start,
                    grid.end,
                    l.t("step", "krok"),
                    grid.step
                ));
            }
            identifier(
                ui,
                l.t("Dataset digest", "Skrót danych"),
                &lineage.pin.dataset_sha256,
            );
            let range = widgets::page(ui, l, "protocol-views", lineage.views.len());
            for view in &lineage.views[range] {
                ui.push_id(&view.name, |ui| {
                    if let Some(sample) =
                        summary(ui, l, view, protocol.declared_grid.map(|grid| grid.step))
                    {
                        next = Some(ExperimentFocus {
                            id: id.into(),
                            view: view.name.clone(),
                            sample: Some(sample),
                            rank: None,
                        });
                    }
                });
            }
            if let Some(overlap) = &report.overlap {
                if let Some(pair) = membership(ui, l, &lineage.views, overlap) {
                    self.request = Some(Request {
                        experiment: id.into(),
                        pair: Some(pair),
                    });
                }
            }
        });
        if close {
            self.report = None;
        }
        next
    }
}

fn summary(ui: &mut Ui, l: Lang, view: &ViewSummary, step: Option<f64>) -> Option<String> {
    let mut selected = None;
    ui.horizontal_wrapped(|ui| {
        ui.strong(&view.name);
        ui.label(format!(
            "{} / {} {} · {} {}",
            view.coverage.samples,
            view.bundle_rows,
            l.t("rows", "wierszy"),
            view.exceedance_count,
            l.t("over limit", "przekroczeń")
        ));
        if let (Some(stride), Some(step)) = (view.grid_stride, step) {
            ui.label(format!(
                "{} {}",
                l.t("spacing", "odstęp"),
                step * stride as f64
            ));
        }
    });
    if !view.exceedance_preview.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for id in &view.exceedance_preview {
                if reveal_focus(ui.button(format!(
                    "{} · {} · {id}",
                    l.t("Inspect", "Sprawdź"),
                    view.name
                )))
                .clicked()
                {
                    selected = Some(id.clone());
                }
            }
        });
        if view.exceedance_preview_truncated {
            ui.weak(format!(
                "{} / {}",
                view.exceedance_preview.len(),
                view.exceedance_count
            ));
        }
    }
    selected
}

fn membership(
    ui: &mut Ui,
    l: Lang,
    views: &[ViewSummary],
    overlap: &ViewOverlap,
) -> Option<(String, String)> {
    ui.separator();
    let mut left = overlap.left.clone();
    let mut right = overlap.right.clone();
    if views.len() > 2 {
        ui.horizontal_wrapped(|ui| {
            for (key, value) in [("left", &mut left), ("right", &mut right)] {
                egui::ComboBox::from_id_salt(key)
                    .selected_text(value.as_str())
                    .show_ui(ui, |ui| {
                        for v in views {
                            ui.selectable_value(value, v.name.clone(), &v.name);
                        }
                    });
            }
        });
        if left != overlap.left || right != overlap.right {
            return Some((left, right));
        }
    }
    ui.strong(format!(
        "{} · {} / {}",
        l.t("Shared rows", "Wspólne wiersze"),
        overlap.shared,
        overlap.bundle_rows
    ));
    ui.label(format!(
        "{} {} · {}     {} {} · {}",
        l.t("Only in", "Tylko w"),
        left,
        overlap.left_only,
        l.t("Only in", "Tylko w"),
        right,
        overlap.right_only
    ));
    ui.weak(l.t(
        "Views share a dataset. Acquisition order is unknown.",
        "Widoki korzystają z jednego zbioru danych. Kolejność pozyskania danych jest nieznana.",
    ));
    None
}
