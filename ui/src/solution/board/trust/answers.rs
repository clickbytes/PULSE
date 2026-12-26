//! One function per question. Each says what the files and records hold, never more.
use super::records::{current, decided, judged, separate};
use super::*;
use pulse::{
    command::Location,
    rules::{Method, SampleInput},
    solution::{experiment::Experiment, staleness::Staleness},
    verification::Task,
};
use widgets::residuals::signed;

fn every_id(exp: &Experiment) -> Vec<&str> {
    exp.evaluation.samples.keys().map(String::as_str).collect()
}

fn view_ids<'a>(exp: &'a Experiment, view: &str) -> Option<Vec<&'a str>> {
    let view = exp.evaluation.views.get(view)?;
    Some(view.ids.iter().map(String::as_str).collect())
}

fn read<'a>(w: &'a SolutionView, subject: &'a Subject) -> Option<Read<'a>> {
    let experiments = &w.view.experiments;
    Some(match subject {
        Subject::Point {
            experiment,
            view,
            sample,
        } => {
            let exp = experiments.get(experiment)?;
            if !view_ids(exp, view)?.contains(&sample.as_str()) {
                return None;
            }
            Read {
                exp,
                view: Some(view),
                points: vec![sample.as_str()],
            }
        }
        Subject::View { experiment, view } => {
            let exp = experiments.get(experiment)?;
            Read {
                exp,
                view: Some(view),
                points: view_ids(exp, view)?,
            }
        }
        Subject::Dataset(experiment) => {
            let exp = experiments.get(experiment)?;
            Read {
                exp,
                view: None,
                points: every_id(exp),
            }
        }
        Subject::Finding(key, finding) => {
            let exp = key.resolve(w)?;
            let run = versions::declared(exp)?
                .runs
                .iter()
                .find(|run| &run.finding == finding)?;
            Read {
                exp,
                view: Some(&run.view),
                points: view_ids(exp, &run.view)?,
            }
        }
        Subject::Claim(key) => {
            let exp = key.resolve(w)?;
            Read {
                exp,
                view: None,
                points: every_id(exp),
            }
        }
    })
}

/// The twelve answers, or none when the subject is not in what was read.
pub(in super::super) fn collect(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    subject: &Subject,
    l: Lang,
) -> Vec<Answer> {
    let Some(read) = read(w, subject) else {
        return Vec::new();
    };
    vec![
        count(l, subject, &read),
        Answer::new(
            Question::Repeats,
            State::NotRecorded,
            l.t("Repeats are not written down.", "Powtórzeń nie zapisano."),
        ),
        comparison(l, &read),
        left_out(l, &read),
        identity(l, w, &read),
        Answer::new(
            Question::Expectations,
            State::NotRecorded,
            l.t(
                "Whether the person who measured knew what to expect is not written down.",
                "Nie zapisano, czy mierzący wiedział, czego się spodziewać.",
            ),
        ),
        decided(l, read.exp),
        size(l, subject, &read),
        software(l, subject),
        separate(l, w, staleness, subject, &read),
        judged(l, w, tasks, &read),
        current(l, w, tasks, staleness, &read),
    ]
}

fn data_page(exp: &Experiment, view: &str, sample: Option<&str>) -> Page {
    let rank = sample.and_then(|sample| {
        let view = exp.evaluation.views.get(view)?;
        view.ids.iter().position(|id| id == sample)
    });
    Page::Workspace(
        PageKind::Data,
        Location {
            node: exp.node.clone(),
            experiment: Some(ExperimentFocus {
                id: exp.id.clone(),
                view: view.into(),
                sample: sample.map(str::to_owned),
                rank,
            }),
            ..Default::default()
        },
    )
}

fn count(l: Lang, subject: &Subject, read: &Read<'_>) -> Answer {
    let e = &read.exp.evaluation;
    let n = read.points.len();
    let view = read.view.unwrap_or_default();
    let value = match subject {
        Subject::Point { sample, .. } => {
            let cells = match e.samples[sample].input {
                SampleInput::Exponential { s, observed } => {
                    format!(
                        "s = {s}, {} {}",
                        l.t("measured", "zmierzono"),
                        super::figure(observed)
                    )
                }
                SampleInput::Budget {
                    latency_ms,
                    limit_ms,
                } => format!(
                    "{} {latency_ms} ms, {} {limit_ms} ms",
                    l.t("time", "czas"),
                    l.t("budget", "budżet")
                ),
            };
            format!(
                "{} {sample}: {cells} · {} {view}: {}",
                l.t("1 point,", "1 punkt,"),
                l.t("points in view", "punkty w widoku"),
                e.views[view].ids.len()
            )
        }
        Subject::View { .. } | Subject::Finding(..) => {
            let grid =
                e.views[view]
                    .coverage
                    .grid_points_declared
                    .map_or_else(String::new, |all| {
                        format!(
                            " · {} {all}",
                            l.t("points on the whole grid:", "punkty całej siatki:")
                        )
                    });
            format!(
                "{} {view}: {n}{grid}",
                l.t("Points in view", "Punkty w widoku")
            )
        }
        Subject::Dataset(_) | Subject::Claim(_) => {
            let ends = read.points.first().zip(read.points.last());
            let ends = ends.map_or_else(String::new, |(a, b)| format!(" ({a}–{b})"));
            format!(
                "{} {n}{ends} · {}",
                l.t("Rows in the data file:", "Wiersze w pliku danych:"),
                l.t("each row is one point", "każdy wiersz to jeden punkt")
            )
        }
    };
    let mut result = Answer::new(Question::Count, State::Answered, value);
    if let Some(view) = read.view {
        let sample = match subject {
            Subject::Point { sample, .. } => Some(sample.as_str()),
            _ => None,
        };
        result.opens = Some((
            l.t("Show the points", "Pokaż punkty").into(),
            data_page(read.exp, view, sample),
        ));
    }
    result
}

fn comparison(l: Lang, read: &Read<'_>) -> Answer {
    let reason = match read.exp.evaluation.method {
        Method::ExpV1 => l.t(
            "Does not apply: the rule compares each value with the formula exp(s), not with a comparison case.",
            "Nie dotyczy: reguła porównuje każdą wartość ze wzorem exp(s), a nie z przypadkiem porównawczym.",
        ),
        Method::BudgetV1 => l.t(
            "Does not apply: the rule compares each time with the budget written in the same row.",
            "Nie dotyczy: reguła porównuje każdy czas z budżetem zapisanym w tym samym wierszu.",
        ),
    };
    Answer::new(Question::Comparison, State::NotApplicable, reason)
}

/// The files can show that a view leaves rows out. None says that nothing was removed earlier.
fn left_out(l: Lang, read: &Read<'_>) -> Answer {
    let e = &read.exp.evaluation;
    let rows = e.samples.len();
    let (omitted, known) = if let [sample] = read.points[..] {
        let (with, without): (Vec<_>, Vec<_>) = e
            .views
            .iter()
            .partition(|(_, view)| view.ids.iter().any(|id| id == sample));
        let names = |views: Vec<(&String, &pulse::rules::View)>| {
            let names: Vec<_> = views.into_iter().map(|(name, _)| name.as_str()).collect();
            names.join(", ")
        };
        let omitted = !without.is_empty();
        let mut known = format!(
            "{sample} {} {}",
            l.t("is in view", "jest w widoku"),
            names(with)
        );
        if omitted {
            known = format!("{known}, {} {}", l.t("not in", "nie ma w"), names(without));
        }
        (omitted, known)
    } else if let Some(view) = read.view {
        match rows - read.points.len() {
            0 => (
                false,
                format!(
                    "{} {view}: {rows} {} {rows}",
                    l.t("Rows of the data file in view", "Wiersze pliku w widoku"),
                    l.t("of", "z")
                ),
            ),
            outside => (
                true,
                format!(
                    "{} {view}: {outside} {} {rows}",
                    l.t("Rows outside view", "Wiersze poza widokiem"),
                    l.t("of", "z")
                ),
            ),
        }
    } else {
        let used: BTreeSet<_> = e.views.values().flat_map(|view| &view.ids).collect();
        match rows - used.len() {
            0 => (
                false,
                l.t(
                    "Every row of the data file is in at least one view",
                    "Każdy wiersz pliku jest w jakimś widoku",
                )
                .into(),
            ),
            outside => (
                true,
                format!(
                    "{} {outside} {} {rows}",
                    l.t("Rows in no view:", "Wiersze poza wszystkimi widokami:"),
                    l.t("of", "z")
                ),
            ),
        }
    };
    let state = if omitted {
        State::Look
    } else {
        State::NotRecorded
    };
    Answer::new(
        Question::LeftOut,
        state,
        format!(
            "{known} · {}",
            l.t(
                "whether anything was removed before the data file was made is not written down",
                "nie zapisano, czy coś usunięto, zanim powstał plik danych"
            )
        ),
    )
}

/// Only a description of the data file says what was measured; a name and a hash do not.
fn identity(l: Lang, w: &SolutionView, read: &Read<'_>) -> Answer {
    let exp = read.exp;
    let data = &exp.evaluation.dataset;
    let short = data.sha256.get(..12).unwrap_or(&data.sha256);
    let synthetic = start_summary::says_synthetic(exp);
    let made_up = if synthetic {
        l.t(" · made-up test data", " · zmyślone dane testowe")
    } else {
        ""
    };
    let known = format!(
        "{} {}, {} {} · {}/{} · {} {short}…{made_up}",
        l.t("data set", "zbiór danych"),
        data.alias,
        l.t("version", "wersja"),
        data.revision,
        exp.repo,
        exp.dataset.path,
        l.t("file fingerprint", "odcisk pliku")
    );
    let described = w
        .view
        .declared_data
        .get(&format!("{}/{}", exp.repo, exp.dataset.path))
        .filter(|declared| declared.usable)
        .and_then(|declared| {
            let columns: Vec<_> = declared
                .fields
                .iter()
                .filter_map(|field| {
                    let title = field.title.as_deref()?;
                    Some(match &field.unit {
                        Some(unit) => format!("{}: {title} [{unit}]", field.name),
                        None => format!("{}: {title}", field.name),
                    })
                })
                .collect();
            (!columns.is_empty()).then(|| {
                format!(
                    "{} “{}” · {}",
                    l.t("Data description", "Opis danych"),
                    declared.title,
                    columns.join("; ")
                )
            })
        });
    match described {
        Some(described) => Answer::new(
            Question::Identity,
            State::Answered,
            format!("{described} · {known}"),
        ),
        None => Answer::new(
            Question::Identity,
            State::NotRecorded,
            format!(
                "{} · {}: {known}",
                l.t(
                    "What the columns of the data file mean is not written down",
                    "Znaczenia kolumn pliku danych nie zapisano"
                ),
                l.t("known", "wiadomo")
            ),
        ),
    }
}

fn size(l: Lang, subject: &Subject, read: &Read<'_>) -> Answer {
    if matches!(subject, Subject::Dataset(_)) {
        return Answer::new(
            Question::Size,
            State::NotApplicable,
            l.t(
                "Does not apply: a data set is measurements, not a result.",
                "Nie dotyczy: zbiór danych to pomiary, a nie wynik.",
            ),
        );
    }
    let e = &read.exp.evaluation;
    let distance = |value: f64| match e.method {
        Method::ExpV1 => value.abs(),
        Method::BudgetV1 => value,
    };
    let samples: Vec<_> = read
        .points
        .iter()
        .filter_map(|id| Some((*id, e.samples.get(*id)?)))
        .collect();
    let Some(&(id, worst)) = samples
        .iter()
        .max_by(|a, b| distance(a.1.value).total_cmp(&distance(b.1.value)))
    else {
        return Answer::new(
            Question::Size,
            State::NotRecorded,
            l.t("No value is written down.", "Nie zapisano wartości."),
        );
    };
    let unit = match e.method {
        Method::ExpV1 => "%",
        Method::BudgetV1 => "ms",
    };
    let value = signed(worst.value, unit);
    let limit = versions::amount(e.method, e.threshold);
    let over = samples.iter().filter(|(_, sample)| sample.exceeds).count();
    let found = if read.points.len() == 1 {
        let side = if over > 0 {
            l.t("over the limit", "ponad granicą")
        } else {
            l.t("within the limit", "w granicy")
        };
        format!("{id}: {value}, {side} {limit}")
    } else if over > 0 {
        format!(
            "{} {over} {} {} · {} {id}: {value}, {} {limit}",
            l.t("Points over the limit:", "Punkty ponad granicą:"),
            l.t("of", "z"),
            read.points.len(),
            l.t("worst", "najgorszy"),
            l.t("limit", "granica")
        )
    } else {
        format!(
            "{} {id}: {value}, {} {limit}",
            l.t(
                "No checked point is over the limit · largest",
                "Żaden sprawdzony punkt nie przekracza granicy · największa"
            ),
            l.t("limit", "granica")
        )
    };
    Answer::new(
        Question::Size,
        State::Answered,
        format!(
            "{found} · {}",
            l.t(
                "how sure: uncertainty is not written down",
                "jak pewne: niepewności nie zapisano"
            )
        ),
    )
}

fn software(l: Lang, subject: &Subject) -> Answer {
    if matches!(subject, Subject::Dataset(_)) {
        Answer::new(
            Question::Software,
            State::NotApplicable,
            l.t(
                "Does not apply: a data file is not calculated.",
                "Nie dotyczy: plik danych nie jest wynikiem obliczeń.",
            ),
        )
    } else {
        Answer::new(
            Question::Software,
            State::NotRecorded,
            l.t(
                "Software and computer are not written down.",
                "Programu i komputera nie zapisano.",
            ),
        )
    }
}
