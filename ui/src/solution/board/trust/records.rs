//! The questions that other records answer: the history, other results, assessments and the
//! comparison of saved checks with what is open.
use super::super::{decisions, independence};
use super::*;
use pulse::{
    solution::{
        experiment::{history::HistoryProjection, Experiment},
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
    let mut value = match first.and_then(|at| Some((&steps[at], steps.get(at.checked_sub(1)?)?))) {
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
        None => l
            .t(
                "The history lists no step before the first result.",
                "Historia nie podaje kroku przed pierwszym wynikiem.",
            )
            .into(),
    };
    let revision = exp.evaluation.claim.revision;
    let previous = versions::previous_revision(exp, &[]);
    let contested =
        previous.and_then(|previous| versions::contested_between(record, previous, revision));
    let mut state = State::Answered;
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

pub(super) fn separate(
    l: Lang,
    w: &SolutionView,
    staleness: Option<&Staleness>,
    subject: &Subject,
    read: &Read<'_>,
) -> Answer {
    let runs = versions::declared(read.exp)
        .into_iter()
        .flat_map(|record| &record.runs);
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
                        "No other result uses this data file",
                        "Żaden inny wynik nie korzysta z tego pliku",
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
            let users: Vec<_> = runs
                .filter(|run| {
                    read.exp
                        .evaluation
                        .views
                        .get(&run.view)
                        .is_some_and(|view| view.ids.contains(sample))
                })
                .map(|run| run.finding.as_str())
                .collect();
            if users.is_empty() {
                (
                    State::NotRecorded,
                    l.t(
                        "No result uses this point",
                        "Żaden wynik nie używa tego punktu",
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
            let runs: Vec<_> = runs.collect();
            let names: Vec<_> = runs.iter().map(|run| run.id.as_str()).collect();
            match names.len() {
                0 => (
                    State::NotRecorded,
                    l.t("No run is written down", "Nie zapisano przebiegu")
                        .to_string(),
                ),
                1 => (
                    State::NotRecorded,
                    format!(
                        "{} {}",
                        l.t("One run only:", "Tylko jeden przebieg:"),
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
    if let Some(HistoryProjection::Unavailable { reason }) = &read.exp.history {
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
