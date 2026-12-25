use super::super::decisions::{
    decision_word, endpoint_project, journal, journal_loaded, no_journal,
    role_word as journal_role, utc,
};
use super::super::page_sections::section;
use super::super::todo::check_place;
use super::*;
use crate::solution::look;
use pulse::solution::relations::EntityKind;

pub(super) fn judgements(b: &mut Board<'_>, ui: &mut Ui, experiment: &Experiment) {
    let (l, w, graph) = (b.l, b.w, b.graph);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let title = l.t(
        "Judgements, not placed on the steps",
        "Oceny poza osią etapów",
    );
    section(ui, title, crate::icons::Icon::Decisions);
    look::card(ui, None, title, None, |ui| {
        ui.weak(l.t(
            "Nothing written down links a judgement to a history step, so none counts in the state at a step.",
            "Nic zapisanego nie łączy oceny z etapem historii, więc ocen nie wlicza się do stanu na etapie.",
        ));
        match tasks {
            None => {
                ui.weak(l.t(
                    "No check database is open, so judgements of checks are not listed.",
                    "Nie otwarto bazy sprawdzeń, więc brakuje ocen sprawdzeń.",
                ));
            }
            Some(tasks) => {
                let rows = judged(w, experiment, tasks);
                if rows.is_empty() {
                    ui.weak(l.t(
                        "No judgement of a check of this claim is written down.",
                        "Nie zapisano oceny żadnego sprawdzenia tej tezy.",
                    ));
                }
                for row in &rows[widgets::page(ui, l, "history-judged", rows.len())] {
                    look::row::line(
                        ui,
                        |ui| {
                            ui.label(format!(
                                "{} · {} · {}: {}",
                                decision_word(l, row.decision),
                                versions::version(l, row.revision),
                                l.t("Reviewer", "Oceniający"),
                                row.reviewer
                            ));
                            ui.end_row();
                            ui.weak(&row.reason);
                            ui.end_row();
                            ui.weak(check_place(l, &row.task, &row.attempt));
                        },
                        |_| {},
                    );
                }
            }
        }
        let scope = w.manifest.scope(&experiment.node);
        let entries = versions::kept(
            ui.ctx(),
            versions::read_with_records(b),
            ("history-journal", &experiment.node),
            || {
                journal(graph)
                    .into_iter()
                    .filter(|(claim, _)| {
                        endpoint_project(w, claim).is_some_and(|node| scope.contains(&node))
                    })
                    .collect::<Vec<_>>()
            },
        );
        ui.strong(l.t(
            "Review journal, current assessments of written claims of this project",
            "Dziennik ocen, obecne oceny zapisanych tez tego projektu",
        ));
        if entries.is_empty() {
            ui.weak(nothing_listed(l, journal_loaded(w, graph)));
        }
        for (claim, entry) in &entries[widgets::page(ui, l, "history-journal", entries.len())] {
            let target = TreeTarget::Document(claim.key.clone());
            let name = if claim.kind == EntityKind::Document {
                explorer::title(l, w, &target)
            } else {
                claim.key.clone()
            };
            ui.push_id(&entry.id, |ui| {
                look::row::line(
                    ui,
                    |ui| {
                        ui.label(format!(
                            "{} · {} · {name}",
                            utc(entry.occurred_at),
                            journal_role(l, entry.role)
                        ));
                        ui.end_row();
                        ui.weak(format!(
                            "#{} · {}: {}",
                            entry.sequence,
                            l.t("Reviewer", "Oceniający"),
                            entry.reviewer
                        ));
                        if let Some(page) = explorer::open_page(w, &target) {
                            let open = l.t("Open source", "Otwórz źródło");
                            versions::link(b, ui, open, page);
                        }
                    },
                    |_| {},
                );
            });
        }
    });
}

/// What the journal part can say when it lists nothing: only current links are searched.
pub(super) fn nothing_listed(l: Lang, loaded: bool) -> &'static str {
    if loaded {
        l.t(
            "No current assessment of a written claim of this project is among the journal's links. Replaced and withdrawn entries are not searched.",
            "Wśród powiązań dziennika nie ma obecnej oceny zapisanej tezy tego projektu. Zastąpionych i wycofanych wpisów nie przeszukano.",
        )
    } else {
        no_journal(l)
    }
}
