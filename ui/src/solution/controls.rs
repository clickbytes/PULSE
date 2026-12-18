use super::*;
use widgets::{card, field, Lang};
impl Studio {
    pub(super) fn toolbar(&mut self, ui: &mut Ui, l: Lang, w: Option<&SolutionView>) {
        ui.horizontal_wrapped(|ui| {
            ui.heading(theme::heading("PULSE", theme::size::TITLE()).color(theme::ACCENT_TEXT()));
            ui.strong(l.t("Research solution", "Rozwiązanie badawcze"));
            if ui.button(l.t("Projects", "Projekty")).clicked() {
                self.active = false
            }
            if ui.button("PL / EN").clicked() {
                self.prefs.pl = !self.prefs.pl
            }
            if self.startup.shown {
                return;
            }
            self.review_button(ui, l);
            if let Some(w) = w {
                if let Some((path, revision, id)) = self.inspector_target(w) {
                    if ui
                        .button(l.t("Inspect Git record", "Otwórz rekord Git"))
                        .on_hover_text(l.t("Return with Ctrl+Shift+O", "Powrót przez Ctrl+Shift+O"))
                        .clicked()
                    {
                        self.inspect = Some((path, revision, id));
                    }
                }
                if ui.button(l.t("Setup", "Konfiguracja")).clicked() {
                    self.drafts.shown = false;
                    self.settings = true
                }
                if ui.button(l.t("Research", "Badania")).clicked() {
                    self.drafts.shown = false;
                    self.settings = false;
                    self.inbox.close();
                    self.checks.shown = false;
                }
                if ui.button(l.t("Checks", "Weryfikacja")).clicked() {
                    self.drafts.shown = false;
                    self.settings = false;
                    self.inbox.close();
                    self.checks.shown = true;
                }
                if self.inbox.available() && ui.button(l.t("Inbox", "Sprawy")).clicked() {
                    self.drafts.shown = false;
                    self.settings = false;
                    self.checks.shown = false;
                    self.inbox.open();
                }
                if self.replay.is_none() && ui.button(l.t("Draft claim", "Szkic tezy")).clicked() {
                    self.settings = false;
                    self.inbox.close();
                    self.checks.shown = false;
                    self.drafts.shown = true;
                }
                if ui
                    .add_enabled(
                        self.pending.is_none(),
                        egui::Button::new(l.t("Refresh · F5", "Odśwież · F5")),
                    )
                    .clicked()
                {
                    self.reload()
                }
                if self.replay.is_some() {
                    ui.colored_label(
                        theme::AMBER(),
                        l.t("Historical snapshot", "Zapis historyczny"),
                    );
                }
                let n = w.manifest.repositories.len();
                ui.add(
                    egui::Label::new(format!(
                        "{} / {n} {}",
                        n - w.view.unavailable.len(),
                        l.t("sources", "źródeł")
                    ))
                    .extend(),
                );
                if !w.view.problems.is_empty() {
                    ui.colored_label(
                        theme::AMBER(),
                        format!("{} {}", w.view.problems.len(), l.t("warnings", "ostrzeżeń")),
                    );
                }
            }
        });
    }
    // The original inspector resolves aliases at the root of a single committed tree.
    fn inspector_target(&self, w: &SolutionView) -> Option<(String, String, String)> {
        let doc = w.view.documents.get(self.nav.current.document.as_ref()?)?;
        if doc.kind == "markdown" || doc.path != format!("{}/{}.md", doc.kind, doc.id) {
            return None;
        }
        let v = w.receipt.versions.get(&doc.repo)?;
        if v.provider != Provider::Git {
            return None;
        }
        let sha = v.revision.split_once(':')?.1;
        Some((
            w.mapping.get(&doc.repo)?.path.to_str()?.to_owned(),
            sha.into(),
            doc.id.clone(),
        ))
    }
    pub(super) fn setup(&mut self, ui: &mut Ui, l: Lang, w: Option<&SolutionView>) {
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            card(ui, l.t("Open solution", "Otwórz rozwiązanie"), |ui| {
                field(ui, "research.solution.json", &mut self.file);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(l.t("Open", "Otwórz")).clicked() {
                        self.load(false)
                    }
                    for recent in self.prefs.recent.clone() {
                        if ui.link(&recent).clicked() {
                            self.file = recent;
                            self.load(false)
                        }
                    }
                });
            });
            if let Some(w) = w {
                self.mapping_form(ui, l, w);
                self.review_form(ui, l);
            }
            self.history_form(ui, l);
            if let Some(w) = w {
                self.registration_form(ui, l, w);
            }
            self.bookmark_list(ui, l);
            self.creator(ui, l);
            self.widget_options(ui, l);
        });
    }
    fn mapping_form(&mut self, ui: &mut Ui, l: Lang, w: &SolutionView) {
        card(ui, l.t("Local copies", "Lokalne kopie"), |ui| {
            ui.weak(l.t(
                "Git reads commits. Folder reads files under listed roots.",
                "Git czyta zatwierdzone wersje. Katalog obejmuje pliki w podanych zakresach.",
            ));
            for r in &w.manifest.repositories {
                ui.push_id(&r.id, |ui| {
                    ui.strong(format!("{} · {}", r.name, r.id));
                    for (n, b) in w.manifest.uses(&r.id) {
                        ui.weak(format!("{}  ·  {}  /  {}", n.name, l.role(b.role), b.root));
                    }
                    if let Some(reason) = w.view.unavailable.get(&r.id) {
                        ui.colored_label(theme::AMBER(), reason);
                    }
                    let mut local = self.mapping.get(&r.id).cloned().unwrap_or(Local {
                        provider: Provider::Folder,
                        path: Default::default(),
                    });
                    let mut path = local.path.display().to_string();
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut local.provider, Provider::Git, "Git");
                        ui.selectable_value(
                            &mut local.provider,
                            Provider::Folder,
                            l.t("Folder", "Katalog"),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut path)
                                .hint_text(l.t("Local path", "Ścieżka lokalna")),
                        );
                    });
                    local.path = path.into();
                    self.mapping.insert(r.id.clone(), local);
                    ui.separator();
                });
            }
            if ui
                .button(l.t("Apply mappings", "Zastosuj powiązania"))
                .clicked()
            {
                self.mapping.retain(|_, v| !v.path.as_os_str().is_empty());
                self.reload_sources(true);
            }
        });
    }
    fn history_form(&mut self, ui: &mut Ui, l: Lang) {
        card(ui, l.t("History", "Historia"), |ui| {
            field(ui, l.t("Snapshot file", "Plik zapisu"), &mut self.save_path);
            ui.horizontal_wrapped(|ui| {
                if ui.button(l.t("Reopen snapshot", "Otwórz zapis")).clicked() {
                    self.load(true)
                }
                if let Some(w) = self.workspace.clone() {
                    if let Some(v) = self
                        .prefs
                        .visits
                        .get(&self.opened_from.visit_key(&w.manifest))
                        .filter(|_| self.startup.active.is_none())
                    {
                        ui.weak(format!(
                            "{} · {}",
                            l.t("Confirmed visit", "Potwierdzona wizyta"),
                            v.file
                        ));
                    }
                    if ui
                        .button(l.t("Compare with snapshot", "Porównaj z zapisem"))
                        .clicked()
                    {
                        let file = self.save_path.clone();
                        let view = w.clone();
                        self.run(move || {
                            Ok(Outcome::Compared(
                                view.changes(&Receipt::read(Path::new(&file))?)?,
                            ))
                        });
                    }
                    self.compare_selected(ui, l, &w);
                    self.bookmark_button(ui, l, &w);
                    let size: u64 = w
                        .receipt
                        .versions
                        .values()
                        .filter(|v| v.provider == Provider::Folder)
                        .flat_map(|v| v.files.values())
                        .map(|s| s.bytes)
                        .fold(0, u64::saturating_add);
                    ui.checkbox(
                        &mut self.keep,
                        format!(
                            "{} ({size} B)",
                            l.t("Keep folder bytes", "Zachowaj kopie plików")
                        ),
                    );
                    let eligible = self.replay.is_none()
                        && w.view.unavailable.is_empty()
                        && w.view.problems.is_empty();
                    ui.add_enabled(
                        eligible,
                        egui::Checkbox::new(
                            &mut self.confirm,
                            l.t("Confirm visit on save", "Potwierdź wizytę przy zapisie"),
                        ),
                    )
                    .on_disabled_hover_text(l.t(
                        "Requires complete live sources",
                        "Wymagane kompletne bieżące źródła",
                    ));
                    let can_save = pins::snapshot_hint(ui, l, &self.nav.current);
                    if ui
                        .add_enabled(
                            can_save,
                            egui::Button::new(l.t("Save new snapshot", "Zapisz nową sesję")),
                        )
                        .clicked()
                    {
                        let file = self.save_path.clone();
                        let keep = self.keep;
                        let selection = self.nav.current.clone();
                        let confirm = eligible && std::mem::take(&mut self.confirm);
                        let registration = self.startup.active.clone().filter(|_| confirm);
                        let origin = self.opened_from.clone();
                        self.run(move || {
                            if let Some(reg) = &registration {
                                if !origin.manifest_path().is_some_and(|p| reg.matches(p, &w)) {
                                    return Err(Error(
                                        "startup location changed, reopen before confirming".into(),
                                    ));
                                }
                            }
                            pins::save(&w, Path::new(&file), keep, selection)?;
                            let visit = (confirm && registration.is_none())
                                .then(|| Visit::from_snapshot(file.clone(), &w))
                                .transpose()?;
                            let updated = registration
                                .map(|r| r.with_baseline(&w, Path::new(&file)).map(Box::new))
                                .transpose()?;
                            Ok(Outcome::Captured(file, visit, updated))
                        })
                    }
                }
            });
            for name in self.prefs.snapshots.clone() {
                if ui.link(&name).clicked() {
                    self.save_path = name;
                    self.load(true)
                }
            }
        });
    }
    fn creator(&mut self, ui: &mut Ui, l: Lang) {
        card(ui, l.t("New research", "Nowe badanie"), |ui| {
            field(ui, l.t("Local folder", "Katalog lokalny"), &mut self.folder);
            if ui
                .add_enabled(
                    !self.folder.trim().is_empty(),
                    egui::Button::new(
                        l.t("Open folder without saving", "Otwórz katalog bez zapisu"),
                    ),
                )
                .clicked()
            {
                let path = self.folder.trim().into();
                self.file.clear();
                self.mapping = Mapping::from([(
                    "main".into(),
                    Local {
                        provider: Provider::Folder,
                        path,
                    },
                )]);
                match template(false) {
                    Ok(raw) => self.refresh(raw),
                    Err(e) => self.error(e),
                }
            }
            ui.horizontal_wrapped(|ui| {
                for (group, title) in [
                    (false, l.t("Single research", "Jedno badanie")),
                    (true, l.t("Group", "Grupa")),
                ] {
                    if ui.button(title).clicked() {
                        match template(group) {
                            Ok(raw) => {
                                self.editor = raw;
                                self.file.clear();
                                self.mapping.clear();
                                self.workspace = None;
                                self.opened_from = OpenedFrom::Memory;
                                self.bookmarks.active = None;
                                self.startup.installed();
                                self.replay = None;
                                if !self.folder.trim().is_empty() {
                                    self.mapping.insert(
                                        "main".into(),
                                        Local {
                                            path: self.folder.trim().into(),
                                            provider: Provider::Folder,
                                        },
                                    );
                                }
                            }
                            Err(e) => self.error(e),
                        }
                    }
                }
            });
            ui.weak(l.t(
                "Edit the preview. Save creates a new file at the path above.",
                "Edytuj podgląd. Zapis utworzy nowy plik pod ścieżką podaną u góry.",
            ));
            let editor = ui.label("Manifest JSON");
            ui.add(
                egui::TextEdit::multiline(&mut self.editor)
                    .code_editor()
                    .desired_rows(10)
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(editor.id);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(l.t("Preview without saving", "Podgląd bez zapisu"))
                    .clicked()
                {
                    self.refresh(self.editor.clone())
                }
                if ui.button(l.t("Create file", "Utwórz plik")).clicked() {
                    let file = self.file.clone();
                    let raw = self.editor.clone();
                    self.run(move || {
                        Manifest::parse(&raw)?;
                        create(Path::new(&file), raw.as_bytes())?;
                        Ok(Outcome::Saved(file))
                    });
                }
            });
        });
    }
    fn widget_options(&mut self, ui: &mut Ui, l: Lang) {
        card(ui, l.t("Visible widgets", "Widoczne widżety"), |ui| {
            for kind in Widget::ALL {
                let mut on = !self.prefs.hidden.contains(&kind);
                if ui.checkbox(&mut on, l.title(kind)).changed() {
                    self.prefs.hidden.retain(|x| *x != kind);
                    if !on {
                        self.prefs.hidden.push(kind)
                    }
                }
            }
        });
    }
}
fn template(group: bool) -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| Error(e.to_string()))?;
    let id = format!("{:032x}", u128::from_le_bytes(bytes));
    let mut nodes = vec![Node {
        id: "study".into(),
        name: "Research".into(),
        kind: Kind::Research,
        children: vec![],
        bindings: vec![Binding {
            repo: "main".into(),
            role: Role::Main,
            root: ".".into(),
        }],
    }];
    if group {
        nodes.insert(
            0,
            Node {
                id: "program".into(),
                name: "Program".into(),
                kind: Kind::Group,
                children: vec!["study".into()],
                bindings: vec![],
            },
        )
    }
    Ok(serde_json::to_string_pretty(&Manifest {
        experiments: Vec::new(),
        format_version: 1,
        framework: "research-boilerplate".into(),
        lab_id: format!("lab-{id}"),
        solution_id: id,
        entry: nodes[0].id.clone(),
        nodes,
        repositories: vec![Repository {
            id: "main".into(),
            name: "Main".into(),
        }],
        widgets: vec![],
        group_by: GroupBy::Kind,
    })?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_wizard_templates_produce_valid_unique_solutions() {
        let group = Manifest::parse(&template(true).unwrap()).unwrap();
        let single = Manifest::parse(&template(false).unwrap()).unwrap();
        assert_eq!(group.nodes[0].kind, Kind::Group);
        assert_eq!(single.nodes[0].kind, Kind::Research);
        assert_ne!(group.solution_id, single.solution_id);
    }
}
