//! A project folder that is not there: said first and plainly, with the way to point to it.
use super::*;
use crate::solution::look::{self, Ink};

#[cfg(test)]
mod tests;

/// Whether a folder of the project is known not to be there.
pub(super) fn folder_missing(w: &SolutionView, project: &str) -> bool {
    w.manifest
        .nodes
        .iter()
        .filter(|node| node.id == project)
        .flat_map(|node| &node.bindings)
        .any(|binding| {
            explorer::binding_availability(w, &binding.repo, &binding.root) == Some(false)
        })
}

/// Whether a missing folder leaves none of the project's listed experiments readable.
pub(super) fn unreadable(w: &SolutionView, project: &str) -> bool {
    let mut listed = w
        .manifest
        .experiments
        .iter()
        .filter(|reference| reference.node == project)
        .peekable();
    listed.peek().is_some()
        && listed.all(|reference| !w.view.experiments.contains_key(&reference.id))
        && folder_missing(w, project)
}

/// The words the system gave, folded: the window's own sentence stands above them.
pub(super) fn said_by_system(ui: &mut Ui, l: Lang, reason: &str) {
    let title = l.t("What the system said", "Co powiedział system");
    let fold = widgets::folding(title).show(ui, |ui| {
        ui.label(reason);
    });
    widgets::reveal_focus(fold.header_response);
}

/// The folder binding the person asks to find.
pub(super) fn show(ui: &mut Ui, l: Lang, w: &SolutionView, project: &str) -> Option<TreeTarget> {
    let node = w.manifest.nodes.iter().find(|node| node.id == project)?;
    let mut shown = BTreeSet::new();
    let mut chosen = None;
    for binding in &node.bindings {
        if explorer::binding_availability(w, &binding.repo, &binding.root) != Some(false)
            || !shown.insert(&binding.repo)
        {
            continue;
        }
        let reason = w
            .view
            .unavailable
            .get(&binding.repo)
            .or_else(|| w.receipt.missing.get(&binding.repo));
        ui.push_id(("missing-folder", &binding.repo), |ui| {
            let caption = l.t("A folder is missing", "Brakuje folderu");
            let title = if l.0 {
                format!("Nie znaleziono folderu {}", binding.repo)
            } else {
                format!("Folder {} was not found", binding.repo)
            };
            look::notice_with(ui, Ink::Amber, caption, &title, |ui| {
                match reason.map(String::as_str) {
                    Some("unmapped") => {
                        ui.label(l.t(
                            "No folder is set for it on this computer.",
                            "Na tym komputerze nie wskazano dla niego folderu.",
                        ));
                    }
                    Some(reason) => said_by_system(ui, l, reason),
                    None => {}
                }
                if unreadable(w, project) {
                    ui.label(l.t(
                        "The claim, the data and the checks of this project are in that folder, so PULSE cannot show them. The question and the method are in the lab file.",
                        "Teza, dane i sprawdzenia tego projektu są w tym folderze, więc PULSE nie może ich pokazać. Pytanie i metoda są w pliku laboratorium.",
                    ));
                }
                ui.label(l.t("Nothing was deleted.", "Niczego nie usunięto."));
                let words = l.t("Find the folder…", "Wskaż folder…");
                if look::button(ui, words, look::ButtonStyle::Primary).clicked() {
                    chosen = Some(TreeTarget::Binding(
                        project.to_owned(),
                        binding.repo.clone(),
                        binding.root.clone(),
                    ));
                }
            });
        });
    }
    chosen
}
