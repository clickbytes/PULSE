//! In-memory claim buffers belong to the exact authoring origin.
mod form;
mod from_finding;
#[cfg(test)]
mod tests;
use super::*;
use pulse::{
    command::Location,
    solution::draft::{ClaimDraft, ClaimDraftPreview, DraftAvailability},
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

impl Studio {
    pub(super) fn draft_view(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        let Some(key) = draft_key(&self.opened_from, w) else {
            return;
        };
        let selection = &self.nav.current;
        let b = self
            .drafts
            .buffers
            .entry(key.clone())
            .or_insert_with(|| Buffer {
                claim: ClaimDraft {
                    study: study(w, selection),
                    ..Default::default()
                },
                ..Default::default()
            });
        let mut export = None;
        egui::ScrollArea::vertical().id_salt(("claim",&key)).show(ui, |ui| {
            ui.push_id(("draft", &key), |ui| {
                ui.add_enabled_ui(self.pending.is_none(), |ui| {
                    ui.strong(l.t("New claim", "Nowa teza"));
                    ui.weak(l.t("This draft stays in memory until you quit. Export creates a separate Markdown file.", "Szkic pozostanie w pamięci do zamknięcia aplikacji. Eksport tworzy osobny plik Markdown."));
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
        if let Some((preview, path)) = export {
            let origin = self.opened_from.clone();
            let workspace = w.clone();
            self.run(move || {
                let r = &workspace.receipt;
                paths::current_manifest(origin.manifest_path(), &r.manifest_hash, &r.manifest)?;
                preview.export(&workspace, &path, &origin.protected())?;
                Ok(Outcome::Saved(format!(
                    "{} · {}",
                    l.t("Draft exported", "Wyeksportowano szkic"),
                    path.display()
                )))
            })
        }
    }
}
