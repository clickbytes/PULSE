use super::look::{badge_on_icon, logo, status_bar, title_bar, Ink};
use super::*;
use crate::icons::Icon;
use widgets::{card, field, Lang};
/// What the top bar asks of the research window under it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TopRequest {
    Back { keyboard: bool },
    Forward,
    Browse,
    Palette,
    Help(egui::Id),
    Start(egui::Id),
    Split,
    Reset,
    Attention,
    Details,
    Bottom,
    Parts,
}

/// Narrower than this the notes on the files take a row of their own when there are several.
const ONE_ROW: f32 = 720.;

/// A line of the menu; `aside` is its count or its keys.
fn choice(ui: &mut Ui, words: &str, aside: &str) -> bool {
    let mut button = egui::Button::new(words);
    if !aside.is_empty() {
        button = button.shortcut_text(aside);
    }
    let response = ui.add(button).accessible_name(words);
    widgets::reveal_focus(response).clicked()
}

fn note(ui: &mut Ui, icon: Icon, text: &str, tone: Option<Ink>) {
    let room = ui.available_width();
    let item = status_bar::Item {
        icon: Some(icon),
        text,
        hint: "",
        tone,
        click: false,
    };
    status_bar::item(ui, &item, status_bar::Look::Title, room);
}

impl Studio {
    /// The research window is what stands under the top bar.
    pub(super) fn board_shown(&self) -> bool {
        self.wizard.is_none()
            && !self.startup.shown
            && !self.settings
            && self.workspace.is_some()
            && !self.drafts.shown
            && !self.inbox.shown
            && !self.checks.shown
    }

    pub(super) fn toolbar(&mut self, ui: &mut Ui, l: Lang, w: Option<&SolutionView>) {
        self.top_request = None;
        self.browse_id = None;
        let width = ui.available_width();
        let narrow = width < workbench_layout::NARROW;
        let before = self.board_shown();
        let notes = w.is_some_and(|w| !w.view.problems.is_empty()) || self.replay.is_some();
        // The data's own warning, and the folders found where no status bar says it.
        let said =
            !self.startup.shown && w.is_some_and(|w| !before || super::board::says_made_up(w));
        let tight = width < ONE_ROW;
        let rows = tight && (notes || said);
        let bar = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            title_bar::show(ui, |ui| {
                let research = w.filter(|_| self.board_shown());
                match research {
                    Some(w) => self.board_items(ui, l, w, narrow),
                    None => {
                        logo::show(ui, !narrow);
                        if w.is_some() && !self.startup.shown {
                            self.back_to_research(ui, l);
                        }
                    }
                }
                title_bar::trailing(ui, |ui| {
                    if !rows {
                        self.notes(ui, l, w);
                    }
                    if research.is_some() {
                        self.attention_button(ui, l);
                        let help = l.t("Help", "Pomoc");
                        let word = if tight { "" } else { help };
                        let response = title_bar::button(ui, Icon::Flask, word, help, false)
                            .on_hover_text("F1");
                        if response.clicked() {
                            self.top_request = Some(TopRequest::Help(response.id));
                        }
                    }
                    self.more(ui, l, w);
                });
            });
            if rows {
                title_bar::wrapped(ui, |ui| self.notes(ui, l, w));
            }
        });
        self.title_rect = Some(bar.response.rect);
        if before != self.board_shown() {
            ui.ctx().request_repaint();
        }
    }

    fn notes(&self, ui: &mut Ui, l: Lang, w: Option<&SolutionView>) {
        if let Some(w) = w.filter(|_| !self.startup.shown) {
            self.file_notes(ui, l, w);
            // Where there is no status bar the top bar says how many folders were found.
            if !self.board_shown() {
                let text = workbench_layout::folders_found(l, w);
                note(
                    ui,
                    crate::icons::of(crate::icons::Thing::Folder),
                    &text,
                    None,
                );
            }
        }
    }

    /// The bell of the mockup: what needs attention, with its number.
    fn attention_button(&mut self, ui: &mut Ui, l: Lang) {
        let (missing, decisions) = self.attention.counts();
        let count = missing + decisions;
        let words = l.t("What needs your attention", "Co wymaga twojej uwagi");
        let name = match count {
            0 => words.to_owned(),
            count => format!("{words} · {count}"),
        };
        let response = title_bar::tool(ui, Icon::Queue, &name, false);
        if count > 0 {
            // The number sits on the upper right corner and leaves the icon whole.
            let icon = response.rect;
            let area = egui::Rect::from_min_max(
                egui::pos2(icon.left(), icon.top() - 7.),
                egui::pos2(icon.left() + 44., icon.bottom()),
            );
            badge_on_icon(ui, area, count);
            ui.add_space(10.);
        }
        if response.on_hover_text(name).clicked() {
            self.top_request = Some(TopRequest::Attention);
        }
    }

    fn back_to_research(&mut self, ui: &mut Ui, l: Lang) {
        let words = l.t("Research", "Badania");
        if title_bar::button(ui, Icon::Explorer, words, words, false).clicked() {
            self.show_research();
        }
    }

    fn show_research(&mut self) {
        self.drafts.shown = false;
        self.settings = false;
        self.inbox.close();
        self.checks.shown = false;
    }

    fn show_settings(&mut self) {
        self.drafts.shown = false;
        self.settings = true;
    }

    /// Everything of the top bar that is not on it.
    fn more(&mut self, ui: &mut Ui, l: Lang, w: Option<&SolutionView>) {
        let more = title_bar::tool(ui, Icon::More, l.t("More", "Więcej"), false);
        egui::Popup::menu(&more).show(|ui| {
            ui.set_min_width(230.);
            if let Some(w) = w.filter(|_| !self.startup.shown) {
                self.research_menu(ui, l, more.id);
                self.view_menu(ui, l);
                ui.separator();
                let n = w.manifest.repositories.len();
                let found = n - w.view.unavailable.len();
                let words = l.t("sources", "źródeł");
                ui.weak(format!("{found} / {n} {words}"));
                if !w.view.problems.is_empty() {
                    let words = l.t("warnings", "ostrzeżeń");
                    ui.weak(format!("{} {words}", w.view.problems.len()));
                }
            }
            if !self.startup.shown {
                self.review_button(ui, l);
            }
            if choice(ui, l.t("Projects", "Projekty"), "") && !super::repo::ask_projects(ui.ctx()) {
                self.active = false
            }
            if choice(ui, "PL / EN", "") {
                self.prefs.pl = !self.prefs.pl
            }
        });
    }

    fn research_menu(&mut self, ui: &mut Ui, l: Lang, origin: egui::Id) {
        let board = self.board_shown();
        if board {
            let changed = self
                .changes
                .as_ref()
                .map_or(0, |changes| changes.repositories.len());
            let count = if changed > 0 {
                changed.to_string()
            } else {
                String::new()
            };
            if choice(ui, l.t("Open start page", "Otwórz stronę startową"), &count) {
                self.top_request = Some(TopRequest::Start(origin));
            }
        }
        if choice(ui, l.t("Checks", "Weryfikacja"), "") {
            self.drafts.shown = false;
            self.settings = false;
            self.inbox.close();
            self.checks.shown = true;
        }
        if self.inbox.available() && choice(ui, l.t("Inbox", "Sprawy"), "") {
            self.drafts.shown = false;
            self.settings = false;
            self.checks.shown = false;
            self.inbox.open();
        }
        if self.replay.is_none() && choice(ui, l.t("Draft claim", "Szkic tezy"), "") {
            self.settings = false;
            self.inbox.close();
            self.checks.shown = false;
            self.drafts.shown = true;
        }
        if choice(ui, l.t("Setup", "Konfiguracja"), "") {
            self.show_settings();
        }
        let idle = self.pending.is_none();
        let refresh = l.t("Refresh · F5", "Odśwież · F5");
        if ui.add_enabled(idle, egui::Button::new(refresh)).clicked() {
            self.reload()
        }
    }

    /// What changes the window itself.
    fn view_menu(&mut self, ui: &mut Ui, l: Lang) {
        if !self.board_shown() {
            return;
        }
        ui.separator();
        let items = [
            (
                l.t("Split the page in two", "Podziel stronę na dwie"),
                "Ctrl+\\",
                TopRequest::Split,
            ),
            (
                l.t("Show or hide Details", "Pokaż lub ukryj Szczegóły"),
                "F4",
                TopRequest::Details,
            ),
            (
                l.t(
                    "Show or hide the bottom panel",
                    "Pokaż lub ukryj dolny panel",
                ),
                "Ctrl+J",
                TopRequest::Bottom,
            ),
            (
                l.t("Show or hide window parts", "Pokaż lub ukryj części okna"),
                "",
                TopRequest::Parts,
            ),
            (
                l.t("Reset layout", "Przywróć układ"),
                "Ctrl+Shift+0",
                TopRequest::Reset,
            ),
        ];
        for (words, keys, request) in items {
            if choice(ui, words, keys) {
                self.top_request = Some(request);
            }
        }
    }

    fn file_notes(&self, ui: &mut Ui, l: Lang, w: &SolutionView) {
        if super::board::says_made_up(w) {
            let text = l.t("Made-up test data", "Zmyślone dane testowe");
            note(ui, Icon::Conflicts, text, Some(Ink::Amber));
        }
        if self.replay.is_some() {
            let text = l.t("Historical snapshot", "Zapis historyczny");
            note(ui, Icon::History, text, Some(Ink::Amber));
        }
        if !w.view.problems.is_empty() {
            let warnings = format!("{} {}", w.view.problems.len(), l.t("warnings", "ostrzeżeń"));
            note(ui, Icon::Conflicts, &warnings, Some(Ink::Amber));
        }
    }

    pub(super) fn setup(&mut self, ui: &mut Ui, l: Lang, w: Option<&SolutionView>) {
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            card(ui, l.t("Open solution", "Otwórz rozwiązanie"), |ui| {
                field(ui, "research.solution.json", &mut self.file);
                ui.horizontal_wrapped(|ui| {
                    if widgets::reveal_focus(ui.button(l.t("Open", "Otwórz"))).clicked() {
                        self.load(false)
                    }
                    for recent in self.prefs.recent.clone() {
                        if widgets::reveal_focus(ui.link(&recent)).clicked() {
                            self.file = recent;
                            self.load(false)
                        }
                    }
                });
            });
            // before the text of the manifest, which keeps Tab for itself
            self.appearance(ui, l);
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
        let target = self.setup_source.take();
        card(ui, l.t("Local copies", "Lokalne kopie"), |ui| {
            ui.weak(l.t(
                "Git reads commits. Folder reads files under listed roots.",
                "Git czyta zatwierdzone wersje. Katalog obejmuje pliki w podanych zakresach.",
            ));
            for r in &w.manifest.repositories {
                let source = ui.push_id(&r.id, |ui| {
                    wizard::source_row(
                        ui,
                        l,
                        &w.manifest,
                        r,
                        &mut self.mapping,
                        w.view.unavailable.get(&r.id),
                    );
                    ui.separator();
                });
                if target.as_ref() == Some(&r.id) {
                    source.response.scroll_to_me(Some(egui::Align::Center));
                }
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
                    if widgets::reveal_focus(ui.button(title)).clicked() {
                        match template(group) {
                            Ok(raw) => self.new_template(&raw),
                            Err(e) => self.error(e),
                        }
                    }
                }
            });
            ui.weak(l.t(
                "Edit the preview. Save creates a new file at the path above.",
                "Edytuj podgląd. Zapis utworzy nowy plik pod ścieżką podaną u góry.",
            ));
            if widgets::reveal_focus(ui.add_enabled(
                !self.editor.is_empty(),
                egui::Button::new(l.t("Edit structure", "Edytuj strukturę")),
            ))
            .clicked()
            {
                self.start_wizard();
            }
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
                    self.preview_editor()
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
            ui.weak(l.t("Local visibility applies across solutions. Set the portable order in Edit dashboard.", "Lokalna widoczność dotyczy wszystkich rozwiązań. Kolejność w pliku ustawisz w opcji Edytuj pulpit."));
            for kind in Widget::ALL {
                let mut on = !self.prefs.hidden.contains(&kind);
                if widgets::reveal_focus(ui.checkbox(&mut on, l.title(kind))).changed() {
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
