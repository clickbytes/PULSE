//! The questions that other records answer: the history, other results, assessments and the
//! comparison of saved checks with what is open.
use super::super::{decisions, independence};
use super::*;
use pulse::{
    solution::{
        experiment::{
            history::{AuthoredRun, HistoryProjection},
            Experiment,
        },
        staleness::{FileRole, Freshness, InputRef, Staleness},
    },
    verification::Task,
};

pub(super) fn decided(l: Lang, exp: &Experiment) -> Answer {
    let Some(record) = versions::declared(exp) else {
        return Answer::new(
            Question::Decided,
            State::NotRecorded,
            l.t(
                "The order of decisions and results is not written down.",
                "Kolejności decyzji i wyników nie zapisano.",
            ),
        );
    };
    let steps = &record.milestones;
    let first = steps
        .iter()
        .position(|step| matches!(step.status.as_str(), "Supported" | "Contested"));
    let before = first.and_then(|at| Some((&steps[at], steps.get(at.checked_sub(1)?)?)));
    let mut value = match before {
        Some((result, before)) => format!(
            "{} {}, {} {}: “{}”",
            l.t(
                "Before the first result step",
                "Przed pierwszym krokiem z wynikiem"
            ),
            result.id,
            l.t("the history lists", "historia podaje"),
            before.id,
            before.text
        ),
        None if first.is_some() => l
            .t(
                "The history lists no step before the first result, so what was decided before it is not written down.",
                "Historia nie podaje kroku przed pierwszym wynikiem, więc nie zapisano, co ustalono wcześniej.",
            )
            .into(),
        None => l
            .t(
                "The history lists no result step, so what was decided before the results is not written down.",
                "Historia nie podaje kroku z wynikiem, więc nie zapisano, co ustalono przed wynikami.",
            )
            .into(),
    };
    let revision = exp.evaluation.claim.revision;
    let previous = versions::previous_revision(exp, &[]);
    let contested =
        previous.and_then(|previous| versions::contested_between(record, previous, revision));
    // Some step stands before the results; it counts only if the records say that a step up to
    // there wrote the claim down precisely or set where a revision of it applies.
    let set_before = first.is_some_and(|at| {
        steps[..at].iter().any(|step| {
            step.status == "Formalized"
                || record
                    .revision_history
                    .iter()
                    .any(|entry| entry.from == step.id)
        })
    });
    if before.is_some() && !set_before {
        value.push_str(l.t(
            " No step before it is written as setting the rule or the range.",
            " Żaden wcześniejszy krok nie jest zapisany jako ustalający regułę lub zakres.",
        ));
    }
    let mut state = if set_before {
        State::Answered
    } else {
        State::NotRecorded
    };
    if let Some(since) = previous.and_then(|_| versions::since(record, revision)) {
        value = format!(
            "{value} · {} {}",
            l.t("the claim was rewritten at step", "tezę przepisano w kroku"),
            since.id
        );
        if let Some(contested) = contested {
            state = State::Look;
            value = format!(
                "{value}, {} {}",
                l.t("after the challenged step", "po podważającym kroku"),
                contested.id
            );
        }
    }
    value = format!(
        "{value} · {}",
        l.t(
            "order as the history file lists it",
            "kolejność według pliku historii"
        )
    );
    let mut result = Answer::new(Question::Decided, state, value);
    result.opens = Some((
        l.t("Show the history", "Pokaż historię").into(),
        Page::Workspace(PageKind::History, versions::location(exp)),
    ));
    result
}

/// The name of a run or result, with its experiment when that is another one.
fn named(here: &Experiment, other: &Experiment, name: &str) -> String {
    if other.id == here.id {
        name.into()
    } else {
        format!("{name} ({})", other.id)
    }
}

/// Runs that the history files in what was read list for the data file of this experiment.
fn runs_on_file<'a>(
    w: &'a SolutionView,
    exp: &Experiment,
) -> Vec<(&'a Experiment, &'a AuthoredRun)> {
    w.manifest
        .experiments
        .iter()
        .filter_map(|reference| w.view.experiments.get(&reference.id))
        .filter(|other| other.evaluation.dataset.sha256 == exp.evaluation.dataset.sha256)
        .flat_map(|other| {
            versions::declared(other)
                .into_iter()
                .flat_map(move |record| record.runs.iter().map(move |run| (other, run)))
        })
        .collect()
}

pub(super) fn separate(
    l: Lang,
    w: &SolutionView,
    staleness: Option<&Staleness>,
    subject: &Subject,
    read: &Read<'_>,
) -> Answer {
    let unwritten = l.t(
        "other separate data is not written down",
        "innych osobnych danych nie zapisano",
    );
    let mut opens = None;
    let (state, found) = match subject {
        Subject::Finding(key, finding) => {
            let others = independence::compare(w, staleness, key, finding)
                .map(|compared| compared.others)
                .unwrap_or_default();
            opens = others.first().map(|other| {
                let label = format!("{} {}", l.t("Compare with", "Porównaj z"), other.finding);
                (label, other.page.clone())
            });
            if others.is_empty() {
                (
                    State::NotRecorded,
                    l.t(
                        "No other result written in a history file uses this data file",
                        "Żaden inny wynik zapisany w pliku historii nie korzysta z tego pliku",
                    )
                    .to_string(),
                )
            } else {
                let found: Vec<_> = others
                    .iter()
                    .map(|other| {
                        format!(
                            "{} {}: {} {}",
                            l.t("same data as result", "te same dane co wynik"),
                            other.finding,
                            l.t("shared points", "wspólne punkty"),
                            other.shared
                        )
                    })
                    .collect();
                (State::Look, found.join(" · "))
            }
        }
        Subject::Point { sample, .. } => {
            let users: Vec<_> = runs_on_file(w, read.exp)
                .into_iter()
                .filter(|(other, run)| {
                    other
                        .evaluation
                        .views
                        .get(&run.view)
                        .is_some_and(|view| view.ids.contains(sample))
                })
                .map(|(other, run)| named(read.exp, other, &run.finding))
                .collect();
            if users.is_empty() {
                (
                    State::NotRecorded,
                    l.t(
                        "No result written in a history file uses this point",
                        "Żaden wynik zapisany w pliku historii nie używa tego punktu",
                    )
                    .to_string(),
                )
            } else {
                (
                    State::Look,
                    format!(
                        "{} {} · {}",
                        l.t(
                            "Results that use this point:",
                            "Wyniki używające tego punktu:"
                        ),
                        users.join(", "),
                        l.t("all from one data file", "wszystkie z jednego pliku danych")
                    ),
                )
            }
        }
        Subject::View { .. } | Subject::Dataset(_) | Subject::Claim(_) => {
            let names: Vec<_> = runs_on_file(w, read.exp)
                .into_iter()
                .map(|(other, run)| named(read.exp, other, &run.id))
                .collect();
            match names.len() {
                0 => (
                    State::NotRecorded,
                    l.t(
                        "No run on this data file is written in a history file",
                        "W plikach historii nie zapisano przebiegu na tym pliku danych",
                    )
                    .to_string(),
                ),
                1 => (
                    State::NotRecorded,
                    format!(
                        "{} {}",
                        l.t(
                            "Only one run is written in a history file:",
                            "W plikach historii jest tylko jeden przebieg:"
                        ),
                        names[0]
                    ),
                ),
                _ => (
                    State::Look,
                    format!(
                        "{} {}",
                        l.t(
                            "One data file is behind these runs, so they share it:",
                            "Za tymi przebiegami stoi jeden plik danych:"
                        ),
                        names.join(", ")
                    ),
                ),
            }
        }
    };
    let mut result = Answer::new(Question::Separate, state, format!("{found} · {unwritten}"));
    result.opens = opens;
    result
}

/// Local checks of this claim on any of the points asked about.
fn local<'t>(w: &SolutionView, tasks: &'t [Task], read: &Read<'_>) -> Vec<&'t Task> {
    versions::checks(w, read.exp, tasks)
        .into_iter()
        .filter(|task| read.points.contains(&task.target.sample()))
        .collect()
}

pub(super) fn judged(l: Lang, w: &SolutionView, tasks: Option<&[Task]>, read: &Read<'_>) -> Answer {
    let Some(tasks) = tasks else {
        return Answer::new(
            Question::JudgedBy,
            State::NotRecorded,
            l.t(
                "No local check database is open, so no assessment is read.",
                "Nie otwarto lokalnej bazy sprawdzeń, więc nie odczytano ocen.",
            ),
        );
    };
    let revision = read.exp.evaluation.claim.revision;
    let judged: Vec<_> = local(w, tasks, read)
        .into_iter()
        .filter(|task| {
            task.target
                .experiment()
                .is_some_and(|frozen| frozen.selection.claim.revision == revision)
        })
        .flat_map(|task| {
            task.attempts.iter().filter_map(|attempt| {
                let assessment = attempt.assessment.as_ref()?;
                Some(format!(
                    "{}: {} · {} {}",
                    assessment.reviewer,
                    decisions::decision_word(l, assessment.decision),
                    l.t("point", "punkt"),
                    task.target.sample()
                ))
            })
        })
        .collect();
    if judged.is_empty() {
        Answer::new(
            Question::JudgedBy,
            State::NotRecorded,
            l.t(
                "Nobody's assessment of these points is written down.",
                "Nie zapisano niczyjej oceny tych punktów.",
            ),
        )
    } else {
        let more = judged.len().saturating_sub(3);
        let mut value = judged.into_iter().take(3).collect::<Vec<_>>().join("; ");
        if more > 0 {
            value = format!("{value} · {} {more}", l.t("more:", "więcej:"));
        }
        Answer::new(Question::JudgedBy, State::Answered, value)
    }
}

fn changed_input(l: Lang, input: &InputRef, freshness: Freshness) -> String {
    let what = match input {
        InputRef::File { role, .. } => match role {
            FileRole::Dataset => l.t("the data file", "plik danych"),
            FileRole::RuleManifest => l.t("the rule file", "plik reguły"),
            FileRole::ClaimDocument => l.t("the claim document", "dokument tezy"),
            FileRole::Measurement => l.t("the measurement file", "plik pomiarów"),
        },
        InputRef::SolutionManifest => l.t("the lab description file", "plik opisu laboratorium"),
        InputRef::Endpoint { .. } => l.t("a linked record", "powiązany zapis"),
    };
    let how = match freshness {
        Freshness::Missing => l.t("is missing", "— brak"),
        Freshness::Changed => l.t("changed", "— zmiana"),
        Freshness::Unknown => l.t("cannot be compared", "— nie da się porównać"),
        Freshness::SameBytes => l.t("is the same", "— bez zmian"),
    };
    format!("{what} {how}")
}

pub(super) fn current(
    l: Lang,
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    read: &Read<'_>,
) -> Answer {
    if let Some(HistoryProjection::Unavailable { reason, .. }) = &read.exp.history {
        return Answer::new(
            Question::Current,
            State::Look,
            format!(
                "{}: {reason}",
                l.t(
                    "The history file does not match these files",
                    "Plik historii nie pasuje do tych plików"
                )
            ),
        );
    }
    let fresh = l.t(
        "Calculated from the files as they were read",
        "Policzone z plików w odczytanej postaci",
    );
    let (Some(tasks), Some(staleness)) = (tasks, staleness) else {
        return Answer::new(
            Question::Current,
            State::Answered,
            format!(
                "{fresh} · {}",
                l.t(
                    "saved checks are not compared: no local check database is read",
                    "zapisanych sprawdzeń nie porównano: nie odczytano lokalnej bazy"
                )
            ),
        );
    };
    let differences: BTreeSet<String> = local(w, tasks, read)
        .into_iter()
        .flat_map(|task| staleness.for_task(&task.id))
        .flat_map(|affected| &affected.inputs)
        .filter(|state| state.change.freshness() > Freshness::SameBytes)
        .map(|state| changed_input(l, &state.input, state.change.freshness()))
        .collect();
    if differences.is_empty() {
        Answer::new(Question::Current, State::Answered, fresh)
    } else {
        Answer::new(
            Question::Current,
            State::Look,
            format!(
                "{fresh} · {}: {}",
                l.t(
                    "a local check was saved before this",
                    "lokalne sprawdzenie zapisano przed tą zmianą"
                ),
                differences.into_iter().collect::<Vec<_>>().join(", ")
            ),
        )
    }
}
