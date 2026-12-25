//! Saved checks of the claim whose inputs are no longer as recorded.
use super::{
    super::{
        claim_compare::link,
        decisions::{decision_word, observation_line},
        todo,
    },
    *,
};
use crate::solution::look::{self, Ink};
use pulse::solution::staleness::{Absent, FileRole, InputChange, InputRef};

fn input_name(l: Lang, input: &InputRef) -> String {
    match input {
        InputRef::File {
            role,
            repository,
            path,
        } => {
            let role = match role {
                FileRole::ClaimDocument => l.t("Claim record", "Zapis tezy"),
                FileRole::Measurement => l.t("Measurement file", "Plik pomiarów"),
                FileRole::RuleManifest => l.t("Rule file", "Plik reguły"),
                FileRole::Dataset => l.t("Data file", "Plik danych"),
            };
            format!("{role} {repository}/{path}")
        }
        InputRef::SolutionManifest => l.t("Solution description", "Opis rozwiązania").into(),
        InputRef::Endpoint { endpoint, .. } => {
            format!("{} {}", l.t("Record", "Zapis"), endpoint.key)
        }
    }
}

fn change_text(l: Lang, change: &InputChange) -> String {
    match change {
        InputChange::Changed { .. } => l.t("changed", "zmiana").into(),
        InputChange::Missing { absent, .. } => match absent {
            Absent::RepositoryUnavailable { reason } => format!(
                "{}: {reason}",
                l.t("folder cannot be read", "nie można odczytać folderu")
            ),
            Absent::FileAbsent => l.t("the file is gone", "pliku nie ma").into(),
            Absent::StudyAbsent => l
                .t(
                    "the project is no longer in the solution",
                    "projektu nie ma już w rozwiązaniu",
                )
                .into(),
        },
        InputChange::SameBytes { .. } => l
            .t(
                "same content, saved as another version",
                "ta sama treść, zapisana jako inna wersja",
            )
            .into(),
        InputChange::Unknown { .. } => l
            .t(
                "cannot tell whether it changed",
                "nie wiadomo, czy się zmieniło",
            )
            .into(),
    }
}

fn heading(l: Lang, row: &Stale) -> &'static str {
    let description_only = row
        .inputs
        .iter()
        .all(|state| state.input == InputRef::SolutionManifest);
    match row.freshness {
        Freshness::Changed if description_only => l.t(
            "Saved before the solution description changed",
            "Zapisane przed zmianą opisu rozwiązania",
        ),
        Freshness::Changed => l.t(
            "Out of date: an input changed",
            "Nieaktualne: zmieniło się wejście",
        ),
        Freshness::Missing => l.t(
            "May be affected: an input is missing",
            "Możliwy wpływ: brakuje wejścia",
        ),
        Freshness::SameBytes => l.t(
            "Same content, another version",
            "Ta sama treść, inna wersja",
        ),
        Freshness::Unknown => l.t(
            "Cannot tell whether it still holds",
            "Nie wiadomo, czy nadal obowiązuje",
        ),
    }
}

pub(super) fn inputs(b: &mut Board<'_>, ui: &mut Ui, impact: &Impact) {
    let l = b.l;
    let (checks, stale) = match &impact.inputs {
        Inputs::NotRead => {
            ui.weak(l.t(
                "No local check database is open, so changes to checked inputs cannot be shown.",
                "Nie otwarto lokalnej bazy sprawdzeń, więc zmian sprawdzonych wejść nie widać.",
            ));
            return;
        }
        Inputs::NoChecks => {
            ui.weak(l.t(
                "No check of this claim is saved, so there is nothing to compare inputs with.",
                "Nie zapisano sprawdzenia tej tezy, więc nie ma z czym porównać wejść.",
            ));
            return;
        }
        Inputs::Compared { checks, stale } => (*checks, stale),
    };
    if stale.is_empty() {
        ui.label(format!(
            "{}: {checks}. {}",
            l.t(
                "Saved checks of this claim that use the same inputs as now",
                "Zapisane sprawdzenia tej tezy z tymi samymi wejściami co teraz"
            ),
            l.t(
                "This says nothing about points that were not checked.",
                "To nic nie mówi o punktach, których nie sprawdzono."
            )
        ));
        return;
    }
    let tasks = b.tasks.map_or(&[][..], |tasks| tasks.all());
    let pages = widgets::page(ui, l, "claim-impact-stale", stale.len());
    for row in &stale[pages] {
        ui.push_id(&row.task, |ui| {
            look::pill(ui, heading(l, row), Ink::Amber);
            if let Some(task) = tasks.iter().find(|task| task.id == row.task) {
                let subject = todo::subject(l, b.w, &task.target);
                match subject.page {
                    Some(page) => link(b, ui, &subject.title, page),
                    None => {
                        ui.label(subject.title);
                    }
                }
            }
            answers(ui, l, row);
            look::hairline(ui);
        });
    }
    ui.weak(l.t(
        "Saved records are not changed. Journal reviews are about records, not this claim.",
        "Zapisane wpisy się nie zmieniają. Oceny z dziennika dotyczą zapisów, nie tej tezy.",
    ));
}

fn answers(ui: &mut Ui, l: Lang, row: &Stale) {
    for state in &row.inputs {
        ui.weak(format!(
            "{} · {}",
            input_name(l, &state.input),
            change_text(l, &state.change)
        ));
    }
    match &row.recorded {
        Some(observation) => ui.label(format!(
            "{}: {}",
            l.t("Saved answer", "Zapisana odpowiedź"),
            observation_line(l, observation)
        )),
        None => ui.weak(l.t("No answer was saved", "Nie zapisano odpowiedzi")),
    };
    match &row.recomputed {
        Recomputed::Computed { observation } => {
            ui.label(format!(
                "{}: {}",
                l.t("Answer now", "Odpowiedź teraz"),
                observation_line(l, observation)
            ));
        }
        Recomputed::Unavailable { reason } => {
            ui.weak(format!(
                "{}: {reason}",
                l.t("Cannot be calculated now", "Teraz nie da się policzyć")
            ));
        }
        Recomputed::NotComputed => {}
    }
    if let Some(differs) = row.differs {
        ui.label(if differs {
            l.t("The answer differs.", "Odpowiedź jest inna.")
        } else {
            l.t("The answer is the same.", "Odpowiedź jest taka sama.")
        });
    }
    for rest in &row.rests {
        ui.weak(match rest {
            Rest::Finding(id) => {
                format!("{} {id}", l.t("Proposed finding", "Proponowane ustalenie"))
            }
            Rest::Assessment { reviewer, decision } => format!(
                "{} · {} · {reviewer}",
                l.t("Assessment", "Ocena"),
                decision_word(l, *decision)
            ),
        });
    }
}
