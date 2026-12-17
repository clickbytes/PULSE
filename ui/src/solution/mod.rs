//! Solution shell. Views emit navigation commands and never perform source I/O.
mod board;
mod controls;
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
    path::Path,
    sync::{mpsc, Arc},
};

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
}
#[derive(Default)]
pub(crate) struct Studio {
    pub inspect: Option<(String, String, String)>,
    pub active: bool,
    pub prefs: Preferences,
    file: String,
    save_path: String,
    folder: String,
    editor: String,
    settings: bool,
    keep: bool,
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
    pending: Option<mpsc::Receiver<Result<Outcome>>>,
}
enum Outcome {
    Loaded(Box<SolutionView>, bool),
    Invalid(String, String),
    Saved(String),
    Compared(Changes),
    Captured(String),
}
impl Studio {
    pub fn open_mapped(&mut self, p: &Path, map: &Path) {
        self.active = true;
        self.file = p.display().to_string();
        let p = p.to_owned();
        let map = map.to_owned();
        self.run(move || {
            let raw = std::fs::read_to_string(p)?;
            let local = serde_json::from_slice(&std::fs::read(map)?)?;
            Ok(Outcome::Loaded(
                Box::new(Workspace::load(raw, &local)?),
                false,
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
        std::thread::spawn(move || {
            let _ = tx.send(f());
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
            let path = Path::new(file.trim());
            let raw = if replay {
                Receipt::read(path)?.manifest
            } else {
                std::fs::read_to_string(path)?
            };
            let manifest = match Manifest::parse(&raw) {
                Ok(m) => m,
                Err(e) => return Ok(Outcome::Invalid(raw, e.0)),
            };
            let key = scope_key(&manifest, &raw);
            let map = maps.get(&key).cloned().unwrap_or_default();
            let w = if replay {
                Workspace::reopen(path, &map)?
            } else {
                Workspace::load(raw, &map)?
            };
            Ok(Outcome::Loaded(Box::new(w), replay))
        });
    }
    fn refresh(&mut self, raw: String) {
        let map = self.mapping.clone();
        self.run(move || {
            Ok(Outcome::Loaded(
                Box::new(Workspace::load(raw, &map)?),
                false,
            ))
        })
    }
    fn reload(&mut self, w: &SolutionView) {
        if let Some(file) = self.replay.clone() {
            self.save_path = file.clone();
            let map = self.mapping.clone();
            self.run(move || {
                Ok(Outcome::Loaded(
                    Box::new(Workspace::reopen(Path::new(&file), &map)?),
                    true,
                ))
            })
        } else {
            self.refresh(w.receipt.manifest.clone())
        }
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
            Ok(Outcome::Captured(s)) => {
                self.prefs.snapshots.retain(|p| p != &s);
                self.prefs.snapshots.insert(0, s.clone());
                self.prefs.snapshots.truncate(12);
                self.message = s;
            }
            Ok(Outcome::Compared(c)) => {
                self.changes = Some(c);
                if let Some(w) = &self.workspace {
                    let _ = self.nav.apply(w, Navigate::Node(w.manifest.entry.clone()));
                }
                self.settings = false;
            }
            Ok(Outcome::Loaded(w, replay)) => {
                self.replay = replay.then(|| self.save_path.clone());
                self.changes = self
                    .workspace
                    .as_ref()
                    .and_then(|old| w.changes(&old.receipt).ok());
                let current = self.nav.current.clone();
                let restore = self.changes.is_some() && !replay;
                let mut tabs = std::mem::take(&mut self.nav.tabs);
                self.nav = Navigation::default();
                if restore {
                    tabs.retain(|k| w.view.documents.contains_key(k));
                    self.nav.tabs = tabs;
                }
                let node = if restore && w.manifest.nodes.iter().any(|n| n.id == current.node) {
                    current.node
                } else {
                    w.manifest.entry.clone()
                };
                self.nav.current.node = node;
                if let Some(key) = w
                    .receipt
                    .selected
                    .clone()
                    .or_else(|| restore.then_some(current.document).flatten())
                {
                    if let Err(e) = self.nav.apply(&w, Navigate::Document(key)) {
                        self.error(e)
                    } else if let Some(id) = w
                        .receipt
                        .sample
                        .clone()
                        .or_else(|| restore.then_some(current.sample).flatten())
                    {
                        if let Err(e) = self.nav.apply(&w, Navigate::Sample(id)) {
                            self.error(e)
                        }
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
                self.query.clear();
            }
        }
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
                    self.board(ui, lang, &w);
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
