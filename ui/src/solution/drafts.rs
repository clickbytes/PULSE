//! Claim buffers belong to the exact authoring origin. Each buffer is also saved in the window's
//! own state (`Preferences::drafts`), never in a research source, so a draft survives a restart.
mod form;
mod from_finding;
mod from_range;
#[cfg(test)]
mod tests;
use super::*;
use pulse::{
    command::Location,
    solution::draft::{
        saved::{DraftProblem, SavedDraft, SavedSample},
        ClaimDraft, ClaimDraftPreview, DraftAvailability,
    },
    verification::{paths, FrozenSample},
};
use std::collections::BTreeMap;
use widgets::{card, identifier, reveal_focus, text_field, Lang};

#[derive(Default)]
pub(super) struct Desk {
    pub shown: bool,
    buffers: BTreeMap<String, Buffer>,
}

#[derive(Default)]
struct Buffer {
    claim: ClaimDraft,
    sample: Option<FrozenSample>,
    preview: Option<ClaimDraftPreview>,
    output: String,
    discard: bool,
    error: Option<String>,
    /// What a restored draft could not bring back exactly (shown until the user acts on it).
    notices: Vec<DraftProblem>,
    /// A saved sample pin that was not restored. It is saved again unchanged until the user
    /// forgets it, attaches a sample, or discards the draft; nothing else takes its place.
    lost_pin: Option<SavedSample>,
    /// The draft was exported: its saved copy is gone, and it is saved again after the next edit.
    exported: bool,
}

impl Desk {
    pub fn reload(&mut self) {
        self.shown = false;
        for b in self.buffers.values_mut() {
            b.invalidate();
        }
    }
}

fn study(w: &SolutionView, location: &Location) -> String {
    let node = if let Some(e) = &location.experiment {
        w.view.experiments.get(&e.id).map(|e| &e.node)
    } else if let Some(key) = &location.document {
        w.view.documents.get(key).map(|d| &d.node)
    } else {
        Some(&location.node)
    };
    node.filter(|id| {
        w.manifest
            .nodes
            .iter()
            .any(|n| n.kind == Kind::Research && &n.id == *id)
    })
    .cloned()
    .unwrap_or_default()
}

fn draft_key(origin: &OpenedFrom, w: &SolutionView) -> Option<String> {
    let manifest = &w.receipt.manifest_hash;
    match origin {
        OpenedFrom::Memory => Some(manifest.clone()),
        OpenedFrom::Manifest { path, .. } => {
            let mut sources = Vec::new();
            for (repo, local) in &w.mapping {
                sources.push(match local.provider {
                    pulse::solution::Provider::Folder => 0,
                    pulse::solution::Provider::Git => 1,
                });
                for field in [repo.as_bytes(), local.path.as_os_str().as_encoded_bytes()] {
                    sources.extend_from_slice(&field.len().to_le_bytes());
                    sources.extend_from_slice(field);
                }
            }
            Some(format!(
                "{}/map/{}",
                at_path(manifest.clone(), path),
                digest(&sources)
            ))
        }
        OpenedFrom::Receipt(_) => None,
    }
}

/// The most drafts kept in the window state. Past it the oldest readable entries are dropped,
/// without a message, but never one that has a buffer in this window.
const KEPT: usize = 20;

impl Studio {
    /// Makes sure the buffer for `key` exists. A new one is the saved draft for this key restored
    /// against `w`, else (after a restart with another manifest or other applied sources) the saved
    /// draft of the same origin that no live buffer holds, else an empty one for the selected study.
    pub(super) fn draft_buffer(&mut self, key: &str, w: &SolutionView) {
        if self.drafts.buffers.contains_key(key) {
            return;
        }
        let origin = self.opened_from.visit_key(&w.manifest);
        let live = &self.drafts.buffers;
        let known = self.prefs.drafts.iter().filter_map(SavedEntry::known);
        let found = known
            .clone()
            .find(|d| d.key() == key)
            .or_else(|| {
                known
                    .clone()
                    .find(|d| d.origin() == origin && !live.contains_key(d.key()))
            })
            .cloned();
        let buffer = match found {
            Some(saved) => {
                // An entry found under another key is moved to this key. It is removed here and
                // written again just below, with no step between that can fail.
                if saved.key() != key {
                    self.prefs
                        .drafts
                        .retain(|e| e.known().is_none_or(|d| d.key() != saved.key()));
                }
                let restored = saved.restore(w, key);
                Buffer {
                    claim: restored.claim,
                    sample: restored.sample,
                    lost_pin: restored.lost_pin,
                    notices: restored.problems,
                    ..Default::default()
                }
            }
            None => Buffer {
                claim: ClaimDraft {
                    study: study(w, &self.nav.current),
                    ..Default::default()
                },
                ..Default::default()
            },
        };
        self.drafts.buffers.insert(key.into(), buffer);
        self.save_draft(key, w);
    }

    /// Writes the buffer for `key` to the saved preferences, or removes its entry when the draft is
    /// blank, discarded or exported.
    pub(super) fn save_draft(&mut self, key: &str, w: &SolutionView) {
        let Some(b) = self.drafts.buffers.get(key) else {
            return;
        };
        let want = if b.exported {
            None
        } else {
            let pin = b
                .sample
                .as_ref()
                .map(SavedSample::of)
                .or_else(|| b.lost_pin.clone());
            let origin = self.opened_from.visit_key(&w.manifest);
            let saved = SavedDraft::capture(key, &origin, &w.receipt.manifest_hash, &b.claim, pin);
            (!saved.is_blank()).then_some(saved)
        };
        let drafts = &mut self.prefs.drafts;
        let at = drafts
            .iter()
            .position(|e| e.known().is_some_and(|d| d.key() == key));
        match (at, want) {
            (Some(i), Some(d)) => {
                let slot = SavedEntry::Known(d);
                if drafts[i] != slot {
                    drafts[i] = slot;
                }
            }
            (Some(i), None) => {
                drafts.remove(i);
            }
            (None, Some(d)) => {
                drafts.insert(0, SavedEntry::Known(d));
                let live = &self.drafts.buffers;
                let mut known = 0;
                drafts.retain(|e| {
                    known += usize::from(e.known().is_some());
                    e.known()
                        .is_none_or(|d| known <= KEPT || live.contains_key(d.key()))
                });
            }
            (None, None) => {}
        }
    }

    /// The export of the buffer for `key` succeeded: its saved copy is removed. The text stays in
    /// the window until the next edit, which saves it again.
    pub(super) fn draft_exported(&mut self, key: &str) {
        if let Some(b) = self.drafts.buffers.get_mut(key) {
            b.exported = true;
        }
        self.prefs
            .drafts
            .retain(|e| e.known().is_none_or(|d| d.key() != key));
    }

    pub(super) fn draft_view(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        let Some(key) = draft_key(&self.opened_from, w) else {
            return;
        };
        self.draft_buffer(&key, w);
        let selection = &self.nav.current;
        let Some(b) = self.drafts.buffers.get_mut(&key) else {
            return;
        };
        let mut export = None;
        egui::ScrollArea::vertical().id_salt(("claim",&key)).show(ui, |ui| {
            ui.push_id(("draft", &key), |ui| {
                ui.add_enabled_ui(self.pending.is_none(), |ui| {
                    ui.strong(l.t("New claim", "Nowa teza"));
                    ui.weak(l.t("This draft is kept in the window's own state and comes back after a restart. Export creates a separate Markdown file.", "Szkic jest zapisany w stanie okna i wraca po ponownym uruchomieniu. Eksport tworzy osobny plik Markdown."));
                    form::notices(ui, l, b);
                    b.fields(ui,l,w,selection);
                    if let Some(p) = &b.preview {
                        if form::review(ui,l,p,&mut b.output) {
                            export = Some((p.clone(),PathBuf::from(&b.output)));
                        }
                    }
                    if b.discard(ui,l) {
                        *b = Buffer::default();
                    }
                });
            });
        });
        let export_key = key.clone();
        if let Some((preview, path)) = export {
            let origin = self.opened_from.clone();
            let workspace = w.clone();
            self.run(move || {
                let r = &workspace.receipt;
                paths::current_manifest(origin.manifest_path(), &r.manifest_hash, &r.manifest)?;
                preview.export(&workspace, &path, &origin.protected())?;
                Ok(Outcome::DraftExported(
                    key,
                    format!(
                        "{} · {}",
                        l.t("Draft exported", "Wyeksportowano szkic"),
                        path.display()
                    ),
                ))
            })
        }
        self.save_draft(&export_key, w);
    }
}
