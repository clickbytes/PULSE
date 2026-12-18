//! A pinned selection can differ from the original selection in its receipt.
mod list;
#[cfg(test)]
mod tests;
use super::*;
use pulse::{
    command::{ExperimentFocus, Location},
    solution::pins::{PinMapping, PinSelector, SavedPin},
};
use widgets::{card, identifier, reveal_focus, Lang};

// Keep unknown versions intact without losing valid pins or local mappings.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub(super) enum Slot {
    Known(SavedPin),
    Unsupported(serde_json::Value),
}

#[derive(Default)]
pub(super) struct Panel {
    pub active: Option<SavedPin>,
    failed: Option<(SavedPin, String)>,
    removing: Option<SavedPin>,
}

pub(super) enum Mode {
    Open,
    Compare,
    Refresh,
}

pub(super) struct Opened {
    workspace: Workspace,
    nav: Navigation,
    changes: Option<Changes>,
}

pub(super) enum Response {
    Captured(SavedPin),
    Opened(SavedPin, Box<Opened>),
    Verified,
    Unavailable(SavedPin, String),
}

fn selected(w: &Workspace, location: &Location) -> Option<PinSelector> {
    if let Some(e) = &location.experiment {
        return Some(PinSelector::Experiment {
            experiment: e.id.clone(),
            view: e.view.clone(),
            sample: e.visible_sample()?.into(),
        });
    }
    if let Some(key) = &location.document {
        return Some(PinSelector::Document {
            key: key.clone(),
            sample: location.sample.clone(),
        });
    }
    w.manifest
        .nodes
        .iter()
        .find(|n| n.id == location.node && n.kind == Kind::Research)
        .map(|n| PinSelector::Study {
            study: n.id.clone(),
        })
}

fn navigation(w: &Workspace, target: &PinSelector) -> Result<Navigation> {
    let cmd = match target {
        PinSelector::Study { study } => Navigate::Node(study.clone()),
        PinSelector::Document { key, sample: None } => Navigate::Document(key.clone()),
        PinSelector::Document {
            key,
            sample: Some(sample),
        } => Navigate::DocumentSample {
            document: key.clone(),
            sample: sample.clone(),
        },
        PinSelector::Experiment {
            experiment,
            view,
            sample,
        } => {
            let source = w
                .view
                .experiments
                .get(experiment)
                .ok_or_else(|| Error("pinned experiment unavailable".into()))?;
            Navigate::Experiment {
                node: source.node.clone(),
                focus: ExperimentFocus {
                    id: experiment.clone(),
                    view: view.clone(),
                    sample: Some(sample.clone()),
                    rank: None,
                },
            }
        }
    };
    let mut nav = Navigation::default();
    nav.current.node = w.manifest.entry.clone();
    nav.apply(w, cmd)?;
    nav.history.clear();
    Ok(nav)
}

impl Studio {
    fn capture_bookmark(&mut self, w: Arc<SolutionView>, selector: PinSelector, file: PathBuf) {
        self.run(move || {
            let pin = SavedPin::capture_displayed(&file, selector, &w)
                .map_err(|e| Error(e.to_string()))?;
            // A successful pin must be restorable with the current source privileges.
            pin.reopen(Some(PinMapping {
                manifest_hash: &w.receipt.manifest_hash,
                mapping: &w.mapping,
            }))
            .map_err(|e| Error(e.to_string()))?;
            Ok(Outcome::Bookmark(Box::new(Response::Captured(pin))))
        })
    }

    pub(super) fn open_bookmark(&mut self, pin: SavedPin, mode: Mode) {
        let map = self
            .prefs
            .maps
            .get(&format!(
                "{}/{}/{}",
                pin.lab(),
                pin.solution(),
                pin.manifest_hash()
            ))
            .cloned();
        let current = self.workspace.clone();
        self.run(move || {
            let w = match pin.reopen(map.as_ref().map(|mapping| PinMapping {
                manifest_hash: pin.manifest_hash(),
                mapping,
            })) {
                Ok(w) => w,
                Err(e) => {
                    return Ok(Outcome::Bookmark(Box::new(Response::Unavailable(
                        pin,
                        e.to_string(),
                    ))))
                }
            };
            // A successful refresh of an identical immutable replay needs no
            // navigation reset, even after the user has left the pinned selection.
            if matches!(mode, Mode::Refresh) {
                let current = current.ok_or_else(|| Error("no open snapshot".into()))?;
                if current.receipt != w.receipt || current.view.unavailable != w.view.unavailable {
                    return Ok(Outcome::Bookmark(Box::new(Response::Unavailable(
                        pin,
                        "source availability changed, reopen the pin explicitly".into(),
                    ))));
                }
                return Ok(Outcome::Bookmark(Box::new(Response::Verified)));
            }
            if matches!(mode, Mode::Compare) {
                let current = current.ok_or_else(|| Error("no open solution".into()))?;
                let PinSelector::Document { key, sample } = pin.selector() else {
                    return Err(Error("select a pinned document for comparison".into()));
                };
                return comparison::ComparisonPanel::prepare(
                    &current,
                    w,
                    pin.path().display().to_string(),
                    key,
                    sample.as_deref(),
                );
            }
            let changes = current
                .as_ref()
                .and_then(|old| w.changes(&old.receipt).ok());
            let nav = navigation(&w, pin.selector())?;
            Ok(Outcome::Bookmark(Box::new(Response::Opened(
                pin,
                Box::new(Opened {
                    workspace: w,
                    nav,
                    changes,
                }),
            ))))
        });
    }

    pub(super) fn bookmarked(&mut self, response: Response) {
        let l = Lang(self.prefs.pl);
        self.bookmarks.failed = None;
        self.bookmarks.removing = None;
        match response {
            Response::Captured(pin) => {
                let slot = Slot::Known(pin);
                self.prefs.bookmarks.retain(|p| p != &slot);
                self.prefs.bookmarks.insert(0, slot);
                self.message = l.t("Revision pinned", "Przypięto wersję").into();
            }
            Response::Verified => {
                self.message = l
                    .t("Pinned revision verified", "Sprawdzono przypiętą wersję")
                    .into()
            }
            Response::Opened(pin, opened) => {
                let Opened {
                    workspace,
                    nav,
                    changes,
                } = *opened;
                let origin = OpenedFrom::Receipt(pin.path().to_owned());
                self.install_focus(
                    Box::new(workspace),
                    origin,
                    Comparison::Previous(changes),
                    Some(nav),
                );
                self.bookmarks.active = Some(pin);
                self.settings = false;
                self.drawer = false;
            }
            Response::Unavailable(pin, error) => {
                self.error(format!(
                    "{} · {error}",
                    l.t("Pin unavailable", "Przypięta wersja niedostępna")
                ));
                self.bookmarks.failed = Some((pin, error));
            }
        }
    }
}
