use super::{
    data::{cells, short},
    Change, Declared, Line,
};
use crate::solution::board::{
    claim_compare as versions, review_queue::affected, workbench::ClaimKey, *,
};
use pulse::{
    rules::Method,
    solution::{
        experiment::Experiment,
        staleness::{FileRole, InputChange, InputRef, Recomputed, Staleness},
    },
    verification::{CheckResult, FrozenExperiment, Observation, Task},
};

fn answer(l: Lang, observation: &Observation) -> String {
    format!(
        "{}, {} {} ({})",
        super::measure(l, observation),
        l.t("limit", "granica"),
        figures::observed(observation).1,
        against(l, observation)
    )
}

fn against(l: Lang, observation: &Observation) -> &'static str {
    match observation.result {
        CheckResult::AboveThreshold => l.t("over the limit", "ponad granicą"),
        CheckResult::AtOrBelowThreshold => {
            l.t("within the limit at this point", "w granicy w tym punkcie")
        }
        CheckResult::Unavailable => l.t("cannot be calculated", "nie da się policzyć"),
    }
}

fn file_word(l: Lang, role: FileRole) -> &'static str {
    match role {
        FileRole::ClaimDocument => l.t("record that states it", "zapis, który to stwierdza"),
        FileRole::Measurement => l.t("measurement file", "plik pomiarów"),
        FileRole::RuleManifest => l.t("rule file", "plik reguły"),
        FileRole::Dataset => l.t("data file", "plik danych"),
    }
}

fn line(change: Change, text: String) -> Line {
    Line {
        change,
        text,
        detail: None,
        exact: None,
        aside: false,
    }
}

fn aside(change: Change, text: String) -> Line {
    Line {
        aside: true,
        ..line(change, text)
    }
}

fn input_lines(
    lines: &mut Vec<Line>,
    staleness: Option<&Staleness>,
    task: &str,
    attempt: &str,
    l: Lang,
) {
    let Some(staleness) = staleness else {
        lines.push(line(
            Change::Unknown,
            l.t(
                "Whether the files changed since the check is not known here.",
                "Nie wiadomo tutaj, czy pliki zmieniły się od sprawdzenia.",
            )
            .into(),
        ));
        return;
    };
    let found = affected(staleness, task, attempt);
    let Some(found) = found else {
        lines.push(aside(
            Change::Unchanged,
            l.t(
                "The files this check read are the same now.",
                "Pliki, które czytało to sprawdzenie, są teraz takie same.",
            )
            .into(),
        ));
        return;
    };
    for state in &found.inputs {
        match (&state.input, &state.change) {
            (_, InputChange::SameBytes { .. }) => {}
            (InputRef::SolutionManifest, _) => lines.push(line(
                Change::Added,
                l.t(
                    "The lab's description file was edited since. That alone does not change the data.",
                    "Plik opisu laboratorium został od tego czasu zmieniony. To samo nie zmienia danych.",
                )
                .into(),
            )),
            (InputRef::File { role, path, .. }, change) => {
                let name = format!("{} {}", file_word(l, *role), short(path));
                let (change_kind, text, detail) = match change {
                    InputChange::Changed { before, after } => (
                        Change::Added,
                        format!("{name}: {}", l.t("changed since the check", "zmieniony od sprawdzenia")),
                        format!(
                            "{path}\n{}\n{}",
                            before.hash.as_deref().unwrap_or("—"),
                            after.hash.as_deref().unwrap_or("—")
                        ),
                    ),
                    InputChange::Missing { .. } => (
                        Change::Removed,
                        format!("{name}: {}", l.t("is not there any more", "już go tam nie ma")),
                        path.clone(),
                    ),
                    _ => (
                        Change::Unknown,
                        format!(
                            "{name}: {}",
                            l.t("cannot be compared with what was checked", "nie da się porównać z tym, co sprawdzono")
                        ),
                        path.clone(),
                    ),
                };
                lines.push(Line {
                    change: change_kind,
                    text,
                    detail: Some(detail),
                    exact: None,
                    aside: false,
                });
            }
            (InputRef::Endpoint { .. }, _) => {}
        }
    }
    match &found.recomputed {
        Recomputed::Computed { observation } => {
            let same = found.recorded.observation().is_some_and(|recorded| {
                recorded.value == observation.value
                    && recorded.threshold == observation.threshold
                    && recorded.result == observation.result
                    && recorded.unit == observation.unit
            });
            if same {
                lines.push(aside(
                    Change::Unchanged,
                    l.t(
                        "Calculated again from the current files: the same answer for this point.",
                        "Przeliczone z bieżących plików: ta sama odpowiedź dla tego punktu.",
                    )
                    .into(),
                ));
            } else {
                if let Some(recorded) = found.recorded.observation() {
                    lines.push(line(
                        Change::Removed,
                        format!(
                            "{} — {}",
                            l.t("When checked", "Przy sprawdzeniu"),
                            answer(l, recorded)
                        ),
                    ));
                }
                lines.push(line(
                    Change::Added,
                    format!(
                        "{} — {}",
                        l.t("Calculated now", "Policzone teraz"),
                        answer(l, observation)
                    ),
                ));
            }
        }
        Recomputed::Unavailable { reason } => lines.push(Line {
            change: Change::Removed,
            text: l
                .t(
                    "It cannot be calculated from the current files.",
                    "Z bieżących plików nie da się tego policzyć.",
                )
                .into(),
            detail: Some(reason.clone()),
            exact: None,
            aside: false,
        }),
        Recomputed::NotComputed => {}
    }
}

/// The claim as it was checked, what differs since, and the results written down for it.
#[allow(clippy::too_many_arguments)]
pub(super) fn claim_lines(
    frozen: Option<&FrozenExperiment>,
    experiment: Option<&Experiment>,
    claim: Option<&ClaimKey>,
    sample: &str,
    (w, tasks): (&SolutionView, &[Task]),
    staleness: Option<&Staleness>,
    (task, attempt): (&str, &str),
    l: Lang,
) -> (Vec<Line>, Vec<Declared>) {
    let mut changes = Vec::new();
    let mut declared = Vec::new();
    if let Some(frozen) = frozen {
        let pin = &frozen.selection.claim;
        let now = experiment.map(|e| (&e.evaluation.claim, e));
        match now {
            Some((current, _))
                if current.revision == pin.revision && current.text == frozen.claim_text =>
            {
                changes.push(line(
                    Change::Unchanged,
                    format!(
                        "{} {}, {} {}: “{}”",
                        l.t("Claim", "Teza"),
                        pin.alias,
                        l.t("version", "wersja"),
                        pin.revision,
                        frozen.claim_text
                    ),
                ));
            }
            None => changes.push(line(
                Change::Unknown,
                format!(
                    "{} {} {}: “{}”. {}",
                    l.t("When checked", "Przy sprawdzeniu"),
                    l.t("version", "wersja"),
                    pin.revision,
                    frozen.claim_text,
                    l.t(
                        "The study of this check is not loaded now, so the claim cannot be compared.",
                        "Badanie tego sprawdzenia nie jest teraz wczytane, więc nie można porównać tezy."
                    )
                ),
            )),
            _ => {
                changes.push(line(
                    Change::Removed,
                    format!(
                        "{} — {} {}: “{}”",
                        l.t("When checked", "Przy sprawdzeniu"),
                        l.t("version", "wersja"),
                        pin.revision,
                        frozen.claim_text
                    ),
                ));
                if let Some((current, _)) = now {
                    changes.push(line(
                        Change::Added,
                        format!(
                            "{} — {} {}: “{}”",
                            l.t("Now", "Teraz"),
                            l.t("version", "wersja"),
                            current.revision,
                            current.text
                        ),
                    ));
                }
            }
        }
    }
    input_lines(&mut changes, staleness, task, attempt, l);
    if let Some((experiment, record, claim_key)) = experiment
        .zip(claim)
        .and_then(|(e, key)| Some((e, versions::declared(e)?, key)))
    {
        let added: Vec<_> = versions::compare(w, Some(tasks), claim_key)
            .map(|comparison| comparison.added.into_iter().map(|r| r.finding).collect())
            .unwrap_or_default();
        for relation in versions::results_of(record, experiment.evaluation.claim.revision) {
            let run = record
                .runs
                .iter()
                .find(|run| run.finding == relation.finding);
            let role = versions::role_word(l, &relation.role);
            if run.is_some_and(|run| run.sample.as_deref() == Some(sample)) {
                changes.push(line(
                    match added.contains(&relation.finding) {
                        true => Change::Added,
                        false => Change::Unchanged,
                    },
                    format!(
                        "{} {} · {role} · “{}” ({})",
                        l.t("Result", "Wynik"),
                        relation.finding,
                        relation.qualification,
                        l.t("described in the history file", "opisane w pliku historii")
                    ),
                ));
            }
            let place = run.map_or_else(String::new, |run| {
                format!(
                    " · {} {} · {} {}",
                    l.t("run", "przebieg"),
                    run.id,
                    l.t("view", "widok"),
                    run.view
                )
            });
            declared.push(Declared {
                text: format!("“{}”{place}", relation.qualification),
                role: relation.role,
                finding: relation.finding,
            });
        }
    }
    if let Some(frozen) = frozen {
        let difference = match frozen.selection.method {
            Method::ExpV1 => l.t("recalculated by PULSE", "przeliczone przez PULSE"),
            Method::BudgetV1 => l.t("compared by PULSE", "porównane przez PULSE"),
        };
        let (short, exact) = cells(l, frozen.input());
        let said = |values: String| {
            format!(
                "{} {sample}: {values} ({difference})",
                l.t("Point", "Punkt")
            )
        };
        changes.push(Line {
            exact: Some(said(exact)),
            ..line(Change::Checked, said(short))
        });
    }
    // What disagrees is what the person is here to judge.
    declared.sort_by_key(|result| result.role != "challenges");
    (changes, declared)
}
