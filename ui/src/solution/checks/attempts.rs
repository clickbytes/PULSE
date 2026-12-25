use super::{state::NoteKey, *};
use pulse::{
    rules::Method,
    verification::{Attempt, CheckResult, Decision, Observation},
};

pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    task: &Task,
    actor: &str,
    notes: &mut BTreeMap<NoteKey, String>,
) -> Option<Action> {
    let latest = task.attempts.last()?;
    let anchor = ui.make_persistent_id("latest-attempt");
    let previous = ui.data(|data| data.get_temp::<String>(anchor));
    let page = "check-attempts";
    if previous.as_deref() != Some(&latest.id) {
        widgets::show_item(ui, page, task.attempts.len() - 1);
        ui.data_mut(|data| data.insert_temp(anchor, latest.id.clone()));
    }
    let range = widgets::page_with_labels(
        ui,
        page,
        task.attempts.len(),
        l.t("Previous attempts", "Poprzednie próby"),
        l.t("Next attempts", "Następne próby"),
    );
    let showing_latest = range.end == task.attempts.len();
    for attempt in &task.attempts[range] {
        describe(ui, l, attempt);
    }
    if showing_latest {
        return latest_action(ui, l, task, latest, actor, notes);
    }
    None
}

fn describe(ui: &mut Ui, l: Lang, attempt: &Attempt) {
    ui.separator();
    identifier(ui, &attempt.requested_by, &attempt.id);
    if let Some(obs) = &attempt.observation {
        ui.strong(observation_text(l, obs));
    }
    if let Some(f) = &attempt.finding {
        identifier(
            ui,
            &format!("{} · {}", l.t("Proposal", "Propozycja"), f.author),
            &f.id,
        );
    }
    if let Some(a) = &attempt.assessment {
        let text = match a.decision {
            Decision::Accept => l.t("Accepted", "Przyjęte"),
            Decision::Dismiss => l.t("Dismissed", "Odrzucone"),
        };
        ui.label(format!("{text} · {} · {}", a.reviewer, a.reason));
    }
}

fn observation_text(l: Lang, obs: &Observation) -> &'static str {
    match (obs.result, obs.method) {
        (CheckResult::AboveThreshold, Some(Method::ExpV1)) => l.t(
            "Absolute error exceeds limit",
            "Błąd bezwzględny przekracza próg",
        ),
        (CheckResult::AtOrBelowThreshold, Some(Method::ExpV1)) => l.t(
            "Absolute error within limit",
            "Błąd bezwzględny w granicach progu",
        ),
        (CheckResult::AboveThreshold, _) => l.t("Above threshold", "Powyżej progu"),
        (CheckResult::AtOrBelowThreshold, _) => {
            l.t("At or below threshold", "Na poziomie progu lub poniżej")
        }
        (CheckResult::Unavailable, _) => l.t("Observation unavailable", "Brak obserwacji"),
    }
}

fn latest_action(
    ui: &mut Ui,
    l: Lang,
    task: &Task,
    latest: &Attempt,
    actor: &str,
    notes: &mut BTreeMap<NoteKey, String>,
) -> Option<Action> {
    let ready = !actor.is_empty();
    if latest.observation.is_none() {
        ui.weak(l.t("Queued", "W kolejce"));
        return reveal_focus(ui.button(l.t("Run check", "Wykonaj sprawdzenie")))
            .clicked()
            .then(|| Action::Run {
                task: task.id.clone(),
                attempt: latest.id.clone(),
            });
    }
    if let Some(finding) = latest
        .finding
        .as_ref()
        .filter(|_| latest.assessment.is_none())
    {
        let note = notes
            .entry(NoteKey::new(task, &latest.id, &finding.id))
            .or_default();
        widgets::field(ui, l.t("Review reason", "Uzasadnienie oceny"), note);
        return ui
            .horizontal_wrapped(|ui| {
                let mut action = None;
                for (label, decision) in [
                    (
                        l.t("Accept finding", "Przyjmij ustalenie"),
                        Decision::Accept,
                    ),
                    (
                        l.t("Dismiss finding", "Odrzuć ustalenie"),
                        Decision::Dismiss,
                    ),
                ] {
                    if reveal_focus(
                        ui.add_enabled(ready && !note.trim().is_empty(), egui::Button::new(label)),
                    )
                    .clicked()
                    {
                        action = Some(Action::Assess {
                            task: task.id.clone(),
                            attempt: latest.id.clone(),
                            finding: finding.id.clone(),
                            decision,
                            reviewer: actor.into(),
                            reason: note.trim().into(),
                            record: Default::default(),
                        });
                    }
                }
                action
            })
            .inner;
    }
    if latest.finding.is_none()
        && task.target.value().is_some()
        && reveal_focus(ui.add_enabled(
            ready,
            egui::Button::new(l.t("Propose finding", "Zaproponuj ustalenie")),
        ))
        .clicked()
    {
        return Some(Action::Propose {
            task: task.id.clone(),
            attempt: latest.id.clone(),
            author: actor.into(),
        });
    }
    reveal_focus(ui.add_enabled(ready, egui::Button::new(l.t("New attempt", "Nowa próba"))))
        .clicked()
        .then(|| Action::Retry {
            task: task.id.clone(),
            attempt: latest.id.clone(),
            requested_by: actor.into(),
        })
}
