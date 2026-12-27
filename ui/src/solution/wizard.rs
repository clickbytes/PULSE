//! Staged solution authoring. Structural edits have no access to the filesystem.
use super::*;
use widgets::{field, reveal_focus, Lang};
#[cfg(test)]
mod tests;

pub(super) struct Wizard {
    form: authoring::Form,
    original: String,
    initial: String,
    preview: Option<Preview>,
    destination: String,
    mapping: Mapping,
    suspended: Option<Suspended>,
}

// A new solution has no active pin or reload target. Keep the previous
// selection available to restore if the author cancels the template.
struct Suspended {
    workspace: Option<Arc<SolutionView>>,
    pin: Option<pulse::solution::pins::SavedPin>,
}

#[derive(Clone)]
pub(super) struct Created {
    path: PathBuf,
    target: PathBuf,
}

struct Preview {
    raw: String,
    created: Option<Created>,
}

enum Action {
    Review,
    Edit,
    Apply,
    Discard,
    Create,
    Open,
    Live,
}

pub(super) fn source_row(
    ui: &mut Ui,
    l: Lang,
    manifest: &Manifest,
    repo: &Repository,
    mapping: &mut Mapping,
    unavailable: Option<&String>,
) {
    ui.strong(format!("{} · {}", repo.name, repo.id));
    for (node, binding) in manifest.uses(&repo.id) {
        ui.weak(format!(
            "{} · {} · {} / {}",
            node.name,
            node.id,
            l.role(binding.role),
            binding.root
        ));
    }
    if let Some(reason) = unavailable {
        ui.colored_label(theme::AMBER(), reason);
    }
    let local = mapping.entry(repo.id.clone()).or_insert_with(|| Local {
        provider: Provider::Folder,
        path: Default::default(),
    });
    let mut path = local.path.display().to_string();
    ui.horizontal_wrapped(|ui| {
        for (provider, label) in [
            (Provider::Git, "Git"),
            (Provider::Folder, l.t("Folder", "Katalog")),
        ] {
            let response = reveal_focus(ui.selectable_value(&mut local.provider, provider, label));
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_label(format!("{label} · {}", repo.id))
            });
        }
    });
    let label = format!("{} · {}", l.t("Local path", "Ścieżka lokalna"), repo.id);
    if widgets::text_field(ui, &label, &mut path, 1) {
        local.path = path.into();
    }
}

impl Wizard {
    fn new(raw: &str, mapping: Mapping) -> Result<Self> {
        let manifest = Manifest::parse(raw)?;
        Ok(Self {
            original: raw.into(),
            initial: serde_json::to_string(&manifest)?,
            form: authoring::Form::new(manifest),
            destination: String::new(),
            mapping,
            preview: None,
            suspended: None,
        })
    }

    fn review(&mut self) -> Result<()> {
        if self.form.pending_edits() {
            return Err(Error("Finish the current change before preview".into()));
        }
        let manifest = self.form.manifest();
        manifest.validate()?;
        let raw = if serde_json::to_string(manifest)? == self.initial {
            self.original.clone()
        } else {
            serde_json::to_string_pretty(manifest)?
        };
        self.preview = Some(Preview { raw, created: None });
        Ok(())
    }

    fn show(&mut self, ui: &mut Ui, l: Lang) -> Option<Action> {
        let mut action = None;
        let mut button = |ui: &mut Ui, enabled: bool, label: &str, command: Action| {
            if reveal_focus(ui.add_enabled(enabled, egui::Button::new(label))).clicked() {
                action = Some(command);
            }
        };
        let Some(preview) = &self.preview else {
            let ready = !self.form.pending_edits();
            ui.horizontal_wrapped(|ui| {
                button(
                    ui,
                    ready,
                    l.t("Review structure", "Sprawdź strukturę"),
                    Action::Review,
                );
                button(
                    ui,
                    true,
                    l.t("Discard form edits", "Porzuć zmiany formularza"),
                    Action::Discard,
                );
            });
            ui.separator();
            let count = self.form.manifest().repositories.len();
            self.form.show(ui, l);
            let repos = &self.form.manifest().repositories;
            if repos.len() < count {
                self.mapping
                    .retain(|id, _| repos.iter().any(|r| r.id == *id));
            }
            return action;
        };
        let m = self.form.manifest();
        ui.horizontal_wrapped(|ui| {
            button(
                ui,
                true,
                l.t("Back to form", "Wróć do formularza"),
                Action::Edit,
            );
            button(
                ui,
                true,
                l.t("Use in JSON editor", "Przenieś do edytora JSON"),
                Action::Apply,
            );
        });
        ui.separator();
        widgets::paired(ui, |ui, side| {
            if side == 0 {
                structure(ui, l, m, &preview.raw);
                widgets::card(ui, l.t("Portable file", "Plik rozwiązania"), |ui| {
                    if let Some(path) = &preview.created {
                        ui.label(path.path.display().to_string());
                        ui.weak(l.t(
                            "Open with the local sources you choose.",
                            "Otwórz z wybranymi źródłami lokalnymi.",
                        ));
                    } else {
                        field(
                            ui,
                            l.t("New file path", "Ścieżka nowego pliku"),
                            &mut self.destination,
                        );
                        ui.weak(l.t(
                    "Creates a new file without local paths. Existing files are preserved.",
                    "Tworzy nowy plik bez lokalnych ścieżek. Istniejące pliki pozostaną bez zmian.",
                ));
                        button(
                            ui,
                            !self.destination.trim().is_empty(),
                            l.t("Create file", "Utwórz plik"),
                            Action::Create,
                        );
                    }
                });
            } else {
                widgets::card(ui, l.t("Local sources", "Źródła lokalne"), |ui| {
                    ui.weak(l.t("Optional. Sources are read only when you open or preview. Git reads commits.",
                "Opcjonalne. Odczyt nastąpi przy otwarciu lub podglądzie. Git czyta zatwierdzone wersje."));
                    for index in widgets::page(ui, l, "wizard-repos", m.repositories.len()) {
                        let r = &m.repositories[index];
                        ui.push_id(&r.id, |ui| {
                            source_row(ui, l, m, r, &mut self.mapping, None);
                            ui.separator();
                        });
                    }
                    if preview.created.is_some() {
                        button(
                            ui,
                            true,
                            l.t("Open created solution", "Otwórz utworzone rozwiązanie"),
                            Action::Open,
                        );
                    } else {
                        button(
                            ui,
                            true,
                            l.t("Preview without saving", "Podgląd bez zapisu"),
                            Action::Live,
                        );
                    }
                });
            }
        });
        action
    }
}

fn structure(ui: &mut Ui, l: Lang, m: &Manifest, raw: &str) {
    widgets::card(
        ui,
        l.t("Validated structure", "Sprawdzona struktura"),
        |ui| {
            ui.label(format!(
                "{} / {} · {} {}",
                m.lab_id,
                m.solution_id,
                l.t("Entry", "Początek"),
                m.entry
            ));
            for index in widgets::page(ui, l, "wizard-structure", m.nodes.len()) {
                let n = &m.nodes[index];
                ui.label(format!(
                    "{} · {} · {}",
                    n.name,
                    n.id,
                    match n.kind {
                        Kind::Group => l.t("Group", "Grupa"),
                        Kind::Research => l.t("Research", "Badanie"),
                    }
                ));
                if !n.children.is_empty() {
                    ui.weak(format!("→ {}", n.children.join(", ")));
                }
            }
            authoring::experiment_review(ui, l, m);
            layout::review(ui, l, m);
            if widgets::disclosure(
                ui,
                "wizard-json",
                l.t("Portable manifest JSON", "Przenośny manifest JSON"),
            ) {
                ui.monospace(raw);
            }
        },
    );
}

impl Studio {
    pub(super) fn new_template(&mut self, raw: &str) {
        let mut map = Mapping::new();
        if !self.folder.trim().is_empty() {
            map.insert(
                "main".into(),
                Local {
                    provider: Provider::Folder,
                    path: self.folder.trim().into(),
                },
            );
        }
        match Wizard::new(raw, map) {
            Ok(mut wizard) => {
                wizard.suspended = Some(Suspended {
                    workspace: self.workspace.take(),
                    pin: self.bookmarks.active.take(),
                });
                self.set_wizard(wizard);
            }
            Err(error) => self.error(error),
        }
    }

    fn set_wizard(&mut self, wizard: Wizard) {
        self.message.clear();
        self.closed_tabs.clear();
        self.failed = false;
        self.wizard = Some(wizard);
    }

    pub(super) fn start_wizard(&mut self) {
        match Wizard::new(&self.editor, Mapping::new()) {
            Ok(wizard) => self.set_wizard(wizard),
            Err(error) => self.error(error),
        }
    }

    pub(super) fn preview_editor(&mut self) {
        let raw = self.editor.clone();
        if self
            .workspace
            .as_ref()
            .is_some_and(|w| w.receipt.manifest == raw)
        {
            self.refresh(raw);
        } else {
            // A reused repository ID in edited JSON carries no authority to read a local path.
            self.read_workspace(move || {
                Ok(Read::Loaded(
                    Box::new(Workspace::load(raw, &Mapping::new())?),
                    OpenedFrom::Memory,
                ))
            });
        }
    }

    pub(super) fn wizard_toolbar(&mut self, ui: &mut Ui, l: Lang) {
        ui.horizontal_wrapped(|ui| {
            ui.heading(l.t("Solution structure", "Struktura rozwiązania"));
            if reveal_focus(ui.button("PL / EN")).clicked() {
                self.prefs.pl = !self.prefs.pl;
            }
        });
    }

    pub(super) fn manifest_created(&mut self, path: Created) {
        if let Some(preview) = self.wizard.as_mut().and_then(|w| w.preview.as_mut()) {
            preview.created = Some(path);
            self.message = Lang(self.prefs.pl)
                .t("Solution file created", "Utworzono plik rozwiązania")
                .into();
            self.failed = false;
        }
    }

    pub(super) fn draw_wizard(&mut self, ui: &mut Ui, l: Lang) {
        let Some(wizard) = self.wizard.as_mut() else {
            return;
        };
        let cmd = egui::ScrollArea::vertical()
            .id_salt(("wizard", wizard.preview.is_some()))
            .show(ui, |ui| {
                ui.add_enabled_ui(self.pending.is_none(), |ui| wizard.show(ui, l))
                    .inner
            })
            .inner;
        let Some(cmd) = cmd else { return };
        self.failed = false;
        self.message.clear();
        self.closed_tabs.clear();
        match cmd {
            Action::Discard => {
                if let Some(old) = wizard.suspended.take() {
                    self.workspace = old.workspace;
                    self.bookmarks.active = old.pin;
                }
                self.wizard = None;
            }
            Action::Review => {
                if let Err(error) = wizard.review() {
                    self.error(error)
                }
            }
            Action::Edit => {
                wizard.preview = None;
            }
            Action::Apply => {
                if let Some(p) = wizard.preview.take() {
                    self.editor = p.raw;
                    if wizard.suspended.is_some() {
                        self.file.clear();
                        self.mapping.clear();
                        self.opened_from = OpenedFrom::Memory;
                        self.startup.installed();
                        self.replay = None;
                    }
                    self.wizard = None;
                    self.message = l.t("Draft in JSON editor", "Szkic w edytorze JSON").into();
                }
            }
            Action::Create => {
                let Some(p) = &wizard.preview else { return };
                let raw = p.raw.clone();
                let destination = wizard.destination.trim().to_owned();
                self.run(move || {
                    let path = std::path::absolute(destination)?;
                    Manifest::parse(&raw)?;
                    let parent = path
                        .parent()
                        .ok_or_else(|| Error("Expected a file path".into()))?;
                    let name = path
                        .file_name()
                        .ok_or_else(|| Error("Missing file name".into()))?;
                    let target = parent.canonicalize()?.join(name);
                    create(&target, raw.as_bytes())?;
                    Ok(Outcome::CreatedManifest(Created { path, target }))
                });
            }
            Action::Open | Action::Live => {
                let Some(p) = &wizard.preview else { return };
                let raw = p.raw.clone();
                let file = p.created.clone();
                let mut map = wizard.mapping.clone();
                map.retain(|_, local| !local.path.as_os_str().is_empty());
                self.read_workspace(move || {
                    let origin = if let Some(Created { path, target }) = file {
                        if path.canonicalize()? != target
                            || std::fs::read(&target)? != raw.as_bytes()
                        {
                            return Err(Error(
                                "Created manifest changed. Review sources again.".into(),
                            ));
                        }
                        OpenedFrom::Manifest {
                            path,
                            mapping: None,
                        }
                    } else {
                        OpenedFrom::Memory
                    };
                    let workspace = Workspace::load(raw, &map)?;
                    Ok(Read::Loaded(Box::new(workspace), origin))
                });
            }
        }
    }
}
