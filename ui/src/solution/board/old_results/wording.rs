//! The sentences that say what changed and what the two answers are.
use super::super::decisions::{decision_word, observation_line, role_word};
use super::super::todo::check_place;
use super::*;
use pulse::solution::{
    staleness::{Absent, Unknown},
    timeline::ReviewChange,
};

pub(in crate::solution::board) fn again_words(l: Lang) -> (&'static str, &'static str) {
    (
        l.t(
            "Run the check again on the current data",
            "Sprawdź ponownie na bieżących danych",
        ),
        l.t(
            "Adds a new check of the current data to the list; it runs when you run it in Checks. The old result is kept.",
            "Dodaje do listy nowe sprawdzenie bieżących danych; policzy się, gdy je uruchomisz w Sprawdzeniach. Stary wynik zostaje.",
        ),
    )
}

pub(in crate::solution::board) fn headline(l: Lang, cause: Cause) -> &'static str {
    match cause {
        Cause::Missing => l.t(
            "Cannot be checked again: an input cannot be read",
            "Nie da się sprawdzić ponownie: nie można odczytać wejścia",
        ),
        Cause::Data => l.t(
            "Out of date: the data changed",
            "Nieaktualne: dane się zmieniły",
        ),
        Cause::Rules => l.t(
            "Out of date: the rule file changed",
            "Nieaktualne: zmienił się plik reguły",
        ),
        Cause::Claim => l.t(
            "Out of date: the claim document changed",
            "Nieaktualne: zmienił się dokument tezy",
        ),
        Cause::Basis => l.t(
            "Out of date: a record it rests on changed",
            "Nieaktualne: zmienił się rekord, na którym się opiera",
        ),
        Cause::Unknown => l.t(
            "Cannot tell whether it is out of date",
            "Nie wiadomo, czy to jest nieaktualne",
        ),
        Cause::Description => l.t(
            "Out of date: the project description file changed",
            "Nieaktualne: zmienił się plik opisu projektu",
        ),
    }
}

/// How a judgement row says what happened after it.
pub(in crate::solution::board) fn since(l: Lang, cause: Cause) -> &'static str {
    match cause {
        Cause::Missing => l.t(
            "an input of this judgement cannot be read any more",
            "nie można już odczytać wejścia tej oceny",
        ),
        Cause::Data => l.t(
            "the data changed after this judgement",
            "dane zmieniły się po tej ocenie",
        ),
        Cause::Rules => l.t(
            "the rule file changed after this judgement",
            "plik reguły zmienił się po tej ocenie",
        ),
        Cause::Claim => l.t(
            "the claim document changed after this judgement",
            "dokument tezy zmienił się po tej ocenie",
        ),
        Cause::Basis => l.t(
            "a record it rests on changed after this judgement",
            "po tej ocenie zmienił się rekord, na którym się opiera",
        ),
        Cause::Unknown => l.t(
            "it cannot be told whether its inputs changed",
            "nie wiadomo, czy jej dane wejściowe się zmieniły",
        ),
        Cause::Description => l.t(
            "the project description file changed after this judgement",
            "plik opisu projektu zmienił się po tej ocenie",
        ),
    }
}

pub(in crate::solution::board) fn answer(l: Lang, observation: Option<&Observation>) -> String {
    observation.map_or_else(
        || {
            l.t(
                "No answer was saved: not run",
                "Nie zapisano wyniku: nie uruchomiono",
            )
            .into()
        },
        |observation| observation_line(l, observation),
    )
}

pub(in crate::solution::board) fn computed(l: Lang, recomputed: &Recomputed) -> String {
    match recomputed {
        Recomputed::Computed { observation } => observation_line(l, observation),
        Recomputed::Unavailable { reason } => format!(
            "{}: {reason}",
            l.t("Cannot be calculated", "Nie da się policzyć")
        ),
        Recomputed::NotComputed => l
            .t(
                "A judgement, not a number: nothing is recalculated",
                "To ocena, nie liczba: nic się nie przelicza",
            )
            .into(),
    }
}

pub(in crate::solution::board) fn difference(l: Lang, differs: Option<bool>) -> &'static str {
    match differs {
        Some(true) => l.t("The answer differs", "Wynik jest inny"),
        Some(false) => l.t(
            "The answer is the same; it was saved for other inputs",
            "Wynik jest ten sam; zapisano go dla innych danych wejściowych",
        ),
        None => l.t(
            "It cannot be told whether the answer differs",
            "Nie da się stwierdzić, czy wynik jest inny",
        ),
    }
}

/// One saved record, as it was written.
pub(in crate::solution::board) fn record_line(l: Lang, item: &Affected) -> String {
    match (&item.subject, &item.recorded) {
        (Subject::Check { task, attempt }, _) => check_place(l, task, attempt),
        (_, Recorded::Finding { finding, .. }) => format!(
            "{} {} · {} {}",
            l.t("Proposed finding", "Proponowany wynik"),
            finding.id,
            l.t("proposed by", "zaproponował(a)"),
            finding.author
        ),
        (_, Recorded::Assessment { assessment, .. }) => format!(
            "{}: {} · {} · {}",
            l.t("Judgement", "Ocena"),
            decision_word(l, assessment.decision),
            assessment.reviewer,
            assessment.reason
        ),
        (_, Recorded::Review { event }) => {
            let written = match &event.change {
                ReviewChange::Record { role, reason, .. }
                | ReviewChange::Correct { role, reason, .. } => {
                    format!("{} · {reason}", role_word(l, *role))
                }
                ReviewChange::Withdraw { reason, .. } => reason.clone(),
            };
            format!("#{} · {} · {written}", event.sequence, event.reviewer)
        }
        (_, Recorded::Check { .. }) => String::new(),
    }
}

/// One changed input: the exact file, what happened to it and its two versions.
pub(in crate::solution::board) struct Shown {
    pub name: String,
    pub happened: String,
    pub versions: Vec<(&'static str, String)>,
}

pub(in crate::solution::board) fn shown(l: Lang, state: &InputState) -> Shown {
    let name = match &state.input {
        InputRef::File {
            role,
            repository,
            path,
        } => {
            let role = match role {
                FileRole::ClaimDocument => l.t("Claim document", "Dokument tezy"),
                FileRole::Measurement => l.t("Measurement file", "Plik pomiarów"),
                FileRole::RuleManifest => l.t("Rule file", "Plik reguły"),
                FileRole::Dataset => l.t("Data file", "Plik danych"),
            };
            format!("{role}: {repository}/{path}")
        }
        InputRef::SolutionManifest => l
            .t(
                "Project description file of the solution",
                "Plik opisu rozwiązania",
            )
            .into(),
        InputRef::Endpoint { endpoint, basis } => {
            let role = if *basis {
                l.t("Basis", "Podstawa")
            } else {
                l.t("Claim", "Teza")
            };
            format!("{role}: {}", endpoint.key)
        }
    };
    let (before, after) = match &state.change {
        InputChange::Changed { before, after } | InputChange::SameBytes { before, after } => {
            (before, Some(after))
        }
        InputChange::Missing { before, .. } => (before, None),
        InputChange::Unknown { before, after, .. } => (before, after.as_ref()),
    };
    let happened = match &state.change {
        InputChange::Changed { .. } => l.t("The content changed", "Zawartość się zmieniła").into(),
        InputChange::SameBytes { .. } => l
            .t(
                "The same content under a newer version",
                "Ta sama zawartość w nowszej wersji",
            )
            .into(),
        InputChange::Missing { absent, .. } => match absent {
            Absent::FileAbsent => l
                .t("The file is not there now", "Pliku teraz nie ma")
                .into(),
            Absent::StudyAbsent => l
                .t(
                    "The study is not in the solution now",
                    "Badania nie ma teraz w rozwiązaniu",
                )
                .into(),
            Absent::RepositoryUnavailable { reason } => format!(
                "{}: {reason}",
                l.t("The folder cannot be read", "Nie można odczytać folderu")
            ),
        },
        InputChange::Unknown { unknown, .. } => match unknown {
            Unknown::EarlierContentNotRecorded => l
                .t(
                    "The earlier content was not saved, so it cannot be compared",
                    "Nie zapisano wcześniejszej zawartości, więc nie da się porównać",
                )
                .into(),
            Unknown::DifferentHashKinds => l
                .t(
                    "The two fingerprints are of different kinds and cannot be compared",
                    "Dwa odciski są różnych rodzajów i nie da się ich porównać",
                )
                .into(),
            Unknown::NotReadAsBefore { reason } => format!(
                "{}: {reason}",
                l.t("It is not read as before", "Nie czyta się jak wcześniej")
            ),
            Unknown::OtherSolution => l
                .t(
                    "It belongs to another solution",
                    "Należy do innego rozwiązania",
                )
                .into(),
        },
    };
    let mut versions = Vec::new();
    // The description file has no revision of its own: its content fingerprint is the version.
    if state.input != InputRef::SolutionManifest {
        versions.push((
            l.t("Saved version", "Zapisana wersja"),
            before.revision.clone(),
        ));
    }
    if let Some(hash) = &before.hash {
        versions.push((l.t("Saved content", "Zapisana treść"), hash.clone()));
    }
    if let Some(after) = after {
        if state.input != InputRef::SolutionManifest {
            versions.push((l.t("Version now", "Wersja teraz"), after.revision.clone()));
        }
        if let Some(hash) = &after.hash {
            versions.push((l.t("Content now", "Treść teraz"), hash.clone()));
        }
    }
    Shown {
        name,
        happened,
        versions,
    }
}
