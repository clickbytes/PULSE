//! Bound a search to the exact loaded workspace and optional editorial cut.
use super::*;
use relations::{Endpoint, PathDirection, PathOptions, PathReport, RelationKind};
use std::sync::atomic::{AtomicBool, Ordering};
use widgets::{reveal_focus, Lang};

#[derive(Default)]
pub(super) struct Routes {
    pub from: Option<Endpoint>,
    options: PathOptions,
    pub reveal: bool,
    requested: Option<Endpoint>,
    worker: Option<Search>,
    pub result: Option<Result<Arc<PathReport>>>,
}

struct Search {
    rx: mpsc::Receiver<Result<PathReport>>,
    cancelled: Arc<AtomicBool>,
}
impl Drop for Search {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

impl Routes {
    pub fn selector(&mut self, ui: &mut Ui, l: Lang, endpoint: &Endpoint) {
        ui.horizontal_wrapped(|ui| {
            if reveal_focus(ui.button(l.t("Start path here", "Rozpocznij ścieżkę tutaj"))).clicked()
            {
                *self = Self {
                    from: Some(endpoint.clone()),
                    reveal: true,
                    ..Default::default()
                };
            }
            if self.from.as_ref().is_some_and(|s| s != endpoint)
                && reveal_focus(ui.add_enabled(
                    self.worker.is_none() && !self.options.kinds.is_empty(),
                    egui::Button::new(l.t("Find path here", "Znajdź ścieżkę tutaj")),
                ))
                .clicked()
            {
                self.requested = Some(endpoint.clone());
            }
        });
    }

    pub fn controls(&mut self, ui: &mut Ui, l: Lang) {
        let Some(from) = self.from.as_ref() else {
            return;
        };
        ui.strong(l.t("Relationship path", "Ścieżka relacji"));
        widgets::identifier(ui, l.t("From", "Od"), &from.key);
        ui.weak(l.t(
            "A connection does not establish support.",
            "Połączenie nie przesądza o wsparciu tezy.",
        ));
        let busy = self.worker.is_some();
        let options = &mut self.options;
        let before = options.clone();
        ui.add_enabled_ui(!busy, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (dir, label) in [
                    (PathDirection::Outgoing, l.t("Outgoing", "Wychodzące")),
                    (PathDirection::Incoming, l.t("Incoming", "Przychodzące")),
                    (PathDirection::Both, l.t("Both directions", "Oba kierunki")),
                ] {
                    reveal_focus(ui.selectable_value(&mut options.direction, dir, label));
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (kind, label) in [
                    (RelationKind::Mention, l.t("Mentions", "Wzmianki")),
                    (
                        RelationKind::MeasurementLineage,
                        l.t("Measurements", "Pomiary"),
                    ),
                    (RelationKind::Contains, l.t("Membership", "Przynależność")),
                ] {
                    let mut enabled = options.kinds.contains(&kind);
                    if reveal_focus(ui.checkbox(&mut enabled, label)).changed() {
                        if enabled {
                            options.kinds.insert(kind);
                        } else {
                            options.kinds.remove(&kind);
                        }
                    }
                }
                let mut enabled = options
                    .kinds
                    .iter()
                    .any(|k| matches!(k, RelationKind::Evidence(_)));
                if reveal_focus(ui.checkbox(&mut enabled, l.t("Evidence", "Dowody"))).changed() {
                    if enabled {
                        options.kinds.extend(
                            PathOptions::default()
                                .kinds
                                .into_iter()
                                .filter(|k| matches!(k, RelationKind::Evidence(_))),
                        );
                    } else {
                        options
                            .kinds
                            .retain(|k| !matches!(k, RelationKind::Evidence(_)));
                    }
                }
            });
        });
        if before != *options {
            self.result = None;
        }
        if busy && reveal_focus(ui.button(l.t("Cancel search", "Anuluj wyszukiwanie"))).clicked() {
            if let Some(worker) = &self.worker {
                worker.cancelled.store(true, Ordering::Relaxed);
            }
        }
        if options.kinds.is_empty() {
            ui.colored_label(
                theme::AMBER(),
                l.t("Select a relationship type", "Wybierz rodzaj relacji"),
            );
        } else if !busy && self.result.is_none() {
            ui.weak(l.t(
                "Open another relationship panel and choose Find path here.",
                "Otwórz inny panel relacji i wybierz Znajdź ścieżkę tutaj.",
            ));
        }
        if reveal_focus(ui.button(l.t("Clear path", "Wyczyść ścieżkę"))).clicked() {
            *self = Default::default();
        }
    }

    pub fn start(&mut self, ui: &Ui, w: &Arc<SolutionView>, reviews: &reviews::Reviews) {
        let (Some(to), Some(from)) = (self.requested.take(), self.from.clone()) else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let flag = cancelled.clone();
        let snapshot = w.clone();
        let reviews = reviews.clone();
        let options = self.options.clone();
        let context = ui.ctx().clone();
        self.result = None;
        self.worker = Some(Search { rx, cancelled });
        std::thread::spawn(move || {
            let report = reviews
                .graph(&snapshot)
                .find_path(&from, &to, &options, || flag.load(Ordering::Relaxed));
            let _ = tx.send(report);
            context.request_repaint();
        });
        ui.ctx().request_repaint();
    }

    pub fn poll(&mut self, ui: &Ui) {
        let Some(worker) = &self.worker else { return };
        let report = match worker.rx.try_recv() {
            Ok(result) => result.map(Arc::new),
            Err(mpsc::TryRecvError::Empty) => {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
                return;
            }
            Err(mpsc::TryRecvError::Disconnected) => Err(Error("Path worker disconnected".into())),
        };
        self.worker = None;
        self.reveal = true;
        self.result = Some(report);
    }
}
