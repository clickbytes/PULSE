//! The card of projects: the list, the typed path, the projects folders and the recent ones.
use super::{is_manifest, Chosen, Lang};
use crate::icons::Icon;
use crate::panels::{folder_name, short_path};
use crate::solution::look::{
    self,
    palette_list::field,
    problem_row::{self, problem_row, ProblemRow},
    row_parts::Badge,
    side_panel,
    sign::Sign,
    ButtonStyle, Ink, Origin,
};
use crate::{theme, Model};
use eframe::egui::{self, pos2, Id, Margin, Rect, RichText, Ui};
use pulse::projects::{Entry, Health, Origin as Listed};
use std::path::Path;

/// Kept at the right end of a row for its "Remove".
const REMOVE: f32 = 64.0;

/// `closable`: there is something behind the card to go back to.
pub(super) fn show(
    ui: &mut Ui,
    m: &mut Model,
    l: Lang,
    over_lab: bool,
    closable: bool,
) -> Option<Chosen> {
    ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
    let mut lab = false;
    let mut close = false;
    let count = m.project_scan.entries.len();
    let chosen = look::card_with_tools(
        ui,
        Some(Icon::Projects),
        l.t("Projects", "Projekty"),
        Some(count),
        |ui| {
            let words = l.t("Research solution\u{2026}", "Rozwiązanie badawcze\u{2026}");
            lab = look::button(ui, words, ButtonStyle::Outline)
                .on_hover_text("Ctrl+Shift+O")
                .clicked();
            if closable {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let words = l.t("Close (Esc)", "Zamknij (Esc)");
                    close = side_panel::tool(ui, Icon::Close, words, false).clicked();
                });
            }
        },
        |ui| {
            let filter = field(
                ui,
                None,
                &mut m.project_filter,
                Id::unique("repo-projects-filter"),
                l.t("filter", "filtr"),
                l.t("Filter projects", "Filtruj projekty"),
            );
            if filter.changed() {
                m.project_sel = 0;
            }
            m.filter_field_focused = filter.has_focus();
            let mut chosen = rows(ui, m, l);
            chosen = path_line(ui, m, l).or(chosen);
            padded(ui, |ui| {
                notes(ui, m, l);
                roots(ui, m, l);
                chosen = recent(ui, m, l).or(chosen);
                ui.add_space(6.0);
                // With no row listed there is nothing for the arrows to choose.
                if !m.visible_projects().is_empty() {
                    ui.weak(l.t(
                        "Use \u{2191} and \u{2193} to choose a project. Press Enter to open it.",
                        "Strzałki \u{2191} i \u{2193} wybierają projekt, Enter go otwiera.",
                    ));
                }
                // Over the research window these keys are held back or mean something else.
                if !over_lab {
                    ui.weak(l.t("F1 shows all shortcuts.", "F1 pokazuje wszystkie skróty."));
                    ui.weak(l.t(
                        "J/K  Queue    Ctrl+K  Search    Ctrl+R  Revision    F5  Refresh",
                        "J/K  Kolejka    Ctrl+K  Szukaj    Ctrl+R  Rewizja    F5  Odśwież",
                    ));
                }
            });
            chosen
        },
    );
    if close {
        return Some(Chosen::Closed);
    }
    if lab {
        m.solution.active = true;
        return Some(Chosen::Lab);
    }
    chosen
}

fn padded(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .inner_margin(Margin::symmetric(15, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui);
        });
}

/// Opens what was typed or clicked and says what came of it.
fn open_path(m: &mut Model, typed: &str) -> Option<Chosen> {
    let lab = is_manifest(Path::new(typed.trim()));
    m.open_repo(typed);
    if lab {
        Some(Chosen::Lab)
    } else {
        (!m.open_dialog).then_some(Chosen::Opened)
    }
}

fn rows(ui: &mut Ui, m: &mut Model, l: Lang) -> Option<Chosen> {
    let entries: Vec<Entry> = m.visible_projects().into_iter().cloned().collect();
    if m.project_scan.entries.is_empty() {
        look::empty(
            ui,
            l.t(
                "No projects yet. Enter a path to a folder to open its repository. Add project pins it here. Add folder lists repositories inside a folder.",
                "Nie ma jeszcze projektów. Wpisz ścieżkę do folderu, aby otworzyć jego repozytorium. Dodaj projekt przypina je tutaj, a Dodaj folder pokazuje repozytoria z folderu.",
            ),
        );
    } else if entries.is_empty() {
        look::empty(
            ui,
            l.t(
                "No project matches the filter.",
                "Żaden projekt nie pasuje do filtra.",
            ),
        );
    }
    let mut open = None;
    let mut remove = None;
    egui::ScrollArea::vertical()
        .id_salt("repo-projects-rows")
        .max_height(320.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, entry) in entries.iter().enumerate() {
                ui.push_id(&entry.path, |ui| {
                    let selected = i == m.project_sel;
                    let pinned = matches!(entry.origin, Listed::Pinned | Listed::Both(_));
                    let origin = match &entry.origin {
                        Listed::Pinned => l.t("pinned", "przypięty").to_owned(),
                        Listed::Root(root) => folder_name(root),
                        Listed::Both(root) => format!(
                            "{} \u{b7} {}",
                            l.t("pinned", "przypięty"),
                            folder_name(root)
                        ),
                    };
                    let (sign, ink, health) = match entry.health {
                        Health::Repository => (Sign::Info, Ink::Muted, None),
                        Health::Missing => (
                            Sign::Missing,
                            Ink::Rose,
                            Some(l.t("missing", "brak folderu")),
                        ),
                        Health::NotARepository => (
                            Sign::Warning,
                            Ink::Amber,
                            Some(l.t("not a repository", "to nie repozytorium")),
                        ),
                    };
                    let words = match health {
                        Some(health) => format!("{origin} \u{b7} {health}"),
                        None => origin,
                    };
                    let place = short_path(&entry.path, 36);
                    let response = problem_row(
                        ui,
                        &ProblemRow {
                            sign,
                            ink,
                            message: &entry.name,
                            place: &place,
                            badge: Some(Badge {
                                words: &words,
                                kind: Origin::Declared,
                            }),
                            selected,
                            tail: if pinned { REMOVE } else { 0.0 },
                        },
                    );
                    if response.clicked() {
                        open = Some(i);
                    }
                    if selected && std::mem::take(&mut m.project_scroll) {
                        response.scroll_to_me(None);
                    }
                    if pinned {
                        // Laid over the row and added after it, so it takes its own clicks.
                        let at = Rect::from_min_max(
                            pos2(response.rect.right() - REMOVE - 8.0, response.rect.top()),
                            pos2(
                                response.rect.right() - 8.0,
                                response.rect.top() + problem_row::height(),
                            ),
                        );
                        let mut tail = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(at)
                                .layout(egui::Layout::right_to_left(egui::Align::Center)),
                        );
                        let hint = l.t(
                            "remove from the list (the folder stays on disk)",
                            "usuń z listy (folder zostaje na dysku)",
                        );
                        if look::button(&mut tail, l.t("Remove", "Usuń"), ButtonStyle::Link)
                            .on_hover_text(hint)
                            .clicked()
                        {
                            remove = Some(entry.path.clone());
                        }
                    }
                });
            }
        });
    if let Some(path) = remove {
        m.remove_project(&path);
    } else if let Some(i) = open {
        m.project_sel = i;
        let entry = &entries[i];
        m.open_selected_project();
        if entry.health == Health::Repository && !m.open_dialog {
            return Some(Chosen::Opened);
        }
    }
    None
}

fn path_line(ui: &mut Ui, m: &mut Model, l: Lang) -> Option<Chosen> {
    let hint = l.t("Path to a folder", "Ścieżka do folderu");
    let edit = field(
        ui,
        None,
        &mut m.open_text,
        Id::unique("repo-projects-path"),
        hint,
        hint,
    );
    m.path_field_focused = edit.has_focus();
    // The path field starts with the keys only when there is no project to choose.
    if std::mem::take(&mut m.focus_open) && m.project_scan.entries.is_empty() {
        edit.request_focus();
    }
    let mut chosen = None;
    padded(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let open = l.t(
                "open the typed path (Enter)",
                "otwórz wpisaną ścieżkę (Enter)",
            );
            if look::button(ui, l.t("Open", "Otwórz"), ButtonStyle::Primary)
                .on_hover_text(open)
                .clicked()
            {
                let typed = m.open_text.clone();
                chosen = open_path(m, &typed);
            }
            let pin = l.t(
                "pin this folder to the list",
                "przypnij ten folder do listy",
            );
            if look::button(
                ui,
                l.t("Add project", "Dodaj projekt"),
                ButtonStyle::Outline,
            )
            .on_hover_text(pin)
            .clicked()
            {
                m.add_project(false);
            }
            let scan = l.t(
                "list the git repositories directly inside this folder",
                "pokaż repozytoria git leżące bezpośrednio w tym folderze",
            );
            if look::button(ui, l.t("Add folder", "Dodaj folder"), ButtonStyle::Outline)
                .on_hover_text(scan)
                .clicked()
            {
                m.add_project(true);
            }
        });
    });
    chosen
}

/// What came of the last add or removal, and why the last opening failed.
fn notes(ui: &mut Ui, m: &Model, l: Lang) {
    if let Some((text, error)) = &m.project_note {
        let color = if *error {
            theme::ROSE()
        } else {
            theme::GREEN()
        };
        ui.label(RichText::new(text).color(color));
    }
    if m.status_is_error && !m.status.is_empty() {
        let text = format!("{}: {}", l.t("Error", "Błąd"), m.status);
        ui.label(RichText::new(text).color(theme::ROSE()));
    }
}

fn caption(ui: &mut Ui, words: &str) {
    ui.add_space(6.0);
    look::capitals(ui, words, 10.5, 0.5, theme::TEXT_3());
}

fn roots(ui: &mut Ui, m: &mut Model, l: Lang) {
    let roots = m.projects.roots.clone();
    if roots.is_empty() {
        return;
    }
    let problems = m.project_scan.problems.clone();
    caption(ui, l.t("Projects folders", "Foldery projektów"));
    for root in roots {
        ui.horizontal_wrapped(|ui| {
            let text = root.display().to_string();
            match problems.iter().find(|p| p.root == root) {
                Some(p) => {
                    let text = format!("{text} ({})", p.message);
                    ui.label(RichText::new(text).monospace().color(theme::ROSE()))
                }
                None => ui.label(RichText::new(text).monospace().color(theme::TEXT_3())),
            };
            let hint = l.t(
                "remove this projects folder from the list (it stays on disk)",
                "usuń ten folder projektów z listy (zostaje na dysku)",
            );
            if look::button(ui, l.t("Remove", "Usuń"), ButtonStyle::Link)
                .on_hover_text(hint)
                .clicked()
            {
                m.remove_project(&root);
            }
        });
    }
}

fn recent(ui: &mut Ui, m: &mut Model, l: Lang) -> Option<Chosen> {
    if m.recent.is_empty() {
        return None;
    }
    caption(ui, l.t("Recent", "Ostatnie"));
    let mut chosen = None;
    for path in m.recent.clone() {
        let text = path.display().to_string();
        if look::button(ui, &text, ButtonStyle::Link).clicked() {
            m.open_text = text.clone();
            chosen = open_path(m, &text);
        }
    }
    chosen
}
