//! Trusted local operator view. Proposal, approval, delivery and response are separate actions.
use super::checks::ExchangeInputs;
use super::*;
use pulse::verification::{handoff::*, paths, VerificationStore};
use std::collections::BTreeMap;
use widgets::{field, identifier, reveal_focus, Lang};

#[cfg(test)]
mod tests;
mod trail;

#[derive(PartialEq, Eq)]
struct Scope {
    db: String,
    epoch: u64,
    lab: String,
    solution: String,
}

#[derive(Default)]
struct Draft {
    purpose: String,
    recipient: String,
}

#[derive(Default)]
pub(super) struct Desk {
    scope: Option<Scope>,
    history: Option<Arc<Exchange>>,
    draft: Draft,
    reasons: BTreeMap<String, String>,
}

impl Desk {
    pub(super) fn loaded(w: &SolutionView, epoch: u64, path: &str, history: Exchange) -> Self {
        Self {
            scope: Some(Scope {
                db: path.into(),
                epoch,
                lab: w.manifest.lab_id.clone(),
                solution: w.manifest.solution_id.clone(),
            }),
            history: Some(Arc::new(history)),
            ..Default::default()
        }
    }
}
impl Studio {
    pub(super) fn exchange_panel(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        let path = self.checks.path.trim();
        let epoch = self.checks.database_epoch();
        if path.is_empty() || self.replay.is_some() {
            self.desk = Desk::default();
            return;
        }
        let mut navigate = None;
        let mut reload = false;
        let mut action = None;
        let selected = self.inbox.handoff();
        let desk = &mut self.desk;
        if !desk.scope.as_ref().is_some_and(|scope| {
            scope.db == path
                && scope.epoch == epoch
                && scope.lab == w.manifest.lab_id
                && scope.solution == w.manifest.solution_id
        }) {
            *desk = Desk {
                scope: Some(Scope {
                    db: path.to_owned(),
                    epoch,
                    lab: w.manifest.lab_id.clone(),
                    solution: w.manifest.solution_id.clone(),
                }),
                ..Desk::default()
            };
        }
        let Some(mut inputs) = self.checks.exchange_inputs() else {
            return;
        };
        let actor = inputs.actor;
        ui.push_id(("handoffs", epoch), |ui| {
            ui.add_enabled_ui(self.pending.is_none(), |ui| {
                let panel =
                    egui::CollapsingHeader::new(l.t("Local handoffs", "Przekazania lokalne"))
                        .open(selected.map(|_| true))
                        .show(ui, |ui| {
                            ui.weak(l.t(
                                "Local operator view · no network",
                                "Widok lokalnego operatora · bez sieci",
                            ));
                            if reveal_focus(
                                ui.button(
                                    l.t("Load handoff history", "Wczytaj historię przekazań"),
                                ),
                            )
                            .clicked()
                            {
                                reload = true
                            }
                            let Some(history) = &desk.history else { return };
                            let enabled = history.enabled;
                            ui.label(format!(
                                "{} · {}",
                                l.t("Policy generation", "Wersja zasad"),
                                history.generation
                            ));
                            if actor.is_empty() {
                                ui.weak(l.t("Enter your name above", "Podaj swoje imię powyżej"));
                            }
                            if selected.is_none() {
                                let label = if enabled {
                                    l.t("Disable new transfers", "Wyłącz nowe przekazania")
                                } else {
                                    l.t("Enable local transfers", "Włącz przekazania lokalne")
                                };
                                if reveal_focus(
                                    ui.add_enabled(!actor.is_empty(), egui::Button::new(label)),
                                )
                                .clicked()
                                {
                                    action = Some(HandoffAction::SetEnabled {
                                        enabled: !enabled,
                                        actor: actor.into(),
                                    })
                                }
                                let draft = ui.add_enabled_ui(enabled, |ui| {
                                    proposal(ui, l, w, &mut inputs, &mut desk.draft)
                                });
                                if let Some(next) = draft.inner {
                                    action = Some(next);
                                }
                            }
                            let range = if let Some(id) = selected {
                                let Some(i) = history.records.iter().position(|item| item.id == id)
                                else {
                                    return;
                                };
                                i..i + 1
                            } else {
                                widgets::page(ui, l, "transfers", history.records.len())
                            };
                            for item in &history.records[range] {
                                ui.push_id(&item.id, |ui| {
                                    let reason = desk.reasons.entry(item.id.clone()).or_default();
                                    let active =
                                        enabled && item.policy_generation == history.generation;
                                    let exact_recipient = item.recipient_study(w).is_some();
                                    if let Some(next) = trail::show(ui, l, w, item, &mut inputs) {
                                        navigate = Some(next);
                                    }
                                    if let Some(next) =
                                        review(ui, l, item, actor, reason, active, exact_recipient)
                                    {
                                        action = Some(next)
                                    }
                                });
                            }
                        });
                reveal_focus(panel.header_response);
            });
        });
        if let Some(command) = navigate {
            match self.nav.apply(w, command) {
                Ok(()) => {
                    self.checks.shown = false;
                    self.drawer = false;
                }
                Err(e) => self.error(e),
            }
            return;
        }
        if reload || action.is_some() {
            let path = inputs.path.to_owned();
            let snapshot = w.clone();
            let origin = self.opened_from.clone();
            let expected = desk.history.clone();
            self.run(move || {
                let file = paths::database_path(
                    Path::new(path.trim()),
                    &snapshot.mapping,
                    &origin.protected(),
                )?;
                if !file.is_file() {
                    return Err(Error("load verification tasks first".into()));
                }
                let store = if let Some(command) = action {
                    let pin = expected
                        .ok_or_else(|| Error("reload local handoffs".into()))?
                        .fingerprint()?;
                    let mut bytes = [0u8; 16];
                    getrandom::fill(&mut bytes).map_err(|e| Error(e.to_string()))?;
                    let raw = paths::current_manifest(
                        origin.manifest_path(),
                        &snapshot.receipt.manifest_hash,
                        &snapshot.receipt.manifest,
                    )?;
                    let current = Workspace::load(raw, &snapshot.mapping)?;
                    paths::current_manifest(
                        origin.manifest_path(),
                        &snapshot.receipt.manifest_hash,
                        &snapshot.receipt.manifest,
                    )?;
                    let mut store = VerificationStore::open(&file)?;
                    store.execute_handoff_checked(
                        &format!("ui-{:032x}", u128::from_le_bytes(bytes)),
                        &current,
                        &command,
                        Some(&pin),
                    )?;
                    store
                } else {
                    VerificationStore::open_read_only(&file)?
                };
                Ok(Outcome::Exchange(path, store.exchange(&snapshot)?))
            });
        }
    }
    pub(super) fn exchanged(&mut self, path: String, history: Exchange) {
        if self.desk.scope.as_ref().is_some_and(|scope| {
            scope.db == path
                && self.checks.path.trim() == path
                && scope.epoch == self.checks.database_epoch()
                && self.workspace.as_ref().is_some_and(|w| {
                    scope.lab == w.manifest.lab_id && scope.solution == w.manifest.solution_id
                })
        }) {
            self.inbox = Default::default();
            self.desk.history = Some(Arc::new(history));
        }
    }
}

fn proposal(
    ui: &mut Ui,
    l: Lang,
    w: &Arc<SolutionView>,
    inputs: &mut ExchangeInputs<'_>,
    draft: &mut Draft,
) -> Option<HandoffAction> {
    field(ui, l.t("Purpose", "Cel"), &mut draft.purpose);
    ui.label(l.t("Destination study", "Badanie docelowe"));
    ui.horizontal_wrapped(|ui| {
        for n in &w.manifest.nodes {
            if n.kind == Kind::Research {
                reveal_focus(ui.selectable_value(
                    &mut draft.recipient,
                    n.id.clone(),
                    format!("{} · {}", n.name, n.id),
                ));
            }
        }
    });
    let destination = w
        .manifest
        .nodes
        .iter()
        .find(|node| node.kind == Kind::Research && node.id == draft.recipient);
    let mut next = None;
    let accepted = inputs.tasks.accepted();
    let range = widgets::page_with_labels(
        ui,
        "handoff-candidates",
        accepted.len(),
        l.t("Previous candidates", "Poprzedni kandydaci"),
        l.t("Next candidates", "Następni kandydaci"),
    );
    for &index in &accepted[range] {
        let t = &inputs.tasks.all()[index];
        let Some(a) = t.attempts.last() else { continue };
        let exp = t.target.experiment();
        let (source, identity, label) = if let Some(e) = exp {
            (
                Some(e.selection.node.as_str()),
                e.selection.identity.as_str(),
                l.t("Draft experiment handoff", "Utwórz propozycję eksperymentu"),
            )
        } else {
            (
                w.view
                    .documents
                    .get(t.target.document())
                    .map(|doc| doc.node.as_str()),
                t.target.document(),
                l.t("Draft handoff", "Utwórz propozycję"),
            )
        };
        let current = inputs.matches.exact(w, &t.target);
        let ready = current
            && !inputs.actor.is_empty()
            && !draft.purpose.trim().is_empty()
            && source.is_some_and(|source| destination.is_some_and(|node| node.id != source));
        ui.label(format!(
            "{} · {} → {}",
            identity,
            t.target.sample(),
            destination.map_or("—", |node| node.id.as_str())
        ));
        if !current {
            ui.weak(l.t(
                "Frozen inputs differ from this view",
                "Utrwalone dane różnią się od tego widoku",
            ));
        }
        if reveal_focus(ui.add_enabled(ready, egui::Button::new(format!("{} · {}", label, t.id))))
            .clicked()
        {
            next = Some(if exp.is_some() {
                HandoffAction::ProposeExperiment {
                    task: t.id.clone(),
                    attempt: a.id.clone(),
                    recipient: study(w, &draft.recipient).ok()?,
                    purpose: draft.purpose.trim().into(),
                    author: inputs.actor.into(),
                }
            } else {
                HandoffAction::Propose {
                    task: t.id.clone(),
                    attempt: a.id.clone(),
                    recipient: draft.recipient.clone(),
                    purpose: draft.purpose.trim().into(),
                    author: inputs.actor.into(),
                    forward_from: None,
                }
            });
        }
    }
    next
}

fn review(
    ui: &mut Ui,
    l: Lang,
    h: &Handoff,
    actor: &str,
    reason: &mut String,
    active: bool,
    exact_recipient: bool,
) -> Option<HandoffAction> {
    ui.separator();
    ui.strong(format!("{} → {}", h.sender.key, h.recipient.key));
    identifier(ui, l.t("Manifest", "Opis"), &h.recipient.revision);
    ui.label(&h.purpose);
    let p = &h.payload;
    if let Some(e) = p.experiment() {
        let comparison = match e.comparison {
            ExperimentComparison::Absolute => l.t("Absolute value", "Wartość bezwzględna"),
            ExperimentComparison::Upper => l.t("Upper limit", "Górna granica"),
        };
        ui.strong(&e.selection.identity);
        ui.label(format!(
            "{} · {} · {} · {} {}",
            e.selection.view,
            e.selection.method.id(),
            comparison,
            e.coverage.samples,
            l.t("samples", "próbek")
        ));
    }
    ui.label(format!(
        "{} · {} {} · {} {} · {:?}",
        p.sample,
        p.value,
        p.unit,
        l.t("threshold", "próg"),
        p.threshold,
        p.result
    ));
    identifier(ui, l.t("Inputs", "Wejścia"), &p.input_hash);
    let payload = ui.collapsing(l.t("Exact payload", "Dokładna treść"), |ui| {
        if let Ok(raw) = serde_json::to_string_pretty(p) {
            ui.monospace(raw);
        }
    });
    reveal_focus(payload.header_response);
    let mut action = None;
    let handoff = h.id.clone();
    let operator_present = !actor.is_empty();
    let undelivered = operator_present
        && exact_recipient
        && active
        && h.withdrawal.is_none()
        && h.delivery.is_none();
    ui.horizontal_wrapped(|ui| {
        if reveal_focus(ui.add_enabled(
            undelivered && h.approval.is_none(),
            egui::Button::new(l.t("Approve this handoff", "Zatwierdź przekazanie")),
        ))
        .clicked()
        {
            action = Some(HandoffAction::Approve {
                handoff: handoff.clone(),
                reviewer: actor.into(),
            });
        }
        if reveal_focus(ui.add_enabled(
            undelivered && h.approval.is_some(),
            egui::Button::new(l.t("Deliver locally", "Przekaż lokalnie")),
        ))
        .clicked()
        {
            action = h.approval.as_ref().map(|approval| HandoffAction::Deliver {
                handoff: handoff.clone(),
                approval: approval.id.clone(),
                actor: actor.into(),
            });
        }
    });
    ui.add_enabled_ui(h.withdrawal.is_none(), |ui| {
        field(
            ui,
            l.t(
                "Reason for response or withdrawal",
                "Powód odpowiedzi lub wycofania",
            ),
            reason,
        );
    });
    let reason = reason.trim();
    let can_withdraw = operator_present && h.withdrawal.is_none() && !reason.is_empty();
    let can_respond =
        can_withdraw && exact_recipient && h.delivery.is_some() && h.response.is_none();
    ui.horizontal_wrapped(|ui| {
        for (label, decision) in [
            (
                l.t("Request verification", "Poproś o weryfikację"),
                RecipientDecision::RequestVerification,
            ),
            (l.t("Defer", "Odłóż"), RecipientDecision::Defer),
            (l.t("Dismiss", "Odrzuć"), RecipientDecision::Dismiss),
        ] {
            if reveal_focus(ui.add_enabled(can_respond, egui::Button::new(label))).clicked() {
                action = Some(HandoffAction::Respond {
                    handoff: handoff.clone(),
                    recipient: h.recipient.clone(),
                    decision,
                    actor: actor.into(),
                    reason: reason.into(),
                });
            }
        }
        if reveal_focus(ui.add_enabled(
            can_withdraw,
            egui::Button::new(l.t("Withdraw handoff", "Wycofaj przekazanie")),
        ))
        .clicked()
        {
            action = Some(HandoffAction::Withdraw {
                handoff,
                actor: actor.into(),
                reason: reason.into(),
            });
        }
    });
    status(ui, l, h, active, exact_recipient);
    action
}

fn status(ui: &mut Ui, l: Lang, h: &Handoff, active: bool, exact_recipient: bool) {
    ui.horizontal_wrapped(|ui| {
        if let Some(approval) = &h.approval {
            ui.label(format!(
                "{} · {}",
                l.t("Approved by", "Zatwierdzenie"),
                approval.reviewer
            ));
        } else {
            ui.weak(l.t("Awaiting approval", "Oczekuje na zatwierdzenie"));
        }
        if let Some(delivery) = &h.delivery {
            ui.strong(format!(
                "{} · {}",
                l.t("Delivered locally", "Przekazano lokalnie"),
                delivery.actor
            ));
        } else {
            ui.weak(l.t("Delivery pending", "Oczekuje na przekazanie"));
        }
    });
    if let Some(response) = &h.response {
        let decision = match response.decision {
            RecipientDecision::RequestVerification => {
                l.t("Verification requested", "Poproszono o weryfikację")
            }
            RecipientDecision::Defer => l.t("Deferred", "Odłożono"),
            RecipientDecision::Dismiss => l.t("Dismissed", "Odrzucono"),
        };
        ui.label(format!(
            "{decision} · {} · {}",
            response.actor, response.reason
        ));
    }
    if let Some(withdrawal) = &h.withdrawal {
        ui.label(format!(
            "{} · {} · {}",
            l.t("Withdrawn", "Wycofano"),
            withdrawal.actor,
            withdrawal.reason
        ));
    }
    if !active && h.delivery.is_none() {
        ui.weak(l.t("Inactive policy", "Nieaktywne zasady"));
    }
    if !exact_recipient {
        ui.weak(l.t(
            "Recipient revision unavailable",
            "Wersja odbiorcy niedostępna",
        ));
    }
}
