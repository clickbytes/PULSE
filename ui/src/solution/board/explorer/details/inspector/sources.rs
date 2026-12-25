//! The rows of a chosen folder or data file in the Details pane, as far as the records go, and
//! the ways on from the followed lab or project.
use super::*;

const SHORT: usize = 8;

fn row(ui: &mut Ui, key: &str, value: &str) {
    look::key_value(ui, key, value, |_| {});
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
    row(ui, l.t("On this computer", "Na tym komputerze"), &place);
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
