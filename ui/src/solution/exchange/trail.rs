//! An operator can inspect an old decision even if the current check has moved on.
use super::*;
use pulse::verification::FrozenSample;

pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    h: &Handoff,
    tasks: &[Task],
) -> Option<Navigate> {
    let mut go = None;
    let trail = ui.collapsing(l.t("Decision trail", "Historia decyzji"), |ui| {
        identifier(ui, l.t("Handoff", "Przekazanie"), &h.id);
        identifier(ui, l.t("Task", "Zadanie"), &h.task);
        identifier(ui, l.t("Attempt", "Próba"), &h.attempt);
        identifier(ui, l.t("Assessment", "Ocena"), &h.payload.assessment);
        ui.label(
            h.route
                .iter()
                .map(|e| e.key.as_str())
                .collect::<Vec<_>>()
                .join(" → "),
        );
        if let Some(node) = h.recipient_study(w) {
            if reveal_focus(ui.button(l.t("Open recipient study", "Otwórz badanie odbiorcy")))
                .clicked()
            {
                go = Some(Navigate::Node(node.into()));
            }
        } else {
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "Recipient revision unavailable",
                    "Brak wersji badania odbiorcy",
                ),
            );
        }
        let Some((task, attempt)) = tasks
            .iter()
            .find(|t| t.id == h.task)
            .and_then(|task| h.recorded_attempt(task).map(|a| (task, a)))
        else {
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "Matching decision unavailable. Reload tasks.",
                    "Brak zgodnej decyzji. Wczytaj zadania ponownie.",
                ),
            );
            return;
        };
        if let Some(a) = &attempt.assessment {
            ui.label(format!("{} · {}", a.reviewer, a.reason));
        }
        let target = &task.target;
        ui.label(format!("{} / {}", target.document(), target.sample()));
        if FrozenSample::from_workspace(w, target.document(), target.sample())
            .is_ok_and(|s| s == *target)
        {
            if reveal_focus(ui.button(l.t("Open handoff sample", "Otwórz próbkę przekazania")))
                .clicked()
            {
                go = Some(Navigate::DocumentSample {
                    document: target.document().into(),
                    sample: target.sample().into(),
                });
            }
        } else {
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "Original inputs unavailable in this view",
                    "Brak pierwotnych wejść w tym widoku",
                ),
            );
        }
    });
    reveal_focus(trail.header_response);
    go
}
