//! Whether two results are two separate confirmations: which of them rest on the same data file
//! and on the same points of it.
use super::{claim_compare as versions, workbench::ClaimKey, *};
use crate::solution::look::{self, view_pane, Ink};
use pulse::solution::staleness::{SharedKey, Staleness};

#[cfg(test)]
mod tests;

/// Another declared result on the same data file.
#[derive(Debug)]
pub(super) struct Other {
    pub finding: String,
    pub experiment: String,
    /// Points that both results use, counted from the two views.
    pub shared: usize,
    /// The history file itself says that one run reused the inputs of the other.
    pub declared: bool,
    pub page: Page,
}

#[derive(Debug)]
pub(super) struct Compared {
    pub experiment: String,
    pub others: Vec<Other>,
    /// Declared results on other data files. Nothing is compared with them.
    pub elsewhere: usize,
    /// Points of this result on which two or more local checks proposed a finding.
    pub local: Vec<(String, usize)>,
}

/// `None` when the history does not describe the run of this result.
pub(super) fn compare(
    w: &SolutionView,
    staleness: Option<&Staleness>,
    key: &ClaimKey,
    finding: &str,
) -> Option<Compared> {
    let experiment = key.resolve(w)?;
    let run = versions::declared(experiment)?
        .runs
        .iter()
        .find(|run| run.finding == finding)?;
    let points: BTreeSet<&str> = experiment
        .evaluation
        .views
        .get(&run.view)?
        .ids
        .iter()
        .map(String::as_str)
        .collect();
    let mut others = Vec::new();
    let mut elsewhere = 0;
    for reference in &w.manifest.experiments {
        let Some(other) = w.view.experiments.get(&reference.id) else {
            continue;
        };
        let Some(record) = versions::declared(other) else {
            continue;
        };
        let here = other.id == experiment.id;
        for theirs in &record.runs {
            if here && theirs.finding == finding {
                continue;
            }
            if other.evaluation.dataset.sha256 != experiment.evaluation.dataset.sha256 {
                elsewhere += 1;
                continue;
            }
            let Some(view) = other.evaluation.views.get(&theirs.view) else {
                continue;
            };
            others.push(Other {
                finding: theirs.finding.clone(),
                experiment: other.id.clone(),
                shared: view
                    .ids
                    .iter()
                    .filter(|id| points.contains(id.as_str()))
                    .count(),
                declared: here
                    && (run.shared_inputs.as_ref() == Some(&theirs.id)
                        || theirs.shared_inputs.as_ref() == Some(&run.id)),
                page: Page::Finding(ClaimKey::new(other), theirs.finding.clone()),
            });
        }
    }
    let local = staleness
        .into_iter()
        .flat_map(|staleness| &staleness.shared)
        .filter_map(|group| {
            let SharedKey::Point {
                repository,
                path,
                sample,
            } = &group.key
            else {
                return None;
            };
            let checks: BTreeSet<_> = group.findings.iter().map(|f| &f.task).collect();
            (repository == &experiment.repo
                && path == &experiment.dataset.path
                && points.contains(sample.as_str())
                && checks.len() > 1)
                .then(|| (sample.clone(), checks.len()))
        })
        .collect();
    Some(Compared {
        experiment: experiment.id.clone(),
        others,
        elsewhere,
        local,
    })
}

pub(super) fn sentence(l: Lang, shared: usize) -> String {
    match shared {
        0 => l
            .t(
                "These two results use the same data file but no common point. One file is not a separate source.",
                "Te dwa wyniki korzystają z tego samego pliku danych, ale nie mają wspólnych punktów. Jeden plik to nie osobne źródło.",
            )
            .into(),
        1 => l
            .t(
                "These two results use the same data: 1 shared point; they do not confirm each other separately.",
                "Te dwa wyniki korzystają z tych samych danych: 1 wspólny punkt; nie potwierdzają się nawzajem osobno.",
            )
            .into(),
        count => format!(
            "{} {count}{}",
            l.t(
                "These two results use the same data:",
                "Te dwa wyniki korzystają z tych samych danych; wspólne punkty:"
            ),
            l.t(
                " shared points; they do not confirm each other separately.",
                "; nie potwierdzają się nawzajem osobno."
            )
        ),
    }
}

pub(super) fn section(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, finding: &str) {
    let l = b.l;
    let compared = compare(b.w, b.staleness, key, finding);
    let title = l.t("Separate confirmation?", "Osobne potwierdzenie?");
    let pane = format!("independence {:?}", (&key.experiment, finding));
    view_pane::show_words(ui, &pane, title, None, false, |ui| {
        look::stack::feed(ui, |ui| {
            let Some(compared) = compared else {
                ui.weak(l.t(
                    "The run behind this result is not written down, so nothing can be compared.",
                    "Przebiegu stojącego za tym wynikiem nie zapisano, więc nie ma czego porównać.",
                ));
                return;
            };
            draw(b, ui, finding, &compared);
        });
    });
}

fn draw(b: &mut Board<'_>, ui: &mut Ui, finding: &str, compared: &Compared) {
    let l = b.l;
    if compared.others.is_empty() {
        ui.label(l.t(
            "No other declared result uses this data file. A separate measurement is not written down.",
            "Żaden inny zadeklarowany wynik nie korzysta z tego pliku danych. Osobnego pomiaru nie zapisano.",
        ));
    }
    let range = widgets::page(ui, l, "independence-others", compared.others.len());
    for other in &compared.others[range] {
        ui.push_id((&other.experiment, &other.finding), |ui| {
            look::row::line(
                ui,
                |ui| {
                    if other.experiment == compared.experiment {
                        ui.strong(format!("{finding} · {}", other.finding));
                    } else {
                        ui.strong(format!(
                            "{finding} · {} ({})",
                            other.finding, other.experiment
                        ));
                    }
                    ui.end_row();
                    if other.shared > 0 {
                        look::notice(ui, Ink::Amber, "", &sentence(l, other.shared));
                    } else {
                        ui.label(sentence(l, 0));
                    }
                    if other.declared {
                        ui.end_row();
                        ui.weak(l.t(
                            "The history file also says that one run reused the inputs of the other.",
                            "Plik historii także mówi, że jeden przebieg użył wejść drugiego.",
                        ));
                    }
                    ui.end_row();
                    let label = format!("{} {}", l.t("Show result", "Pokaż wynik"), other.finding);
                    claim_compare::link(b, ui, &label, other.page.clone());
                },
                |_| {},
            );
        });
    }
    let range = widgets::page(ui, l, "independence-local", compared.local.len());
    for (sample, checks) in &compared.local[range] {
        ui.label(format!(
            "{} {sample}: {checks} {}",
            l.t("Local checks on point", "Lokalne sprawdzenia punktu"),
            l.t(
                "proposed findings from the same data; they are not separate confirmations.",
                "zaproponowały ustalenia z tych samych danych; to nie są osobne potwierdzenia."
            )
        ));
    }
    if compared.elsewhere > 0 {
        ui.weak(format!(
            "{} {}",
            l.t(
                "Results on other data files, not compared:",
                "Wyniki z innych plików danych, nieporównane:"
            ),
            compared.elsewhere
        ));
    }
    ui.weak(l.t(
        "Only data files and points are compared. Separate instruments, people, methods and times are not written down.",
        "Porównywane są tylko pliki danych i punkty. Osobnych przyrządów, osób, metod i terminów nie zapisano.",
    ));
}
