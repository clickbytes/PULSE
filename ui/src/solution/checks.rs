//! Local, explicit workflow. No automatic task execution on refresh or on opening a project.
use super::*;
mod attempts;
pub(super) mod state;
#[cfg(test)]
mod tests;
use pulse::verification::{paths, Action, Task, VerificationStore};
use state::{ActiveTarget, NoteKey, TargetMatches, Tasks};
use std::collections::BTreeMap;
use widgets::{card, identifier, reveal_focus, Lang};

#[derive(Default)]
pub(super) struct Checks {
    pub shown: bool,
    pub path: String,
    actor: String,
    notes: BTreeMap<NoteKey, String>,
    tasks: Tasks,
    loaded: bool,
    read: bool,
    reading: u64,
    database: String,
    pub(super) store_id: Option<String>,
    epoch: u64,
    target: ActiveTarget,
    matches: TargetMatches,
}

pub(super) struct ExchangeInputs<'a> {
    pub path: &'a str,
    pub actor: &'a str,
    pub tasks: &'a Tasks,
    pub matches: &'a mut TargetMatches,
}

impl Checks {
    fn sync_database(&mut self) {
        let path = self.path.trim();
        if self.database != path {
            self.database = path.into();
            self.epoch = self.epoch.wrapping_add(1);
            self.notes.clear();
            self.tasks = Tasks::default();
            self.matches = TargetMatches::default();
            self.loaded = false;
            self.read = false;
            self.reading = self.reading.wrapping_add(1);
            self.store_id = None;
        }
    }

    /// Tasks of the last completed read. They stay readable while the next read runs.
    pub(super) fn read_tasks(&self) -> Option<&Tasks> {
        self.read.then_some(&self.tasks)
    }

    /// Changes with every completed read of the database.
    pub(super) fn reading(&self) -> u64 {
        self.reading
    }

    pub(super) fn requester(&self) -> &str {
        self.actor.trim()
    }

    pub(super) fn database_epoch(&self) -> u64 {
        self.epoch
    }

    pub(super) fn exchange_inputs(&mut self) -> Option<ExchangeInputs<'_>> {
        (self.loaded && !self.database.is_empty() && self.database == self.path.trim()).then_some(
            ExchangeInputs {
                path: &self.database,
                actor: self.actor.trim(),
                tasks: &self.tasks,
                matches: &mut self.matches,
            },
        )
    }
}
impl Studio {
    pub(super) fn checks_panel(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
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
                checks.sync_database();
                self.inbox.reset_if_changed(checks.epoch);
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
                if self.inbox.focus.is_some() {
                    if reveal_focus(ui.button(l.t("Back to inbox", "Wróć do spraw"))).clicked() {
                        self.inbox.open();
                    }
                    return;
                }
                if self.replay.is_none()
                    && reveal_focus(ui.add_enabled(
                        path_ok,
                        egui::Button::new(l.t("Load research inbox", "Wczytaj sprawy badawcze")),
                    ))
                    .clicked()
                {
                    self.inbox.requested = true;
                }
                if let Some(choice) = checks.target.get(w, l, &self.nav.current) {
                    match choice {
                        Ok(target) => {
                            pins::summary(ui, l, target);
                            if reveal_focus(ui.add_enabled(
                                ready,
                                egui::Button::new(
                                    l.t("Queue sample check", "Zleć sprawdzenie próbki"),
                                ),
                            ))
                            .clicked()
                            {
                                request = Some(Action::Queue {
                                    target: Box::new(target.clone()),
                                    requested_by: actor.into(),
                                });
                            }
                        }
                        Err(e) => {
                            ui.colored_label(theme::AMBER(), &e.0);
                        }
                    }
                } else {
                    ui.weak(l.t(
                        "Select a sample in a document or experiment to queue a check.",
                        "Wybierz próbkę w dokumencie lub eksperymencie, aby zlecić sprawdzenie.",
                    ));
                }
            });
            if !checks.loaded {
                return;
            }
            let actor = checks.actor.trim();
            let page = if let Some(id) = self.inbox.check() {
                let Ok(index) = checks
                    .tasks
                    .all()
                    .binary_search_by(|task| task.id.as_str().cmp(id))
                else {
                    return;
                };
                index..index + 1
            } else if self.inbox.focus.is_some() {
                return;
            } else {
                widgets::page_with_labels(
                    ui,
                    ("verification-tasks", checks.epoch),
                    checks.tasks.all().len(),
                    l.t("Previous checks", "Poprzednie sprawdzenia"),
                    l.t("Next checks", "Następne sprawdzenia"),
                )
            };
            for task in &checks.tasks.all()[page] {
                let frozen = &task.target;
                let exact = checks.matches.exact(w, frozen);
                ui.push_id((checks.epoch, &task.id, frozen.hash()), |ui| {
                    card(ui, &task.id, |ui| {
                        pins::summary(ui, l, frozen);
                        if exact {
                            if reveal_focus(
                                ui.button(l.t("Show pinned sample", "Pokaż przypiętą próbkę")),
                            )
                            .clicked()
                            {
                                show = Some(pins::source(frozen));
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
                        if let Some(action) = attempts::show(ui, l, task, actor, &mut checks.notes)
                        {
                            request = Some(action);
                        }
                    });
                });
            }
        });
        if let Some(command) = show {
            match self.nav.apply(w, command) {
                Ok(()) => self.checks.shown = false,
                Err(e) => self.error(e),
            }
            return;
        }
        if reload || request.is_some() {
            self.run_store(w, request);
        }
    }

    /// One store action, or a plain read when there is none. The tasks are read again afterwards.
    pub(super) fn run_store(&mut self, w: &Arc<SolutionView>, request: Option<Action>) {
        if self.pending.is_some() || self.checks.database.is_empty() {
            return;
        }
        {
            let expected = request.as_ref().and_then(|action| match action {
                Action::Queue { target, .. } => Some(target.hash().to_owned()),
                Action::Run { task, .. }
                | Action::Assess { task, .. }
                | Action::Retry { task, .. }
                | Action::Propose { task, .. } => self
                    .checks
                    .tasks
                    .get(task)
                    .map(|t| t.target.hash().to_owned()),
            });
            self.checks.loaded = false;
            let path = self.checks.database.clone();
            let lab = w.manifest.lab_id.clone();
            let solution = w.manifest.solution_id.clone();
            let mapping = w.mapping.clone();
            let origin = self.opened_from.clone();
            let manifest_hash = w.receipt.manifest_hash.clone();
            let cached_manifest = w.receipt.manifest.clone();
            self.run(move || {
                let file =
                    paths::database_path(Path::new(path.trim()), &mapping, &origin.protected())?;
                let queue = matches!(request, Some(Action::Queue { .. }));
                if !file.is_file() && !queue {
                    return Err(Error("verification database not found".into()));
                }
                if queue {
                    paths::current_manifest(
                        origin.manifest_path(),
                        &manifest_hash,
                        &cached_manifest,
                    )?;
                }
                let store = if let Some(action) = request {
                    let mut bytes = [0u8; 16];
                    getrandom::fill(&mut bytes).map_err(|e| Error(e.to_string()))?;
                    let hash = expected.ok_or_else(|| Error("reload verification tasks".into()))?;
                    let mut store = VerificationStore::open(&file)?;
                    store.execute_checked(
                        &format!("ui-{:032x}", u128::from_le_bytes(bytes)),
                        &action,
                        Some(&hash),
                    )?;
                    store
                } else {
                    VerificationStore::open_read_only(&file)?
                };
                let tasks = store
                    .tasks()?
                    .into_iter()
                    .filter(|t| t.target.lab() == lab && t.target.solution() == solution)
                    .collect();
                Ok(Outcome::Checks(path, tasks, store.editorial_store_id()?))
            })
        }
    }
    #[cfg(test)]
    pub(super) fn loaded_tasks(&mut self, path: String, tasks: Vec<Task>) {
        self.loaded_store(path, tasks, None);
    }
    pub(super) fn loaded_store(&mut self, path: String, tasks: Vec<Task>, id: Option<String>) {
        self.checks.sync_database();
        if self.checks.database != path.trim() || self.checks.database.is_empty() {
            return;
        }
        let Some(w) = &self.workspace else { return };
        let tasks = tasks
            .into_iter()
            .filter(|task| {
                task.target.lab() == w.manifest.lab_id
                    && task.target.solution() == w.manifest.solution_id
            })
            .collect();
        self.editorial = Default::default();
        self.inbox = Default::default();
        if self.checks.store_id != id {
            self.desk = Default::default();
            self.checks.notes.clear();
        }
        self.checks.store_id = id;
        self.checks.tasks = Tasks::new(tasks);
        self.checks
            .notes
            .retain(|key, _| key.still_pending(&self.checks.tasks));
        self.checks.loaded = true;
        self.checks.read = true;
        self.checks.reading = self.checks.reading.wrapping_add(1);
    }
}
