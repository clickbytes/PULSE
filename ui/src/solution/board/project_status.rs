use super::*;

pub(super) fn changed(changes: Option<&Changes>, project: &str) -> bool {
    changes.is_some_and(|changes| changes.reasons.contains_key(project))
}

pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    changes: Option<&Changes>,
    project: &str,
) {
    let Some(node) = w.manifest.nodes.iter().find(|node| node.id == project) else {
        return;
    };
    if node.kind != pulse::solution::Kind::Research {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        if changed(changes, project) {
            ui.colored_label(theme::AMBER(), l.t("Changed", "Zmieniony"));
        }
        let mut available = 0;
        let mut unavailable = 0;
        for binding in &node.bindings {
            match explorer::binding_availability(w, &binding.repo, &binding.root) {
                Some(true) => available += 1,
                Some(false) => unavailable += 1,
                None => {}
            }
        }
        if unavailable > 0 {
            ui.colored_label(
                theme::AMBER(),
                format!(
                    "{unavailable} {}",
                    l.t(
                        "source bindings unavailable",
                        "niedostępnych powiązań źródeł"
                    )
                ),
            );
        }
        if available > 0 && unavailable > 0 {
            ui.weak(format!(
                "{available} {}",
                l.t("source bindings available", "dostępnych powiązań źródeł")
            ));
        }
        if node.bindings.is_empty() || available + unavailable < node.bindings.len() {
            ui.weak(l.t(
                "Source availability unknown",
                "Dostępność źródeł nieustalona",
            ));
        }
    });
}
