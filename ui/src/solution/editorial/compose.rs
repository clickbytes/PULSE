use super::*;
use checks::{state::Tasks, ExchangeInputs};

enum Intent {
    Link,
    Correct(String),
    Withdraw(String),
}

pub(super) struct Draft {
    intent: Intent,
    finding: AcceptedFindingRef,
    claim: EditorialClaim,
    role: Option<EvidenceRole>,
    reason: String,
}

pub(super) fn choices(
    ui: &mut Ui,
    l: Lang,
    ledger: &Ledger,
    inputs: &mut ExchangeInputs<'_>,
    w: &Arc<SolutionView>,
    focus: Option<&str>,
) -> Option<Result<Draft>> {
    let mut selected = None;
    let active = &ledger.page.active;
    if !active.is_empty() {
        ui.strong(l.t("Active links", "Aktywne powiązania"));
        let range = if let Some(id) = focus {
            let i = active.iter().position(|link| link.link == id)?;
            i..i + 1
        } else {
            widgets::page(ui, l, "active-links", active.len())
        };
        for link in &active[range] {
            ui.push_id(&link.head, |ui| {
                ui.label(format!(
                    "#{} · {} · {}",
                    link.sequence,
                    caption(l, link.role),
                    link.finding.attempt
                ));
                ui.label(format!("{} · {}", link.editor, link.reason));
                render_claim(ui, l, &link.claim, Some(link.sequence));
                let current = ledger.exact(inputs.tasks, &link.finding).is_some_and(|t| {
                    t.target.hash() == link.finding.input_hash && inputs.matches.exact(w, &t.target)
                });
                ui.horizontal_wrapped(|ui| {
                    for (allowed, label, intent) in [
                        (
                            current,
                            l.t("Review correction", "Przejrzyj korektę"),
                            Intent::Correct(link.head.clone()),
                        ),
                        (
                            true,
                            l.t("Review withdrawal", "Przejrzyj wycofanie"),
                            Intent::Withdraw(link.head.clone()),
                        ),
                    ] {
                        if reveal_focus(ui.add_enabled(allowed, egui::Button::new(label))).clicked()
                        {
                            selected = Some(Ok(Draft {
                                intent,
                                finding: link.finding.clone(),
                                claim: link.claim.clone(),
                                role: None,
                                reason: String::new(),
                            }));
                        }
                    }
                });
            });
        }
    }
    if focus.is_some() {
        return selected;
    }
    let accepted = inputs.tasks.assessed_accepts();
    ui.strong(format!(
        "{} · {}",
        l.t("Accepted observations", "Zaakceptowane obserwacje"),
        accepted.len()
    ));
    let range = widgets::page(ui, l, "linkable-findings", accepted.len());
    for &(task_index, attempt_index) in &accepted[range] {
        let task = &inputs.tasks.all()[task_index];
        let attempt = &task.attempts[attempt_index];
        let same = inputs.matches.exact(w, &task.target);
        let linked = ledger
            .linked
            .get(&task.id)
            .is_some_and(|ids| ids.contains(&attempt.id));
        let label = if linked {
            l.t("Already linked", "Już powiązano")
        } else if !same {
            l.t("Inputs unavailable", "Brak zgodnych wejść")
        } else {
            l.t("Preview link", "Podgląd powiązania")
        };
        if reveal_focus(ui.add_enabled(
            same && !linked,
            egui::Button::new(format!(
                "{label} · {} · {}",
                attempt.id,
                task.target.sample()
            )),
        ))
        .clicked()
        {
            selected = Some(Draft::new(&ledger.page, task, &attempt.id, w));
        }
    }
    selected
}

impl Draft {
    fn new(
        page: &EditorialProjection,
        task: &Task,
        attempt: &str,
        w: &SolutionView,
    ) -> Result<Self> {
        Ok(Self {
            intent: Intent::Link,
            finding: page.candidate(task, attempt)?,
            claim: EditorialClaim::preview(task, w)?,
            role: None,
            reason: String::new(),
        })
    }
    pub(super) fn draw(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        actor: &str,
        tasks: &Tasks,
        ledger: &Ledger,
    ) -> (Option<EditorialAction>, bool) {
        let mut request = None;
        let mut cancel = false;
        ui.group(|ui| {
            ui.strong(l.t("Decision preview", "Podgląd decyzji"));
            claim(ui, l, &self.claim);
            let record = &self.finding;
            identifier(ui, l.t("Finding", "Ustalenie"), &record.finding);
            identifier(ui, l.t("Attempt", "Próba"), &record.attempt);
            let task = ledger.exact(tasks, record);
            let withdrawal = matches!(self.intent, Intent::Withdraw(_));
            if let Some(task) = task {
                pins::summary(ui, l, &task.target);
                if let Some(review) = task
                    .attempts
                    .iter()
                    .find(|a| a.id == record.attempt)
                    .and_then(|a| a.assessment.as_ref())
                {
                    ui.label(format!("{} · {}", review.reviewer, review.reason));
                }
            } else {
                ui.colored_label(
                    theme::AMBER(),
                    l.t("Reload matching tasks", "Wczytaj zgodne zadania"),
                );
            }
            if !withdrawal {
                ui.horizontal_wrapped(|ui| {
                    use EvidenceRole::*;
                    for role in [Supports, Challenges, Inconclusive, OutsideScope] {
                        reveal_focus(ui.selectable_value(
                            &mut self.role,
                            Some(role),
                            caption(l, role),
                        ));
                    }
                });
            }
            field(
                ui,
                l.t("Editorial reason", "Uzasadnienie decyzji"),
                &mut self.reason,
            );
            let ready = !actor.is_empty()
                && !self.reason.trim().is_empty()
                && (withdrawal || (self.role.is_some() && task.is_some()));
            let label = match &self.intent {
                Intent::Link => l.t("Confirm claim link", "Potwierdź powiązanie tezy"),
                Intent::Correct(_) => l.t("Confirm correction", "Potwierdź korektę"),
                Intent::Withdraw(_) => l.t("Confirm withdrawal", "Potwierdź wycofanie"),
            };
            ui.label(format!("{} · {}", l.t("Editor", "Redaktor"), actor));
            ui.horizontal_wrapped(|ui| {
                if reveal_focus(ui.add_enabled(ready, egui::Button::new(label))).clicked() {
                    let editor = actor.to_owned();
                    let reason = self.reason.trim().to_owned();
                    request = match &self.intent {
                        Intent::Link => self.role.map(|role| EditorialAction::Link {
                            finding: record.clone(),
                            role,
                            editor,
                            reason,
                            occurred_at: None,
                        }),
                        Intent::Correct(head) => self.role.map(|role| EditorialAction::Correct {
                            head: head.clone(),
                            role,
                            editor,
                            reason,
                            occurred_at: None,
                        }),
                        Intent::Withdraw(head) => Some(EditorialAction::Withdraw {
                            head: head.clone(),
                            editor,
                            reason,
                            occurred_at: None,
                        }),
                    };
                }
                cancel =
                    reveal_focus(ui.button(l.t("Discard preview", "Zamknij podgląd"))).clicked();
            });
        });
        (request, cancel)
    }
}
