//! "Can I rely on this?": questions about one point, view, data set, result or claim, answered from
//! what was read. What no file or record holds is said to be not written down.
use super::{claim_compare as versions, workbench::ClaimKey, *};
use pulse::{command::ExperimentFocus, solution::experiment::Experiment};

mod answers;
mod records;
#[cfg(test)]
mod tests;

pub(super) use answers::collect;

/// The first answers are the ten counted questions; the rest are about judgement and currency.
pub(super) const COUNTED: usize = 10;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Question {
    Count,
    Repeats,
    Comparison,
    LeftOut,
    Identity,
    Expectations,
    Decided,
    Size,
    Software,
    Separate,
    JudgedBy,
    Current,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum State {
    Answered,
    /// Answered, and the answer limits what the result can carry.
    Look,
    NotRecorded,
    /// Only for a reason that the rule or the kind of object fixes.
    NotApplicable,
}

#[derive(Debug)]
pub(super) struct Answer {
    pub question: Question,
    pub state: State,
    pub value: String,
    pub opens: Option<(String, Page)>,
}

impl Answer {
    fn new(question: Question, state: State, value: impl Into<String>) -> Self {
        Self {
            question,
            state,
            value: value.into(),
            opens: None,
        }
    }
}

/// What a subject stands for in the files: its experiment and the points it is about.
struct Read<'a> {
    exp: &'a Experiment,
    view: Option<&'a str>,
    points: Vec<&'a str>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Subject {
    Point {
        experiment: String,
        view: String,
        sample: String,
    },
    View {
        experiment: String,
        view: String,
    },
    Dataset(String),
    Finding(ClaimKey, String),
    Claim(ClaimKey),
}

fn selected(
    focus: Option<&ExperimentFocus>,
    experiment: &str,
    view: Option<&str>,
) -> Option<Subject> {
    let focus = focus
        .filter(|focus| focus.id == experiment && view.is_none_or(|view| focus.view == view))?;
    Some(Subject::Point {
        experiment: focus.id.clone(),
        view: focus.view.clone(),
        sample: focus.visible_sample()?.into(),
    })
}

/// A data set or view with a selected point asks about that point.
pub(super) fn subject(
    w: &SolutionView,
    target: &TreeTarget,
    focus: Option<&ExperimentFocus>,
) -> Option<Subject> {
    match target {
        TreeTarget::Dataset(id) => w
            .view
            .experiments
            .contains_key(id)
            .then(|| selected(focus, id, None).unwrap_or_else(|| Subject::Dataset(id.clone()))),
        TreeTarget::View(id, view) => w
            .view
            .experiments
            .get(id)
            .filter(|exp| exp.evaluation.views.contains_key(view))
            .map(|_| {
                selected(focus, id, Some(view)).unwrap_or_else(|| Subject::View {
                    experiment: id.clone(),
                    view: view.clone(),
                })
            }),
        TreeTarget::Finding(key, finding) => key
            .resolve(w)
            .map(|_| Subject::Finding(key.clone(), finding.clone())),
        TreeTarget::Claim(key) => key.resolve(w).map(|_| Subject::Claim(key.clone())),
        _ => None,
    }
}

pub(super) fn answered(answers: &[Answer]) -> usize {
    answers
        .iter()
        .take(COUNTED)
        .filter(|answer| matches!(answer.state, State::Answered | State::Look))
        .count()
}

pub(super) fn section(b: &mut Board<'_>, ui: &mut Ui, target: &TreeTarget) {
    if let Some(subject) = subject(b.w, target, b.nav.current.experiment.as_ref()) {
        draw(b, ui, &subject);
    }
}

/// For a selected point that no tree row stands for.
pub(super) fn focus_section(b: &mut Board<'_>, ui: &mut Ui, focus: &ExperimentFocus) {
    if let Some(subject) = selected(Some(focus), &focus.id, None) {
        draw(b, ui, &subject);
    }
}

fn draw(b: &mut Board<'_>, ui: &mut Ui, subject: &Subject) {
    let l = b.l;
    let answers = versions::kept(
        ui.ctx(),
        versions::read_with_records(b),
        ("trust", format!("{subject:?}"), l.0),
        || {
            let tasks = b.tasks.map(|tasks| tasks.all());
            collect(b.w, tasks, b.staleness, subject, l)
        },
    );
    if answers.is_empty() {
        return;
    }
    let title = format!(
        "{} · {} {} {COUNTED} {}",
        l.t("Can I rely on this?", "Czy można na tym polegać?"),
        answered(&answers),
        l.t("of", "z"),
        l.t("answered", "z odpowiedzią")
    );
    let header = widgets::folding(title)
        .id_salt(("trust", format!("{subject:?}")))
        .default_open(true)
        .show(ui, |ui| {
            ui.weak(l.t(
                "✓ from the records · ◆ worth a look · ○ not written down · — does not apply",
                "✓ z zapisów · ◆ warto sprawdzić · ○ nie zapisano · — nie dotyczy",
            ));
            for (index, answer) in answers.iter().enumerate() {
                if index == COUNTED {
                    ui.separator();
                    ui.strong(l.t("Judgement and currency", "Ocena i aktualność"));
                }
                ui.push_id(index, |ui| row(b, ui, answer));
            }
        });
    widgets::reveal_focus(header.header_response);
}

fn row(b: &mut Board<'_>, ui: &mut Ui, answer: &Answer) {
    let l = b.l;
    let weak = ui.visuals().weak_text_color();
    let (shape, color, meaning) = match answer.state {
        State::Answered => (
            "✓",
            theme::ACCENT_TEXT(),
            l.t("from the records", "z zapisów"),
        ),
        State::Look => ("◆", theme::AMBER(), l.t("worth a look", "warto sprawdzić")),
        State::NotRecorded => ("○", weak, l.t("not written down", "nie zapisano")),
        State::NotApplicable => ("—", weak, l.t("does not apply", "nie dotyczy")),
    };
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(color, shape).on_hover_text(meaning);
        ui.strong(answer.question.label(l));
    });
    if matches!(answer.state, State::Answered | State::Look) {
        ui.label(&answer.value);
    } else {
        ui.weak(&answer.value);
    }
    if let Some((label, page)) = &answer.opens {
        claim_compare::link(b, ui, label, page.clone());
    }
    ui.add_space(4.);
}

impl Question {
    pub(super) fn label(self, l: Lang) -> &'static str {
        match self {
            Self::Count => l.t("How many measurements?", "Ile pomiarów?"),
            Self::Repeats => l.t("Was it repeated?", "Czy powtórzono?"),
            Self::Comparison => l.t(
                "Was there a comparison case?",
                "Czy był przypadek porównawczy?",
            ),
            Self::LeftOut => l.t("Was anything left out?", "Czy coś pominięto?"),
            Self::Identity => l.t(
                "Is it clear what was measured?",
                "Czy wiadomo, co zmierzono?",
            ),
            Self::Expectations => l.t(
                "Could expectations have influenced it?",
                "Czy oczekiwania mogły na to wpłynąć?",
            ),
            Self::Decided => l.t(
                "Was the test decided before seeing the results?",
                "Czy test ustalono przed zobaczeniem wyników?",
            ),
            Self::Size => l.t(
                "How big is it, and how sure are we?",
                "Jak duże to jest i jak pewne?",
            ),
            Self::Software => l.t("Which software and computer?", "Jaki program i komputer?"),
            Self::Separate => l.t(
                "Is it confirmed by separate data?",
                "Czy potwierdzają to osobne dane?",
            ),
            Self::JudgedBy => l.t("Who judged it?", "Kto to ocenił?"),
            Self::Current => l.t("Is it up to date?", "Czy to aktualne?"),
        }
    }
}
