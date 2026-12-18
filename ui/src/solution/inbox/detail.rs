use super::*;
use widgets::identifier;
pub(super) enum Command {
    Review,
    Draft,
    Source(Navigate),
    Compare(String),
    Inspect(wording::Selection),
}
pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    page: &Mounted,
    key: &InboxKey,
    context: &wording::Context<'_>,
    w: &SolutionView,
) -> Option<Command> {
    let row = page.inbox.row(key)?;
    let record = page.inbox.record(&page.snapshot, key)?;
    let (task, attempt) = match record {
        InboxRecord::Check(task, attempt) => {
            ui.strong(l.t("Verification attempt", "Próba weryfikacji"));
            (task, &attempt.id)
        }
        InboxRecord::Handoff(item) => {
            ui.strong(format!("{} → {}", item.sender.key, item.recipient.key));
            identifier(ui, l.t("Handoff", "Przekazanie"), &item.id);
            ui.label(&item.purpose);
            if let Some(response) = &item.response {
                ui.label(format!("{} · {}", response.actor, response.reason));
            }
            if let Some(withdrawal) = &item.withdrawal {
                ui.label(format!("{} · {}", withdrawal.actor, withdrawal.reason));
            }
            (page.task(&item.task)?, &item.attempt)
        }
        InboxRecord::Editorial(link) => {
            ui.strong(format!(
                "#{} · {}",
                link.sequence,
                editorial::caption(l, link.role)
            ));
            identifier(ui, l.t("Decision", "Decyzja"), &link.head);
            ui.label(format!("{} · {}", link.editor, link.reason));
            editorial::claim(ui, l, &link.claim);
            if context.compare(ui, l, &link.link) {
                return Some(Command::Compare(link.link.clone()));
            }
            if let Some(next) = context.reviews.dependents(ui, l, w, &link.claim) {
                return Some(Command::Source(next));
            }
            (page.task(&link.finding.task)?, &link.finding.attempt)
        }
    };
    if let Some(next) = evidence(
        ui,
        l,
        task,
        attempt,
        row.source == SourceAvailability::Exact,
    ) {
        return Some(Command::Source(next));
    }
    if let Some(selection) = context.inspect(ui, l, task, attempt) {
        return Some(Command::Inspect(selection));
    }
    if page.inbox.store_id.is_none() {
        ui.weak(l.t(
            "Use verify migrate and reload to review this legacy store.",
            "Użyj verify migrate i wczytaj ponownie starszą bazę.",
        ));
    } else {
        if can_draft(row) {
            ui.weak(l.t(
                "Attach only the exact sample. You supply the claim and decide its scope.",
                "Dołączysz samą próbkę. Treść tezy i jej zakres określasz samodzielnie.",
            ));
            if reveal_focus(ui.add_enabled(
                context.ready,
                egui::Button::new(l.t("Use sample in claim draft", "Dołącz próbkę do szkicu tezy")),
            ))
            .clicked()
            {
                return Some(Command::Draft);
            }
        }
        if reveal_focus(ui.button(l.t("Open in checks", "Otwórz w weryfikacji"))).clicked() {
            return Some(Command::Review);
        }
    }
    None
}

pub(super) fn evidence(
    ui: &mut Ui,
    l: Lang,
    task: &pulse::verification::Task,
    attempt: &str,
    exact: bool,
) -> Option<Navigate> {
    identifier(ui, l.t("Check", "Weryfikacja"), &task.id);
    identifier(ui, l.t("Attempt", "Próba"), attempt);
    pins::summary(ui, l, &task.target);
    if let Some(a) = task.attempts.iter().find(|a| a.id == *attempt) {
        if let Some(f) = &a.finding {
            identifier(ui, l.t("Finding", "Ustalenie"), &f.id);
        }
        if let Some(review) = &a.assessment {
            ui.label(format!("{} · {}", review.reviewer, review.reason));
        }
    }
    if exact {
        if reveal_focus(ui.button(l.t("Open inbox sample", "Otwórz próbkę ze sprawy"))).clicked()
        {
            return Some(pins::source(&task.target));
        }
    } else {
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "Exact source unavailable in this view",
                "Brak zgodnej wersji źródła w widoku",
            ),
        );
    }
    None
}

impl Mounted {
    pub(super) fn task(&self, id: &str) -> Option<&pulse::verification::Task> {
        let tasks = &self.snapshot.tasks;
        let i = tasks
            .binary_search_by(|task| task.id.as_str().cmp(id))
            .ok()?;
        tasks.get(i)
    }
}
