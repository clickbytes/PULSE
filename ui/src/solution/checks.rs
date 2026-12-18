//! Local, explicit workflow. No automatic task execution on refresh or on opening a project.
use super::*;
#[cfg(test)]
mod tests;
use pulse::verification::{Action, CheckResult, Decision, FrozenSample, Task, VerificationStore};
use std::collections::BTreeMap;
use widgets::{card, identifier, reveal_focus, Lang};

#[derive(Default)]
pub(super) struct Checks {
    pub shown: bool,
    pub path: String,
    actor: String,
    notes: BTreeMap<String, String>,
    tasks: Vec<Task>,
    loaded: String,
}
impl Checks {
    pub(super) fn exchange_inputs(&self) -> (&str, &str, &[Task]) {
        if self.loaded == self.path {
            (&self.path, self.actor.trim(), &self.tasks)
        } else {
            ("", "", &[])
        }
    }
}
impl Studio {
    pub(super) fn checks_panel(&mut self, ui: &mut Ui, l: Lang, w: &SolutionView) {
        let mut request = None;
        let mut reload = false;
        let mut show = None;
        let checks = &mut self.checks;
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            card(ui, l.t("Local verification", "Lokalna weryfikacja"), |ui| {
                widgets::field(
                    ui,
                    l.t("Local SQLite file", "Lokalny plik SQLite"),
                    &mut checks.path,
                );
                widgets::field(ui, l.t("Your name", "Twoje imię"), &mut checks.actor);
                let path_ok = !checks.path.trim().is_empty();
                let actor = checks.actor.trim();
                let ready = path_ok && !actor.is_empty();
                if reveal_focus(ui.add_enabled(
                    path_ok,
                    egui::Button::new(l.t("Load tasks", "Wczytaj zadania")),
                ))
                .clicked()
                {
                    reload = true
                }
                let location = &self.nav.current;
                if let (Some(key), Some(id)) = (&location.document, &location.sample) {
                    match FrozenSample::from_workspace(w, key, id) {
                        Ok(target) => {
                            summary(ui, l, &target);
                            if reveal_focus(ui.add_enabled(
                                ready,
                                egui::Button::new(
                                    l.t("Queue sample check", "Zleć sprawdzenie próbki"),
                                ),
                            ))
                            .clicked()
                            {
                                request = Some(Action::Queue {
                                    target: Box::new(target),
                                    requested_by: actor.into(),
                                });
                            }
                        }
                        Err(e) => {
                            ui.colored_label(theme::AMBER(), e.0);
                        }
                    }
                } else {
                    ui.weak(l.t(
                        "Select a sample in a document to queue a check.",
                        "Wybierz próbkę w dokumencie, aby zlecić sprawdzenie.",
                    ));
                }
            });
            if checks.loaded != checks.path || checks.loaded.is_empty() {
                return;
            }
            let actor = checks.actor.trim();
            let ready = !actor.is_empty();
            for task in &checks.tasks {
                let frozen = &task.target;
                if frozen.lab() != w.manifest.lab_id || frozen.solution() != w.manifest.solution_id
                {
                    continue;
                }
                let exact = FrozenSample::from_workspace(w, frozen.document(), frozen.sample())
                    .is_ok_and(|s| s == *frozen);
                ui.push_id(&task.id, |ui| {
                    card(ui, &task.id, |ui| {
                        summary(ui, l, frozen);
                        if exact {
                            if reveal_focus(
                                ui.button(l.t("Show pinned sample", "Pokaż przypiętą próbkę")),
                            )
                            .clicked()
                            {
                                show =
                                    Some((frozen.document().to_owned(), frozen.sample().to_owned()))
                            }
                        } else {
                            ui.colored_label(
                                theme::AMBER(),
                                l.t(
                                    "Frozen inputs differ from this view",
                                    "Przypięte wejścia różnią się od bieżącego widoku",
                                ),
                            );
                        }
                        for attempt in &task.attempts {
                            ui.separator();
                            identifier(ui, &attempt.requested_by, &attempt.id);
                            if let Some(obs) = &attempt.observation {
                                let text = match obs.result {
                                    CheckResult::AboveThreshold => {
                                        l.t("Above threshold", "Powyżej progu")
                                    }
                                    CheckResult::AtOrBelowThreshold => l.t(
                                        "At or below threshold",
                                        "Na poziomie progu lub poniżej",
                                    ),
                                    CheckResult::Unavailable => {
                                        l.t("Observation unavailable", "Brak obserwacji")
                                    }
                                };
                                ui.strong(text);
                            }
                            if let Some(f) = &attempt.finding {
                                identifier(
                                    ui,
                                    &format!("{} · {}", l.t("Proposal", "Propozycja"), f.author),
                                    &f.id,
                                )
                            }
                            if let Some(a) = &attempt.assessment {
                                let text = match a.decision {
                                    Decision::Accept => l.t("Accepted", "Przyjęte"),
                                    Decision::Dismiss => l.t("Dismissed", "Odrzucone"),
                                };
                                ui.label(format!("{text} · {} · {}", a.reviewer, a.reason));
                            }
                        }
                        let Some(a) = task.attempts.last() else {
                            return;
                        };
                        let task = task.id.clone();
                        let attempt = a.id.clone();
                        if a.observation.is_none() {
                            ui.weak(l.t("Queued", "W kolejce"));
                            if reveal_focus(ui.button(l.t("Run check", "Wykonaj sprawdzenie")))
                                .clicked()
                            {
                                request = Some(Action::Run { task, attempt })
                            }
                            return;
                        }
                        if let Some(f) = a.finding.as_ref().filter(|_| a.assessment.is_none()) {
                            let note = checks.notes.entry(f.id.clone()).or_default();
                            widgets::field(ui, l.t("Review reason", "Uzasadnienie oceny"), note);
                            ui.horizontal_wrapped(|ui| {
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
                                    if reveal_focus(ui.add_enabled(
                                        ready && !note.trim().is_empty(),
                                        egui::Button::new(label),
                                    ))
                                    .clicked()
                                    {
                                        request = Some(Action::Assess {
                                            task: task.clone(),
                                            attempt: attempt.clone(),
                                            finding: f.id.clone(),
                                            decision,
                                            reviewer: actor.into(),
                                            reason: note.trim().into(),
                                        })
                                    }
                                }
                            });
                            return;
                        }
                        if a.finding.is_none()
                            && frozen.value().is_some()
                            && reveal_focus(ui.add_enabled(
                                ready,
                                egui::Button::new(l.t("Propose finding", "Zaproponuj ustalenie")),
                            ))
                            .clicked()
                        {
                            request = Some(Action::Propose {
                                task: task.clone(),
                                attempt: attempt.clone(),
                                author: actor.into(),
                            })
                        }
                        if reveal_focus(ui.add_enabled(
                            ready,
                            egui::Button::new(l.t("New attempt", "Nowa próba")),
                        ))
                        .clicked()
                        {
                            request = Some(Action::Retry {
                                task,
                                attempt,
                                requested_by: actor.into(),
                            })
                        }
                    });
                });
            }
        });
        if let Some((key, id)) = show {
            match self
                .nav
                .apply(w, Navigate::Document(key))
                .and_then(|_| self.nav.apply(w, Navigate::Sample(id)))
            {
                Ok(()) => self.checks.shown = false,
                Err(e) => self.error(e),
            }
        }
        if reload || request.is_some() {
            let expected = request.as_ref().and_then(|action| match action {
                Action::Queue { target, .. } => Some(target.hash().to_owned()),
                Action::Run { task, .. }
                | Action::Assess { task, .. }
                | Action::Retry { task, .. }
                | Action::Propose { task, .. } => self
                    .checks
                    .tasks
                    .iter()
                    .find(|t| t.id == *task)
                    .map(|t| t.target.hash().to_owned()),
            });
            self.checks.loaded.clear();
            let path = self.checks.path.clone();
            let lab = w.manifest.lab_id.clone();
            let solution = w.manifest.solution_id.clone();
            let roots = w
                .mapping
                .values()
                .map(|m| m.path.clone())
                .collect::<Vec<_>>();
            self.run(move || {
                let file = Path::new(path.trim());
                if !file.is_file() && !matches!(request, Some(Action::Queue { .. })) {
                    return Err(Error("verification database not found".into()));
                }
                let parent = std::path::absolute(file)?
                    .parent()
                    .ok_or_else(|| Error("choose a local file".into()))?
                    .canonicalize()?;
                if roots.iter().any(|r| {
                    r.canonicalize().is_ok_and(|root| {
                        parent.starts_with(&root)
                            || file.canonicalize().is_ok_and(|f| f.starts_with(&root))
                    })
                }) {
                    return Err(Error("save the database outside source folders".into()));
                }
                let mut store = VerificationStore::open(file)?;
                if let Some(action) = request {
                    let mut bytes = [0u8; 16];
                    getrandom::fill(&mut bytes).map_err(|e| Error(e.to_string()))?;
                    let hash = expected.ok_or_else(|| Error("reload verification tasks".into()))?;
                    store.execute_checked(
                        &format!("ui-{:032x}", u128::from_le_bytes(bytes)),
                        &action,
                        Some(&hash),
                    )?;
                }
                let tasks = store
                    .tasks()?
                    .into_iter()
                    .filter(|t| t.target.lab() == lab && t.target.solution() == solution)
                    .collect();
                Ok(Outcome::Checks(path, tasks))
            })
        }
    }
    pub(super) fn loaded_tasks(&mut self, path: String, tasks: Vec<Task>) {
        self.checks.loaded = path;
        self.checks.tasks = tasks;
    }
}
fn summary(ui: &mut Ui, l: Lang, target: &FrozenSample) {
    ui.label(format!("{} / {}", target.document(), target.sample()));
    let value = target
        .value()
        .map(|x| x.to_string())
        .unwrap_or_else(|| l.t("missing", "brak").into());
    ui.label(format!(
        "{value} {} · {} {} {}",
        target.unit(),
        l.t("threshold", "próg"),
        target.threshold(),
        target.unit()
    ));
    identifier(ui, l.t("Inputs", "Wejścia"), target.hash());
}
