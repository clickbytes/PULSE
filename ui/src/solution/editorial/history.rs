use super::*;

pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    ledger: &Ledger,
    inputs: &mut checks::ExchangeInputs<'_>,
    w: &Arc<SolutionView>,
    navigate: &mut Option<Navigate>,
) {
    let page = &ledger.page;
    let range = widgets::page(ui, l, "editorial-events", page.events.len());
    for idx in range {
        let event = &page.events[page.events.len() - 1 - idx];
        let label = match &event.change {
            EditorialChange::Link { role, .. } => caption(l, *role).to_owned(),
            EditorialChange::Correct { role, .. } => {
                format!("{} · {}", l.t("Correction", "Korekta"), caption(l, *role))
            }
            EditorialChange::Withdraw { .. } => l.t("Withdrawn", "Wycofano").to_owned(),
        };
        let row = ui.collapsing(
            format!("#{} · {} · {}", event.sequence, label, event.editor),
            |ui| {
                ui.label(&event.reason);
                identifier(ui, l.t("Event", "Wpis"), &event.id);
                identifier(
                    ui,
                    l.t("Original link", "Pierwotne powiązanie"),
                    &event.link,
                );
                ui.weak(format!(
                    "{} · {}",
                    l.t("Recorded (Unix UTC)", "Zapisano (Unix UTC)"),
                    event.recorded_at
                ));
                if let Some(occurred) = event.occurred_at {
                    ui.weak(format!(
                        "{} · {}",
                        l.t("Occurred (Unix UTC)", "Wydarzenie (Unix UTC)"),
                        occurred
                    ));
                }
                if let EditorialChange::Correct { supersedes, .. }
                | EditorialChange::Withdraw { supersedes } = &event.change
                {
                    identifier(ui, l.t("Supersedes", "Zastępuje"), supersedes);
                }
                let Some(root) = ledger
                    .roots
                    .get(&event.link)
                    .and_then(|i| page.events.get(*i))
                else {
                    return;
                };
                let EditorialChange::Link {
                    claim: target,
                    finding,
                    ..
                } = &root.change
                else {
                    return;
                };
                claim(ui, l, target);
                identifier(ui, l.t("Attempt", "Próba"), &finding.attempt);
                identifier(ui, l.t("Assessment", "Ocena"), &finding.assessment);
                let Some(task) = inputs
                    .tasks
                    .get(&finding.task)
                    .filter(|task| task.target.hash() == finding.input_hash)
                else {
                    ui.weak(l.t("Reload matching tasks", "Wczytaj zgodne zadania"));
                    return;
                };
                pins::summary(ui, l, &task.target);
                if inputs.matches.exact(w, &task.target) {
                    if reveal_focus(
                        ui.button(l.t("Open assessed sample", "Otwórz ocenioną próbkę")),
                    )
                    .clicked()
                    {
                        *navigate = Some(pins::source(&task.target));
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
            },
        );
        reveal_focus(row.header_response);
    }
}
