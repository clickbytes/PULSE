use super::*;
use crate::solution::look::view_pane;
use pulse::solution::Impact;

mod versions;

pub(super) fn show(board: &mut Board<'_>, ui: &mut Ui) {
    // The heads of the panes touch each other, as in the mockup's side panel.
    ui.spacing_mut().item_spacing.y = 0.0;
    let l = board.l;
    let count = board
        .start_changes
        .map(|changes| {
            changes.repositories.len() + changes.added_sources.len() + changes.removed_sources.len()
        })
        .filter(|count| *count > 0)
        .map(|count| count.to_string());
    view_pane::show_words(
        ui,
        "since-last-visit",
        l.t("Since you last looked", "Od ostatniego przeglądu"),
        count.as_deref(),
        true,
        |ui| since(board, ui),
    );
    versions::show(board, ui);
}

fn since(board: &mut Board<'_>, ui: &mut Ui) {
    let l = board.l;
    let Some(changes) = board.start_changes else {
        ui.label(if *board.start_basis == Basis::Unavailable {
            board.start_basis.title(l)
        } else {
            l.t(
                "No previous visit to compare",
                "Brak poprzedniej wizyty do porównania",
            )
        });
        offer(board, ui);
        return;
    };
    offer(board, ui);
    ui.weak(board.start_basis.title(l));
    if changes.manifest_changed {
        ui.label(l.t(
            "Solution manifest changed",
            "Zmieniono manifest rozwiązania",
        ));
    }
    let sources: BTreeSet<_> = changes
        .repositories
        .iter()
        .chain(&changes.added_sources)
        .chain(&changes.removed_sources)
        .collect();
    if sources.is_empty() && changes.reasons.is_empty() && !changes.manifest_changed {
        ui.label(l.t("No changes to review", "Brak zmian do przejrzenia"));
    }
    let sources: Vec<_> = sources.into_iter().collect();
    let scoped_paths: BTreeSet<_> = changes
        .reasons
        .values()
        .flatten()
        .filter_map(|reason| match reason {
            Impact::Input { repo, path } => Some((repo, path)),
            _ => None,
        })
        .collect();
    let range = widgets::page(ui, l, "visit-changed-sources", sources.len());
    for repo in &sources[range] {
        let change = if changes.added_sources.contains(*repo) {
            l.t("Added source", "Dodane źródło")
        } else if changes.removed_sources.contains(*repo) {
            l.t("Removed source", "Usunięte źródło")
        } else {
            l.t("Changed source", "Zmienione źródło")
        };
        crate::solution::look::row::line(
            ui,
            |ui| {
                let (mark, _) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                let ink = crate::solution::look::Ink::Blue.color();
                crate::solution::look::sign::sign(
                    ui,
                    mark,
                    crate::solution::look::sign::Sign::Changed,
                    ink,
                );
                ui.label(format!("{change} · {repo}"));
                if board.w.view.unavailable.contains_key(*repo) {
                    ui.weak(l.t("Source unavailable", "Źródło niedostępne"));
                }
            },
            |_| {},
        );
        if let Some(paths) = changes.files.get(*repo) {
            let other: Vec<_> = paths
                .iter()
                .filter(|path| !scoped_paths.contains(&(*repo, *path)))
                .collect();
            if !other.is_empty() {
                ui.push_id(repo, |ui| {
                    widgets::folding(l.t("Other recorded files", "Pozostałe pliki w odczycie"))
                        .show(ui, |ui| {
                            let range = widgets::page(ui, l, "visit-other-files", other.len());
                            for path in &other[range] {
                                ui.label(format!("{repo}/{path}"));
                            }
                        })
                });
            }
        }
    }
    let projects: Vec<_> = changes.reasons.iter().collect();
    let range = widgets::page(ui, l, "visit-changed-projects", projects.len());
    for (project, reasons) in &projects[range] {
        let target = TreeTarget::Study((*project).clone());
        let title = explorer::title(l, board.w, &target);
        ui.push_id(project, |ui| {
            widgets::folding(format!("{} · {title}", l.t("Changes in", "Zmiany w"))).show(
                ui,
                |ui| {
                    link(
                        board,
                        ui,
                        l.t("Open project", "Otwórz projekt"),
                        &target,
                        false,
                    );
                    let range = widgets::page(ui, l, "visit-project-reasons", reasons.len());
                    for reason in &reasons[range] {
                        reason_row(board, ui, project, reason);
                    }
                },
            );
        });
    }
}

pub(super) fn offer(board: &mut Board<'_>, ui: &mut Ui) {
    let l = board.l;
    if *board.start_basis == Basis::Confirmed
        && board
            .start_changes
            .is_some_and(|change| !change.manifest_changed && change.repositories.is_empty())
    {
        return;
    }
    let response = ui
        .add_enabled_ui(board.can_acknowledge_visit, |ui| {
            crate::solution::look::button(
                ui,
                l.t("I have seen these", "Widziałem te zmiany"),
                crate::solution::look::ButtonStyle::Outline,
            )
        })
        .inner;
    if !board.can_acknowledge_visit {
        response.on_disabled_hover_text(l.t(
            "Confirm a visit after a complete live read with window state storage enabled.",
            "Potwierdź wizytę po pełnym odczycie bieżących źródeł z włączonym zapisem stanu okna.",
        ));
    } else if response.clicked() {
        board.acknowledge_visit = true;
    }
}

fn reason_row(board: &mut Board<'_>, ui: &mut Ui, project: &str, reason: &Impact) {
    let l = board.l;
    match reason {
        Impact::BindingsChanged => {
            ui.label(l.t("Folder bindings changed", "Zmieniono powiązania katalogów"));
        }
        Impact::Availability { repo, available } => {
            let label = if *available {
                l.t("Source now available", "Źródło jest teraz dostępne")
            } else {
                l.t(
                    "Source no longer available",
                    "Źródło przestało być dostępne",
                )
            };
            ui.label(format!("{label} · {repo}"));
            if let Some(node) = board
                .w
                .manifest
                .nodes
                .iter()
                .find(|node| node.id == project)
            {
                for binding in node.bindings.iter().filter(|binding| &binding.repo == repo) {
                    let target =
                        TreeTarget::Binding(project.into(), repo.clone(), binding.root.clone());
                    link(
                        board,
                        ui,
                        &format!("{repo}/{}", binding.root),
                        &target,
                        false,
                    );
                }
            }
        }
        Impact::Input { repo, path } => {
            let source = TreeTarget::File(project.into(), repo.clone(), path.clone());
            link(board, ui, &format!("{repo}/{path}"), &source, true);
            let uses = explorer::connections(board.w, l, &source);
            if !uses.is_empty() {
                ui.push_id((repo, path), |ui| {
                    widgets::folding(l.t("Known uses", "Znane użycia")).show(ui, |ui| {
                        let range = widgets::page(ui, l, "visit-file-uses", uses.len());
                        for (label, target, action) in &uses[range] {
                            if matches!(action, explorer::Action::Open) {
                                link(board, ui, label, target, false);
                            } else if let Some(explorer::Dispatch::Page(page)) =
                                explorer::dispatch(board.w, target, *action)
                            {
                                board.utility_link(ui, Panel::Changes, label, page);
                            }
                        }
                    })
                });
            }
        }
    }
}

fn link(
    board: &mut Board<'_>,
    ui: &mut Ui,
    title: &str,
    target: &TreeTarget,
    show_unavailable: bool,
) {
    if let Some(page) = explorer::open_page(board.w, target) {
        board.utility_link(ui, Panel::Changes, title, page);
    } else if show_unavailable {
        ui.label(format!(
            "{title} · {}",
            board.l.t("No current file", "Brak bieżącego pliku")
        ));
    }
}
