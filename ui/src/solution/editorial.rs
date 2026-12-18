//! An accepted observation becomes a claim assessment only after a separate editor action.
use super::*;
use pulse::verification::{editorial::*, paths, Task, VerificationStore};
use relations::EvidenceRole;
use std::collections::{BTreeMap, BTreeSet};
use widgets::{field, identifier, reveal_focus, Lang};
mod compose;
mod history;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Editor {
    epoch: u64,
    history: Option<Box<Ledger>>,
    through: String,
    draft: Option<compose::Draft>,
    error: Option<String>,
}

impl Editor {
    pub(super) fn latest(epoch: u64, page: EditorialProjection) -> Self {
        Self {
            epoch,
            history: Some(Box::new(Ledger::new(page, false))),
            ..Default::default()
        }
    }
}
struct Ledger {
    page: EditorialProjection,
    explicit_cut: bool,
    matched: std::cell::RefCell<BTreeMap<String, bool>>,
    roots: BTreeMap<String, usize>,
    linked: BTreeMap<String, BTreeSet<String>>,
}

impl Ledger {
    fn exact<'a>(
        &self,
        tasks: &'a checks::state::Tasks,
        record: &AcceptedFindingRef,
    ) -> Option<&'a Task> {
        let task = tasks.get(&record.task)?;
        let matches = *self
            .matched
            .borrow_mut()
            .entry(record.record_hash.clone())
            .or_insert_with(|| {
                self.page
                    .candidate(task, &record.attempt)
                    .is_ok_and(|candidate| candidate == *record)
            });
        matches.then_some(task)
    }
    fn new(page: EditorialProjection, explicit_cut: bool) -> Self {
        let roots = page
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e.change, EditorialChange::Link { .. }))
            .map(|(i, e)| (e.id.clone(), i))
            .collect();
        let mut linked = BTreeMap::<String, BTreeSet<String>>::new();
        for link in &page.active {
            linked
                .entry(link.finding.task.clone())
                .or_default()
                .insert(link.finding.attempt.clone());
        }
        Self {
            page,
            explicit_cut,
            matched: Default::default(),
            roots,
            linked,
        }
    }
}
pub(super) struct Response {
    epoch: u64,
    path: String,
    projection: Box<Ledger>,
}

impl Studio {
    pub(super) fn editorial_panel(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        let epoch = self.checks.database_epoch();
        let editor = &mut self.editorial;
        if editor.epoch != epoch {
            *editor = Editor {
                epoch,
                ..Default::default()
            };
        }
        let Some(mut inputs) = self.checks.exchange_inputs() else {
            return;
        };
        let readonly = self.replay.is_some();
        let selected = self.inbox.editorial();
        let mut read = None;
        let mut write = None;
        let mut navigate = None;
        ui.push_id(("editorial", epoch), |ui| {
            ui.add_enabled_ui(self.pending.is_none(), |ui| {
                let title=l.t("Editorial decisions", "Decyzje redakcyjne");
                let header=egui::CollapsingHeader::new(title).open(selected.map(|_|true)).show(ui,|ui| {
                        ui.weak(l.t(
                            "Local history · accepting a check leaves the claim unchanged.",
                            "Historia lokalna · akceptacja weryfikacji pozostawia tezę bez zmian.",
                        ));
                        field(
                            ui,
                            l.t(
                                "Recording cut (empty for latest)",
                                "Do numeru wpisu (puste pole oznacza najnowszy)",
                            ),
                            &mut editor.through,
                        );
                        if reveal_focus(
                            ui.button(l.t("Load editorial history", "Wczytaj historię decyzji")),
                        )
                        .clicked()
                        {
                            read = Some(editor.through.trim().to_owned());
                        }
                        if let Some(reason) = &editor.error {
                            ui.colored_label(theme::AMBER(), reason);
                        }
                        let Some(ledger) = editor.history.as_ref() else {
                            return;
                        };
                        let page = &ledger.page;
                        let latest = !ledger.explicit_cut;
                        let entered = editor.through.trim();
                        if read.is_some()
                            || (latest && !entered.is_empty())
                            || (!latest && entered.parse::<u64>().ok() != Some(page.through))
                        {
                            editor.draft = None;
                            ui.weak(l.t(
                                "Load the selected recording cut.",
                                "Wczytaj wybrany zakres wpisów.",
                            ));
                            return;
                        }
                        ui.label(format!(
                            "{} · {} · {} {}",
                            l.t("Recorded through", "Zapisano do wpisu"),
                            page.recorded_through,
                            page.active.len(),
                            l.t("active", "aktywnych")
                        ));
                        if !latest || readonly {
                            ui.weak(l.t("Read-only history", "Historia tylko do odczytu"));
                        }
                        let mut choose = None;
                        if selected.is_none(){history::show(ui, l, ledger, &mut inputs, w, &mut navigate);}
                        if latest && !readonly && page.store_id.is_none(){
                            ui.weak(l.t("Upgrade this database with verify migrate and reload tasks.","Zaktualizuj bazę poleceniem verify migrate i wczytaj zadania ponownie."));
                        }
                        if latest && !readonly && page.store_id.is_some() {
                            choose = compose::choices(ui, l, ledger, &mut inputs, w,selected);
                        }
                        if let Some(selected) = choose {
                            editor.error = None;
                            editor.draft = match selected {
                                Ok(draft) => Some(draft),
                                Err(err) => {
                                    editor.error = Some(err.to_string());
                                    None
                                }
                            };
                        }
                        if let Some(draft) = editor.draft.as_mut() {
                            let (command, cancel) = draft.draw(ui, l, inputs.actor, inputs.tasks,ledger);
                            if cancel {
                                editor.draft = None;
                            }
                            write = command;
                        }
                    });
                reveal_focus(header.header_response);
            });
        });
        if let Some(next) = navigate {
            match self.nav.apply(w, next) {
                Ok(()) => {
                    self.checks.shown = false;
                    self.drawer = false;
                }
                Err(err) => self.error(err),
            }
            return;
        }
        if read.is_none() && write.is_none() {
            return;
        }
        let path = inputs.path.to_owned();
        let snapshot = w.clone();
        let origin = self.opened_from.clone();
        let scope = EditorialScope::from_workspace(w);
        self.run(move || {
            let file =
                paths::database_path(Path::new(&path), &snapshot.mapping, &origin.protected())?;
            if !file.is_file() {
                return Err(Error("verification database not found".into()));
            }
            let explicit_cut = read.as_deref().is_some_and(|s| !s.is_empty());
            let through = read
                .as_deref()
                .filter(|s| !s.is_empty())
                .map(str::parse::<u64>)
                .transpose()
                .map_err(|_| Error("invalid recording cut".into()))?
                .unwrap_or(u64::MAX);
            let mut committed = None;
            let store = if let Some(action) = write {
                let workspace = if matches!(action, EditorialAction::Withdraw { .. }) {
                    None
                } else {
                    let current = paths::current_manifest(
                        origin.manifest_path(),
                        &snapshot.receipt.manifest_hash,
                        &snapshot.receipt.manifest,
                    )?;
                    let loaded = Workspace::load(current, &snapshot.mapping)?;
                    paths::current_manifest(
                        origin.manifest_path(),
                        &snapshot.receipt.manifest_hash,
                        &snapshot.receipt.manifest,
                    )?;
                    Some(loaded)
                };
                let mut bytes = [0u8; 16];
                getrandom::fill(&mut bytes).map_err(|e| Error(e.to_string()))?;
                let mut store = VerificationStore::open(&file)?;
                let event = store.execute_editorial(
                    &format!("ui-{:032x}", u128::from_le_bytes(bytes)),
                    &scope,
                    workspace.as_ref(),
                    &action,
                )?;
                committed = Some(event.id);
                store
            } else {
                VerificationStore::open_read_only(&file)?
            };
            let page = store
                .editorial_at(&scope, through)
                .map_err(|error| match committed {
                    Some(id) => Error(format!("Decision {id} committed. Reload failed: {error}")),
                    None => error,
                })?;
            let projection = Box::new(Ledger::new(page, explicit_cut));
            Ok(Outcome::Editorial(Response {
                epoch,
                path,
                projection,
            }))
        });
    }
    pub(super) fn editorial_loaded(&mut self, response: Response) {
        if self.checks.database_epoch() != response.epoch
            || self.checks.path.trim() != response.path
            || !self.workspace.as_ref().is_some_and(|w| {
                response.projection.page.scope == EditorialScope::from_workspace(w)
            })
        {
            return;
        }
        if self.checks.store_id != response.projection.page.store_id {
            self.editorial = Default::default();
            self.error(Error("Verification database changed. Reload tasks.".into()));
            return;
        }
        self.inbox = Default::default();
        self.editorial = Editor {
            epoch: response.epoch,
            through: if !response.projection.explicit_cut {
                String::new()
            } else {
                response.projection.page.through.to_string()
            },
            history: Some(response.projection),
            ..Default::default()
        };
    }
}

pub(super) fn caption(l: Lang, role: EvidenceRole) -> &'static str {
    match role {
        EvidenceRole::Challenges => l.t("Challenges", "Podważa"),
        EvidenceRole::Supports => l.t("Supports", "Wspiera"),
        EvidenceRole::Inconclusive => l.t("Inconclusive", "Nierozstrzygające"),
        EvidenceRole::OutsideScope => l.t("Outside scope", "Poza zakresem"),
    }
}

pub(super) fn claim(ui: &mut Ui, l: Lang, target: &EditorialClaim) {
    render_claim(ui, l, target, None)
}

fn render_claim(ui: &mut Ui, l: Lang, target: &EditorialClaim, compact: Option<u64>) {
    let (source, statement) = match target {
        EditorialClaim::Document {
            key,
            source,
            statement,
            ..
        } => {
            ui.strong(key);
            (source, statement)
        }
        EditorialClaim::Experiment {
            experiment,
            claim,
            source,
            statement,
            ..
        } => {
            ui.strong(format!(
                "{} · {}@{}",
                experiment, claim.alias, claim.revision
            ));
            (source, statement)
        }
    };
    if let Some(seq) = compact {
        widgets::excerpt(
            ui,
            statement,
            &format!("{} · #{seq}", l.t("Full statement", "Pełna treść")),
            &format!("{} · #{seq}", l.t("Collapse statement", "Zwiń treść")),
        );
    } else {
        ui.label(statement);
    }
    identifier(ui, l.t("Revision", "Rewizja"), &source.revision);
    identifier(ui, l.t("Source hash", "Skrót źródła"), &source.hash);
}
