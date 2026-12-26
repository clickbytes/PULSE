//! The name, sentence and rows of a chosen folder or file in the Details pane, as far as the
//! records go, and the ways on from the followed lab or project.
use super::*;
use pulse::solution::Role;
use std::collections::BTreeSet;

const SHORT: usize = 8;

fn row(ui: &mut Ui, key: &str, value: &str) {
    look::key_value(ui, key, value, |_| {});
}

/// A name with a path under it; the path is quiet.
fn place_row(ui: &mut Ui, key: &str, path: &str) {
    look::row::line(
        ui,
        |ui| {
            ui.vertical(|ui| {
                ui.label(key);
                super::weak(ui, path);
            });
        },
        |_| {},
    );
}

/// The way from a file to the chart of the data it holds; drawn as a button, not as a link.
pub(super) fn opens_chart((_, to, action): &(String, TreeTarget, Action)) -> bool {
    *action == Action::OpenRelated(PageKind::Data) && matches!(to, TreeTarget::Experiment(_))
}

/// Whether the folder or file was read; where it was not, the status is said on the panel.
pub(super) fn available(w: &SolutionView, target: &TreeTarget) -> bool {
    match target {
        TreeTarget::Binding(_, repo, root) => binding_availability(w, repo, root) == Some(true),
        TreeTarget::File(project, repo, path) => files::file_info(w, project, repo, path)
            .is_some_and(|file| file.status == files::SourceStatus::Available),
        _ => false,
    }
}

/// Name, one sentence, then the states.
pub(super) fn intro(b: &mut Board<'_>, ui: &mut Ui, target: &TreeTarget, data: &Details) {
    let (l, w) = (b.l, b.w);
    super::strong(ui, &data.title);
    let sentence = match target {
        TreeTarget::Binding(project, repo, root) => folder_words(l, w, project, repo, root),
        TreeTarget::File(project, repo, path) => file_words(l, w, project, repo, path),
        _ => None,
    };
    if let Some(sentence) = sentence {
        ui.add(egui::Label::new(sentence).wrap());
    }
    // A folder that is not there is told by its sentence alone.
    let told = match target {
        TreeTarget::Binding(_, repo, root) => {
            files::scope_status(w, repo, root) == files::SourceStatus::Unmapped
                || binding_availability(w, repo, root) == Some(false)
        }
        _ => false,
    };
    if !told && !available(w, target) {
        if let Some(status) = &data.status {
            super::weak(ui, status.as_str());
        }
    }
    let pills = super::pills(b, target);
    if !pills.is_empty() {
        look::row::strip(ui, |ui| {
            for (words, ink) in &pills {
                look::pill(ui, words, *ink);
            }
        });
    }
}

fn folder_words(
    l: Lang,
    w: &SolutionView,
    project: &str,
    repo: &str,
    root: &str,
) -> Option<String> {
    if files::scope_status(w, repo, root) == files::SourceStatus::Unmapped {
        return Some(if l.0 {
            format!("Nie wskazano jeszcze folderu {repo}. Wskaż programowi PULSE, gdzie jest.")
        } else {
            format!("No folder is chosen for {repo} yet. Show PULSE where it is.")
        });
    }
    if binding_availability(w, repo, root) == Some(false) {
        return Some(if l.0 {
            format!(
                "PULSE nie znalazł folderu {repo}. Niczego nie usunięto: wskaż, gdzie jest teraz."
            )
        } else {
            format!("PULSE did not find the folder {repo}. Nothing was deleted: show PULSE where it is now.")
        });
    }
    let roles: BTreeSet<Role> = files::binding_info(w, project, repo, root)?.roles;
    let has = |role| roles.contains(&role);
    let words = if has(Role::Main) && has(Role::Data) {
        l.t(
            "The main folder of the project. Its data are in the same place.",
            "Główny folder projektu. Dane są w tym samym miejscu.",
        )
    } else if has(Role::Main) {
        l.t("The main folder of the project.", "Główny folder projektu.")
    } else if has(Role::Data) {
        l.t("Holds the data of the project.", "Zawiera dane projektu.")
    } else if has(Role::Records) {
        l.t(
            "Holds the records of the project.",
            "Zawiera rekordy projektu.",
        )
    } else if has(Role::Code) {
        l.t("Holds the code of the project.", "Zawiera kod projektu.")
    } else {
        l.t(
            "A folder the project refers to.",
            "Folder, do którego projekt się odwołuje.",
        )
    };
    Some(words.to_owned())
}

/// What PULSE does with the file, the most telling use first.
fn file_words(l: Lang, w: &SolutionView, project: &str, repo: &str, path: &str) -> Option<String> {
    let uses = files::file_info(w, project, repo, path)?.uses;
    let words = if measured(w, project, repo, path).is_some() {
        l.t(
            "PULSE reads the measured values from this file.",
            "Z tego pliku PULSE czyta zmierzone wartości.",
        )
    } else if uses
        .iter()
        .any(|u| matches!(u, FileUse::ExperimentManifest(_)))
    {
        l.t(
            "PULSE reads the claim, the limit and the views from this file.",
            "Z tego pliku PULSE czyta tezę, granicę i widoki.",
        )
    } else if uses
        .iter()
        .any(|u| matches!(u, FileUse::ExperimentHistory(_)))
    {
        l.t(
            "The history of the claim is written in this file.",
            "W tym pliku zapisana jest historia tezy.",
        )
    } else if files::unused(w, project, repo, path) {
        l.t(
            "No known use in this project",
            "Brak znanego użycia w tym projekcie",
        )
    } else {
        l.t(
            "The project uses this file.",
            "Projekt korzysta z tego pliku.",
        )
    };
    Some(words.to_owned())
}

pub(super) fn folder(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    project: &str,
    repo: &str,
    root: &str,
) {
    look::label(ui, l.t("At a glance", "W skrócie"));
    let place = w
        .mapping
        .get(repo)
        .map(|mapping| mapping.path.as_path())
        .filter(|path| !path.as_os_str().is_empty())
        .map_or_else(
            || l.t("no folder chosen", "nie wybrano folderu").to_owned(),
            |path| crate::written_path::written_path(ui.ctx(), path),
        );
    if binding_availability(w, repo, root) == Some(false) {
        let chosen = w
            .mapping
            .get(repo)
            .is_some_and(|mapping| !mapping.path.as_os_str().is_empty());
        let key = if chosen {
            l.t("Looked in", "Szukano w")
        } else {
            l.t("On this computer", "Na tym komputerze")
        };
        place_row(ui, key, &place);
        let stops = l.t("What stops working", "Co przestaje działać");
        row(ui, stops, &stopped(l, w, project, repo));
        return;
    }
    place_row(ui, l.t("On this computer", "Na tym komputerze"), &place);
    let files = files::file_counts(w, project, repo, root).map_or_else(
        || l.t("not read", "nie odczytano").to_owned(),
        |(all, used)| format!("{all}, {} {used}", l.t("PULSE uses", "PULSE używa")),
    );
    row(ui, l.t("Files", "Pliki"), &files);
    let Some(info) = files::binding_info(w, project, repo, root) else {
        return;
    };
    let others: Vec<_> = info
        .same_root_projects
        .union(&info.other_root_projects)
        .map(|id| title(l, w, &TreeTarget::Study((*id).into())))
        .collect();
    let others = if others.is_empty() {
        l.t("no other project", "żaden inny projekt").to_owned()
    } else {
        others.join(", ")
    };
    row(ui, l.t("Also used by", "Używa go też"), &others);
}

/// What cannot be shown without the folder, from the experiments the lab file puts in it.
fn stopped(l: Lang, w: &SolutionView, project: &str, repo: &str) -> String {
    let name = |id: &str| title(l, w, &TreeTarget::Study(id.to_owned()));
    let projects: BTreeSet<&str> = w
        .manifest
        .experiments
        .iter()
        .filter(|experiment| experiment.repo == repo)
        .map(|experiment| experiment.node.as_str())
        .collect();
    if projects.is_empty() {
        return format!(
            "{} {}",
            l.t("the files of", "pliki projektu"),
            name(project)
        );
    }
    let names: Vec<_> = projects.into_iter().map(name).collect();
    let words = l.t("claim, data and checks of", "teza, dane i sprawdzenia:");
    format!("{words} {}", names.join(", "))
}

/// The loaded experiment whose data are this file.
pub(super) fn measured<'a>(
    w: &'a SolutionView,
    project: &str,
    repo: &str,
    path: &str,
) -> Option<&'a pulse::solution::experiment::Experiment> {
    w.view
        .experiments
        .values()
        .find(|exp| exp.node == project && exp.repo == repo && exp.dataset.path == path)
}

pub(super) fn file(ui: &mut Ui, l: Lang, w: &SolutionView, project: &str, repo: &str, path: &str) {
    let Some(file) = files::file_info(w, project, repo, path) else {
        return;
    };
    let measured = measured(w, project, repo, path);
    let declared = w.view.declared_data.get(&format!("{repo}/{path}"));
    look::label(ui, l.t("At a glance", "W skrócie"));
    let rows = measured
        .map(|exp| exp.evaluation.samples.len())
        .or_else(|| declared.map(|data| data.rows.len()));
    if let Some(rows) = rows {
        row(ui, l.t("Rows", "Wiersze"), &rows.to_string());
    }
    if let Some(data) = declared.filter(|data| !data.fields.is_empty()) {
        let names: Vec<_> = data
            .fields
            .iter()
            .map(|field| field.name.as_str())
            .collect();
        row(ui, l.t("Columns", "Kolumny"), &names.join(", "));
    }
    let full = measured.map_or(file.hash, |exp| exp.evaluation.dataset.sha256.as_str());
    let digits = full.rsplit(':').next().unwrap_or(full);
    let short = match digits.get(..SHORT) {
        Some(start) if digits.len() > SHORT => format!("{start}…"),
        _ => digits.to_owned(),
    };
    look::row::line(
        ui,
        |ui| {
            ui.label(l.t("Fingerprint", "Odcisk pliku"));
        },
        |ui| {
            ui.label(short).on_hover_text(full);
        },
    );
}

/// The lab and a project lead to their overview, and a project to its files.
pub(super) fn followed_actions(b: &mut Board<'_>, ui: &mut Ui, target: &TreeTarget) {
    let (l, w) = (b.l, b.w);
    let (overview, files) = match target {
        TreeTarget::Lab => (
            l.t("Open the lab overview", "Otwórz przegląd laboratorium"),
            None,
        ),
        TreeTarget::Study(node) => (
            l.t("Open the overview", "Otwórz przegląd"),
            files::bindings(w, node).into_iter().next(),
        ),
        _ => return,
    };
    look::row::tools(ui, |ui| {
        if look::button(ui, overview, look::ButtonStyle::Soft).clicked() {
            b.detail_action = Some((target.clone(), Action::Open));
        }
        if let Some(binding) = files {
            let words = l.t("Show its files", "Pokaż jego pliki");
            if look::button(ui, words, look::ButtonStyle::Soft).clicked() {
                b.detail_action = Some((binding.target, Action::Open));
            }
        }
    });
}
