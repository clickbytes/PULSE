//! A project folder that is not there: said first and plainly, with the way to point to it.
use super::*;

#[cfg(test)]
mod tests;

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
            card(ui, l.t("A folder is missing", "Brakuje folderu"), |ui| {
                ui.colored_label(
                    theme::AMBER(),
                    if l.0 {
                        format!("Nie znaleziono folderu {}", binding.repo)
                    } else {
                        format!("Folder {} was not found", binding.repo)
                    },
                );
                match reason.map(String::as_str) {
                    Some("unmapped") => {
                        ui.label(l.t(
                            "No folder is set for it on this computer.",
                            "Na tym komputerze nie wskazano dla niego folderu.",
                        ));
                    }
                    Some(reason) => {
                        ui.label(reason);
                    }
                    None => {}
                }
                ui.label(l.t("Nothing was deleted.", "Niczego nie usunięto."));
                let find = ui.button(l.t("Find the folder…", "Wskaż folder…"));
                if widgets::reveal_focus(find).clicked() {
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
