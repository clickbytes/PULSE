//! Solution shell. Views emit navigation commands and never perform source I/O.
mod board;
mod checks;
mod controls;
mod exchange;
mod lists;
mod navigation;
mod reviews;
mod visits;
mod widgets;
use crate::theme;
use eframe::egui::{self, Ui};
use pulse::git::{Error, Result};
use pulse::{
    command::{Navigate, Navigation},
    solution::*,
    view::SolutionView,
};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
};
use visits::{identity, Basis, Visit};

pub fn is_manifest(p: &Path) -> bool {
    p.extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("json"))
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pl: bool,
    maps: std::collections::BTreeMap<String, Mapping>,
    recent: Vec<String>,
    snapshots: Vec<String>,
    hidden: Vec<Widget>,
    visits: std::collections::BTreeMap<String, Visit>,
}
#[derive(Default)]
pub(crate) struct Studio {
    lists: lists::Lists,
    desk: exchange::Desk,
    checks: checks::Checks,
    reviews: reviews::Reviews,
    pub inspect: Option<(String, String, String)>,
    pub active: bool,
    pub prefs: Preferences,
    file: String,
    save_path: String,
    folder: String,
    editor: String,
    settings: bool,
    keep: bool,
    confirm: bool,
    basis: Basis,
    mapping: Mapping,
    workspace: Option<Arc<SolutionView>>,
    nav: Navigation,
    query: String,
    global: bool,
    changes: Option<Changes>,
    message: String,
    failed: bool,
    drawer: bool,
    replay: Option<String>,
    opened_from: OpenedFrom,
    pending: Option<mpsc::Receiver<Result<Outcome>>>,
}
#[derive(Clone, Default)]
enum OpenedFrom {
    #[default]
    Memory,
    Manifest {
        path: PathBuf,
        mapping: Option<PathBuf>,
    },
    Receipt(PathBuf),
}

impl OpenedFrom {
    fn manifest_path(&self) -> Option<&Path> {
        match self {
            Self::Manifest { path, .. } => Some(path),
            Self::Memory | Self::Receipt(_) => None,
        }
    }

    fn protected(&self) -> Vec<PathBuf> {
        match self {
            Self::Memory => Vec::new(),
            Self::Manifest { path, mapping } => {
                std::iter::once(path).chain(mapping).cloned().collect()
            }
            Self::Receipt(path) => pulse::verification::paths::protected_snapshot(path).to_vec(),
        }
    }

    fn replay(&self) -> bool {
        matches!(self, Self::Receipt(_))
    }
}

enum Outcome {
    Exchange(String, pulse::verification::handoff::Exchange),
    Checks(String, Vec<pulse::verification::Task>),
    Reviews(Box<reviews::ReviewPage>),
    Loaded(Box<SolutionView>, OpenedFrom),
    Reviewed(Box<SolutionView>, Result<Changes>, OpenedFrom),
    Invalid(String, String),
    Saved(String),
    Compared(Changes),
    Captured(String, Option<Visit>),
}
impl Studio {
    pub fn open_mapped(&mut self, p: &Path, map: &Path) {
        self.active = true;
        self.file = p.display().to_string();
        let p = p.to_owned();
        let map = map.to_owned();
        self.run(move || {
            let path = std::path::absolute(p)?;
            let map = std::path::absolute(map)?;
            let raw = std::fs::read_to_string(&path)?;
            let local = serde_json::from_slice(&std::fs::read(&map)?)?;
            Ok(Outcome::Loaded(
                Box::new(Workspace::load(raw, &local)?),
                OpenedFrom::Manifest {
                    path,
                    mapping: Some(map),
                },
            ))
        });
    }
    pub fn restore(&mut self, v: &serde_json::Value) {
        match serde_json::from_value(v.clone()) {
            Ok(p) => self.prefs = p,
            Err(e) => self.error(e),
        }
    }
    pub fn open(&mut self, p: &Path) {
        self.active = true;
        self.file = p.display().to_string();
        self.load(false)
    }
    pub fn error(&mut self, e: impl ToString) {
        self.failed = true;
        self.message = e.to_string()
    }
    fn run(&mut self, f: impl FnOnce() -> Result<Outcome> + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let visits = self.prefs.visits.clone();
        std::thread::spawn(move || {
            let result = match f() {
                Ok(Outcome::Loaded(w, origin)) if !origin.replay() => {
                    match visits.get(&identity(&w.manifest)) {
                        Some(visit) => {
                            let diff = visit.compare(&w);
                            Ok(Outcome::Reviewed(w, diff, origin))
                        }
                        None => Ok(Outcome::Loaded(w, origin)),
                    }
                }
                other => other,
            };
            let _ = tx.send(result);
        });
        self.message.clear();
        self.failed = false;
    }
    fn load(&mut self, replay: bool) {
        let file = if replay {
            self.save_path.clone()
        } else {
            self.file.clone()
        };
        let maps = self.prefs.maps.clone();
        self.run(move || {
            let path = std::path::absolute(file.trim())?;
            let raw = if replay {
                Receipt::read(&path)?.manifest
            } else {
                std::fs::read_to_string(&path)?
            };
            let manifest = match Manifest::parse(&raw) {
                Ok(m) => m,
                Err(e) => return Ok(Outcome::Invalid(raw, e.0)),
            };
            let key = scope_key(&manifest, &raw);
            let map = maps.get(&key).cloned().unwrap_or_default();
            let w = if replay {
                Workspace::reopen(&path, &map)?
            } else {
                Workspace::load(raw, &map)?
            };
            let origin = if replay {
                OpenedFrom::Receipt(path)
            } else {
                OpenedFrom::Manifest {
                    path,
                    mapping: None,
                }
            };
            Ok(Outcome::Loaded(Box::new(w), origin))
        });
    }
    fn refresh(&mut self, raw: String) {
        let map = self.mapping.clone();
        self.run(move || {
            Ok(Outcome::Loaded(
                Box::new(Workspace::load(raw, &map)?),
                OpenedFrom::Memory,
            ))
        })
    }
    fn reload(&mut self, w: &SolutionView) {
        let origin = self.opened_from.clone();
        let raw = w.receipt.manifest.clone();
        let map = self.mapping.clone();
        self.run(move || {
            let workspace = match &origin {
                OpenedFrom::Receipt(path) => Workspace::reopen(path, &map)?,
                OpenedFrom::Manifest { path, .. } => {
                    Workspace::load(std::fs::read_to_string(path)?, &map)?
                }
                OpenedFrom::Memory => Workspace::load(raw, &map)?,
            };
            Ok(Outcome::Loaded(Box::new(workspace), origin))
        });
    }
    fn poll(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.pending else { return };
        let result = match rx.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(25));
                return;
            }
            Err(_) => Err(Error("worker stopped".into())),
        };
        self.pending = None;
        match result {
            Ok(Outcome::Exchange(path, history)) => self.exchanged(path, history),
            Ok(Outcome::Checks(path, tasks)) => self.loaded_tasks(path, tasks),
            Ok(Outcome::Reviews(page)) => self.reviewed(page),
            Err(e) => self.error(e),
            Ok(Outcome::Invalid(raw, e)) => {
                self.error(e);
                self.editor = raw;
                self.settings = true;
            }
            Ok(Outcome::Saved(s)) => {
                self.message = s;
                self.failed = false;
            }
            Ok(Outcome::Captured(s, visit)) => {
                if let (Some(v), Some(w)) = (visit, self.workspace.as_ref()) {
                    self.prefs.visits.insert(identity(&w.manifest), v);
                    self.basis = Basis::Confirmed;
                    self.changes = w.changes(&w.receipt).ok();
                }
                self.prefs.snapshots.retain(|p| p != &s);
                self.prefs.snapshots.insert(0, s.clone());
                self.prefs.snapshots.truncate(12);
                self.message = s;
            }
            Ok(Outcome::Compared(c)) => {
                self.basis = Basis::Manual;
                self.changes = Some(c);
                if let Some(w) = &self.workspace {
                    let _ = self.nav.apply(w, Navigate::Node(w.manifest.entry.clone()));
                }
                self.settings = false;
            }
            Ok(Outcome::Reviewed(w, result, origin)) => {
                self.install(w, false);
                self.opened_from = origin;
                match result {
                    Ok(c) => {
                        self.basis = Basis::Confirmed;
                        self.changes = Some(c);
                    }
                    Err(e) => {
                        self.basis = Basis::Unavailable;
                        self.changes = None;
                        self.error(e);
                    }
                }
            }
            Ok(Outcome::Loaded(w, origin)) => {
                self.install(w, origin.replay());
                self.opened_from = origin;
            }
        }
    }
    fn install(&mut self, w: Box<SolutionView>, replay: bool) {
        self.opened_from = OpenedFrom::Memory;
        self.lists = Default::default();
        self.reviews.invalidate();
        self.basis = Basis::Previous;
        self.confirm = false;
        let was_live = self.replay.is_none();
        self.replay = replay.then(|| self.save_path.clone());
        self.changes = self
            .workspace
            .as_ref()
            .and_then(|old| w.changes(&old.receipt).ok());
        if let Some(old) = self
            .workspace
            .as_ref()
            .filter(|_| was_live && !replay && self.changes.is_some())
        {
            let missing = self.nav.reconcile(old, &w);
            if !missing.is_empty() {
                self.error(missing.join("\n"));
            }
        } else {
            self.reviews = Default::default();
            self.checks = Default::default();
            self.desk = Default::default();
            self.query.clear();
            self.global = false;
            self.nav = Navigation::default();
            self.nav.current.node = w.manifest.entry.clone();
            if let Some(key) = w.receipt.selected.clone() {
                if let Err(e) = self.nav.apply(&w, Navigate::Document(key)) {
                    self.error(e)
                } else if let Some(id) = w.receipt.sample.clone() {
                    if let Err(e) = self.nav.apply(&w, Navigate::Sample(id)) {
                        self.error(e)
                    }
                }
                self.nav.history.clear();
            }
        }
        self.mapping = w.mapping.clone();
        self.prefs.maps.insert(
            scope_key(&w.manifest, &w.receipt.manifest),
            self.mapping.clone(),
        );
        if !replay && !self.file.is_empty() {
            self.prefs.recent.retain(|p| p != &self.file);
            self.prefs.recent.insert(0, self.file.clone());
            self.prefs.recent.truncate(10);
        }
        self.editor = w.receipt.manifest.clone();
        self.settings = !w.view.unavailable.is_empty();
        self.workspace = Some(Arc::from(w));
    }
    pub fn draw(&mut self, ui: &mut Ui) {
        self.poll(ui.ctx());
        let lang = widgets::Lang(self.prefs.pl);
        let w = self.workspace.clone();
        if ui.input(|i| i.key_pressed(egui::Key::F5)) && self.pending.is_none() {
            if let Some(v) = &w {
                self.reload(v)
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::CHROME()).inner_margin(14))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8., 7.);
                self.toolbar(ui, lang, w.as_deref());
                if self.pending.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(lang.t("Reading…", "Odczyt…"));
                    });
                }
                if !self.message.is_empty() {
                    ui.colored_label(
                        if self.failed {
                            theme::ROSE()
                        } else {
                            theme::GREEN()
                        },
                        &self.message,
                    );
                }
                ui.separator();
                if self.settings || w.is_none() {
                    egui::ScrollArea::vertical()
                        .id_salt("setup")
                        .show(ui, |ui| self.setup(ui, lang, w.as_deref()));
                } else if let Some(w) = w {
                    if self.checks.shown {
                        egui::ScrollArea::vertical()
                            .id_salt("local-checks")
                            .show(ui, |ui| {
                                self.checks_panel(ui, lang, &w);
                                self.exchange_panel(ui, lang, &w);
                            });
                    } else {
                        self.board(ui, lang, &w);
                    }
                }
            });
    }
}
fn scope_key(m: &Manifest, raw: &str) -> String {
    format!("{}/{}/{}", m.lab_id, m.solution_id, digest(raw.as_bytes()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn superseded_reader_cannot_publish_its_result() {
        let mut studio = Studio::default();
        let (old_tx, old_rx) = mpsc::channel();
        studio.pending = Some(old_rx);
        studio.run(|| Ok(Outcome::Saved("latest".into())));
        assert!(old_tx.send(Ok(Outcome::Saved("stale".into()))).is_err());
        let ctx = egui::Context::default();
        for _ in 0..200 {
            studio.poll(&ctx);
            if studio.pending.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(studio.message, "latest");
    }
}
