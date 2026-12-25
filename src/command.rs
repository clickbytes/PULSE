//! One command registry for every surface (PhotoCraft pattern, D22 note in docs/DECISIONS.md):
//! the window turns key presses and clicks into `Command`s and changes its state only through
//! `apply`; a CLI or an automation channel can replay the same commands. `CATALOG` names each
//! command once, with its default key, so help text and key handling cannot drift apart.
use crate::git::{Error, Result};
use crate::state::State;
use crate::view::{next_row, prev_row, QueueFilter, RevSpec, Session, UiState};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Location {
    pub node: String,
    pub document: Option<String>,
    pub sample: Option<String>,
    pub experiment: Option<ExperimentFocus>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ExperimentFocus {
    pub id: String,
    pub view: String,
    pub sample: Option<String>,
    /// None for a retained selection outside this view, or if no row is selected.
    pub rank: Option<usize>,
}
impl ExperimentFocus {
    pub fn visible_sample(&self) -> Option<&str> {
        self.rank.and(self.sample.as_deref())
    }
    fn matches_revision(
        &self,
        old: &crate::view::SolutionView,
        new: &crate::view::SolutionView,
    ) -> bool {
        let (Some(a), Some(b)) = (
            old.view.experiments.get(&self.id),
            new.view.experiments.get(&self.id),
        ) else {
            return false;
        };
        old.receipt.manifest_hash == new.receipt.manifest_hash
            && a.repo == b.repo
            && old.receipt.versions[&a.repo].revision == new.receipt.versions[&b.repo].revision
            && a.manifest.hash == b.manifest.hash
            && a.dataset.hash == b.dataset.hash
    }
}

#[derive(Debug, Default)]
pub struct Navigation {
    pub current: Location,
    pub tabs: Vec<String>,
    pub history: Vec<Location>,
    pub forward: Vec<Location>,
    samples: std::collections::BTreeMap<String, String>,
}

/// Keep modest scratch capacity and some room for retained entries without
/// carrying oversized buffers past an explicit discard or invalidation.
fn reclaim_history_buffer(stack: &mut Vec<Location>) {
    let spare = stack.len().saturating_mul(2);
    if stack.capacity() > spare.max(64) {
        stack.shrink_to(spare);
    }
}
#[derive(Debug)]
pub enum Navigate {
    Node(String),
    Document(String),
    Close(String),
    Sample(String),
    DocumentSample {
        document: String,
        sample: String,
    },
    Experiment {
        node: String,
        focus: ExperimentFocus,
    },
    Back,
    Forward,
}

impl Navigation {
    fn measurement<'a>(view: &'a crate::view::SolutionView, key: &str) -> Option<&'a str> {
        view.view.documents.get(key)?.measurement.as_deref()
    }

    fn has_sample(view: &crate::view::SolutionView, key: &str, sample: &str) -> bool {
        Self::measurement(view, key)
            .and_then(|series| view.view.series.get(series))
            .is_some_and(|series| series.samples.contains_key(sample))
    }

    pub fn reconcile(
        &mut self,
        old: &crate::view::SolutionView,
        new: &crate::view::SolutionView,
    ) -> Vec<String> {
        let mut missing = std::collections::BTreeSet::new();
        let history_len = self.history.len();
        let forward_len = self.forward.len();
        let known_node = |id: &str| new.manifest.nodes.iter().any(|node| node.id == id);
        let valid_sample = |key: &str, sample: &str| {
            Self::measurement(old, key) == Self::measurement(new, key)
                && Self::has_sample(new, key, sample)
        };
        let mut update = |location: &mut Location| {
            if let Some(key) = &location.document {
                let Some(document) = new.view.documents.get(key) else {
                    missing.insert(format!("Document unavailable: {key}"));
                    return false;
                };
                location.node.clone_from(&document.node);
                if let Some(sample) = &location.sample {
                    if !valid_sample(key, sample) {
                        missing.insert(format!("Sample unavailable: {sample} ({key})"));
                        location.sample = None;
                    }
                }
            }
            if let Some(focus) = &location.experiment {
                if !focus.matches_revision(old, new) {
                    missing.insert(format!("Experiment revision unavailable: {}", focus.id));
                    return false;
                }
            }
            if !known_node(&location.node) {
                missing.insert(format!("Research node unavailable: {}", location.node));
                return false;
            }
            true
        };
        if !update(&mut self.current) {
            self.current.document = None;
            self.current.sample = None;
            self.current.experiment = None;
            if !known_node(&self.current.node) {
                self.current.node.clone_from(&new.manifest.entry);
            }
        }
        self.history.retain_mut(&mut update);
        self.forward.retain_mut(update);
        self.tabs.retain(|key| {
            let exists = new.view.documents.contains_key(key);
            if !exists {
                missing.insert(format!("Document unavailable: {key}"));
            }
            exists
        });
        self.samples.retain(|key, sample| {
            let valid = valid_sample(key, sample);
            if !valid && new.view.documents.contains_key(key) {
                missing.insert(format!("Sample unavailable: {sample} ({key})"));
            }
            valid
        });
        self.history.dedup();
        self.forward.dedup();
        while self.history.last() == Some(&self.current) {
            self.history.pop();
        }
        while self.forward.last() == Some(&self.current) {
            self.forward.pop();
        }
        if !missing.is_empty()
            || self.history.len() < history_len
            || self.forward.len() < forward_len
        {
            reclaim_history_buffer(&mut self.history);
            reclaim_history_buffer(&mut self.forward);
        }
        missing.into_iter().collect()
    }

    pub fn apply(&mut self, view: &crate::view::SolutionView, action: Navigate) -> Result<()> {
        let mut next = Location::default();
        let back = matches!(action, Navigate::Back);
        let forward = matches!(action, Navigate::Forward);
        match action {
            Navigate::Node(id) if view.manifest.nodes.iter().any(|n| n.id == id) => next.node = id,
            Navigate::Experiment { node, mut focus } => {
                let reference = view
                    .manifest
                    .experiments
                    .iter()
                    .find(|e| e.id == focus.id)
                    .ok_or_else(|| Error("unknown experiment".into()))?;
                if !view.manifest.scope(&node).contains(&reference.node) {
                    return Err(Error("experiment outside study".into()));
                }
                focus.rank = None;
                if let Some(exp) = view.view.experiments.get(&focus.id) {
                    let selected = exp
                        .evaluation
                        .views
                        .get(&focus.view)
                        .ok_or_else(|| Error("experiment view unavailable".into()))?;
                    if let Some(sample) = &focus.sample {
                        if !exp.evaluation.samples.contains_key(sample) {
                            return Err(Error("experiment sample unavailable".into()));
                        }
                        focus.rank = selected.ids.iter().position(|k| k == sample);
                    }
                } else if focus.sample.is_some() || !focus.view.is_empty() {
                    return Err(Error("experiment unavailable".into()));
                }
                next.node = node;
                next.experiment = Some(focus);
            }
            Navigate::Document(key) => {
                if self.current.document.as_ref() == Some(&key) {
                    return Ok(());
                }
                let doc = view
                    .view
                    .documents
                    .get(&key)
                    .ok_or_else(|| Error("document unavailable".into()))?;
                next.node = doc.node.clone();
                next.sample = self.samples.get(&key).cloned();
                next.document = Some(key);
            }
            Navigate::Close(key) => {
                self.tabs.retain(|k| k != &key);
                self.samples.remove(&key);
                if self.current.document.as_ref() != Some(&key) {
                    return Ok(());
                }
                next.node = self.current.node.clone();
            }
            Navigate::DocumentSample { document, sample } => {
                if !Self::has_sample(view, &document, &sample) {
                    return Err(Error("sample unavailable".into()));
                }
                next.node = view.view.documents[&document].node.clone();
                self.samples.insert(document.clone(), sample.clone());
                next.document = Some(document);
                next.sample = Some(sample);
            }
            Navigate::Sample(id) => {
                let Some(key) = &self.current.document else {
                    return Err(Error("sample unavailable".into()));
                };
                if !Self::has_sample(view, key, &id) {
                    return Err(Error("sample unavailable".into()));
                }
                self.samples.insert(key.clone(), id.clone());
                next = self.current.clone();
                next.sample = Some(id);
            }
            Navigate::Back => match self.history.pop() {
                Some(loc) => next = loc,
                None => return Ok(()),
            },
            Navigate::Forward => match self.forward.pop() {
                Some(loc) => next = loc,
                None => return Ok(()),
            },
            _ => return Err(Error("unknown research node".into())),
        }
        if let Some(key) = &next.document {
            if !self.tabs.contains(key) {
                self.tabs.push(key.clone())
            }
        }
        if next != self.current {
            let old = std::mem::replace(&mut self.current, next);
            if back {
                self.forward.push(old);
            } else if !old.node.is_empty() {
                self.history.push(old)
            }
            if !back && !forward {
                self.forward.clear();
                reclaim_history_buffer(&mut self.forward);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "command", content = "arg", rename_all = "snake_case")]
pub enum Command {
    SetRevision(RevSpec),
    Select(String),
    SelectNext,
    SelectPrev,
    SetFilter(QueueFilter),
    ToggleAuthorFilter,
    ToggleReadyFilter,
    SetFilterText(String),
    /// Freeze the selected record at the current revision in the state file.
    Capture,
    ResetLayout,
}

/// What a command did, for the status bar.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Effect {
    pub changed: bool,
    pub message: Option<String>,
    /// The frozen selection a `Capture` produced.
    pub captured: Option<Value>,
}

pub struct CommandInfo {
    pub name: &'static str,
    pub key: &'static str,
    pub help: &'static str,
}

/// Default keys. The window binds exactly these; `docs/UI-WALKTHROUGH.md` uses the same table.
pub const CATALOG: &[CommandInfo] = &[
    CommandInfo {
        name: "select_next",
        key: "J / Down",
        help: "next row of the queue",
    },
    CommandInfo {
        name: "select_prev",
        key: "K / Up",
        help: "previous row of the queue",
    },
    CommandInfo {
        name: "toggle_author_filter",
        key: "A",
        help: "show only records that need the author",
    },
    CommandInfo {
        name: "toggle_ready_filter",
        key: "E",
        help: "show only records that are ready",
    },
    CommandInfo {
        name: "set_filter_text",
        key: "Ctrl+K",
        help: "filter by id or title; Enter on a full identifier selects that record, also outside the queue",
    },
    CommandInfo {
        name: "set_revision",
        key: "Ctrl+R",
        help: "choose the revision to view: HEAD, a tag, or any typed revision such as 9444f6d^",
    },
    CommandInfo {
        name: "capture",
        key: "Ctrl+S",
        help: "freeze the selected record at this revision",
    },
    CommandInfo {
        name: "reset_layout",
        key: "Ctrl+Shift+0",
        help: "restore the default panel layout",
    },
    CommandInfo {
        name: "open_projects",
        key: "Ctrl+O",
        help: "the projects dialog: choose, add or remove projects and projects folders (window only)",
    },
    CommandInfo {
        name: "toggle_left",
        key: "Ctrl+B",
        help: "hide or show the left region (Explorer) and put it back where it was (window only)",
    },
    CommandInfo {
        name: "toggle_bottom",
        key: "Ctrl+J",
        help: "hide or show the bottom region (History) and put it back where it was (window only)",
    },
    CommandInfo {
        name: "refresh",
        key: "F5",
        help: "read HEAD again; until then the window shows the commit it opened (window only)",
    },
    CommandInfo {
        name: "focus_next_panel",
        key: "Tab / Shift+Tab",
        help: "move focus to the next or previous panel (window only)",
    },
    CommandInfo {
        name: "close_tab",
        key: "Ctrl+W",
        help: "close the focused tab; refused for the Queue (window only)",
    },
    CommandInfo {
        name: "close_picker",
        key: "Esc",
        help: "close the revision picker or the filter box (window only)",
    },
];

fn changed(message: impl Into<Option<String>>) -> Effect {
    Effect {
        changed: true,
        message: message.into(),
        captured: None,
    }
}

/// Applies one command. On error the state is unchanged, so a refused command never leaves the
/// window half-updated. `store` is the state file; only `Capture` needs it.
pub fn apply(
    ui: &mut UiState,
    session: &Session,
    store: Option<&mut State>,
    cmd: Command,
) -> Result<Effect> {
    match cmd {
        Command::SetRevision(rev) => {
            let commit = session.resolve(&rev)?;
            // A typed name is pinned to the commit it names now (REVIEW-UI1 U7); "HEAD" stays the
            // session's head, which only moves on an explicit refresh (U6).
            let (spec, label) = match rev {
                RevSpec::Commit(name) if name.trim() == "HEAD" => (RevSpec::Head, None),
                RevSpec::Commit(name) => (RevSpec::Commit(commit.clone()), Some(name)),
                RevSpec::Head => (RevSpec::Head, None),
            };
            ui.revision = spec;
            ui.revision_label = label;
            Ok(changed(format!(
                "viewing {}",
                crate::git::Git::short(&commit)
            )))
        }
        Command::Select(id) => {
            let id = id.trim().to_string();
            let format_char = |c: char| {
                matches!(
                    c,
                    '\u{00AD}'
                        | '\u{200B}'..='\u{200F}'
                        | '\u{202A}'..='\u{202E}'
                        | '\u{2060}'..='\u{2064}'
                        | '\u{2066}'..='\u{2069}'
                        | '\u{FEFF}'
                )
            };
            if id.is_empty()
                || id
                    .chars()
                    .any(|c| c.is_whitespace() || c.is_control() || format_char(c))
            {
                return Err(Error(format!("{id:?} is not an identifier")));
            }
            // Identifiers are upper case; `c-0013` means C-0013 (REVIEW-UI1 U3).
            let upper = id.to_ascii_uppercase();
            let id = if crate::record::is_id(&upper) {
                upper
            } else {
                id
            };
            ui.selected = Some(id);
            Ok(changed(None))
        }
        Command::SelectNext | Command::SelectPrev => {
            let rows = session.queue(&ui.revision, &ui.filter)?.rows;
            let sel = ui.selected.as_deref();
            let next = if cmd == Command::SelectNext {
                next_row(&rows, sel)
            } else {
                prev_row(&rows, sel)
            };
            let moved = next != ui.selected;
            if next.is_some() {
                ui.selected = next;
            }
            Ok(Effect {
                changed: moved,
                ..Effect::default()
            })
        }
        Command::SetFilter(f) => {
            ui.filter = f;
            Ok(changed(None))
        }
        Command::ToggleAuthorFilter => {
            ui.filter.only_author = !ui.filter.only_author;
            Ok(changed(None))
        }
        Command::ToggleReadyFilter => {
            ui.filter.only_ready = !ui.filter.only_ready;
            Ok(changed(None))
        }
        Command::SetFilterText(t) => {
            // Stored as typed: the window shows this text back in its filter box, so trimming here
            // would eat the space between two typed words. The queue trims when it filters (U12).
            ui.filter.text = t;
            Ok(changed(None))
        }
        Command::Capture => {
            let id = ui
                .selected
                .clone()
                .ok_or_else(|| Error("nothing is selected".into()))?;
            let store = store.ok_or_else(|| Error("no state file is open".into()))?;
            let commit = session.resolve(&ui.revision)?;
            let snap =
                store.capture_labeled(session.git(), &id, &commit, ui.revision_label.as_deref())?;
            Ok(Effect {
                changed: false,
                message: Some(format!("froze {id} at {}", crate::git::Git::short(&commit))),
                captured: Some(snap),
            })
        }
        Command::ResetLayout => {
            ui.layout = None;
            Ok(changed("layout reset".to_string()))
        }
    }
}

/// Applies commands in order, as the window would, and returns each step's effect and the final
/// window state with the views the window would draw (`pulse replay`). A refused command is
/// recorded and the replay goes on, as in the window.
pub fn replay(
    session: &Session,
    mut ui: UiState,
    mut store: Option<&mut State>,
    commands: Vec<Command>,
) -> Result<Value> {
    let mut steps = Vec::new();
    for c in commands {
        let shown = serde_json::to_value(&c)?;
        match apply(&mut ui, session, store.as_deref_mut(), c) {
            Ok(e) => steps.push(serde_json::json!({"command": shown, "ok": true, "effect": e})),
            Err(e) => steps
                .push(serde_json::json!({"command": shown, "ok": false, "error": e.to_string()})),
        }
    }
    let queue = session.queue(&ui.revision, &ui.filter)?;
    let inspector = match &ui.selected {
        Some(id) => Some(session.inspect(&ui.revision, id)?),
        None => None,
    };
    // The correction overlay the window shows when viewing an earlier revision.
    let retro = match (&ui.selected, &ui.revision) {
        (Some(id), RevSpec::Commit(_)) => session.retro(id, &ui.revision, &RevSpec::Head).ok(),
        _ => None,
    };
    Ok(serde_json::json!({
        "steps": steps,
        "ui": ui.to_value(),
        "queue": queue,
        "inspector": inspector,
        "retro": retro,
    }))
}
