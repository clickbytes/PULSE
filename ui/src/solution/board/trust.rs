//! "Can I rely on this?": questions about one point, view, data set, result or claim, answered from
//! what was read. What no file or record holds is said to be not written down.
use super::{claim_compare as versions, workbench::ClaimKey, *};
use crate::solution::look::{
    self,
    trust_item::{trust_item, Trust, TrustItem},
    view_pane,
};
use pulse::{command::ExperimentFocus, solution::experiment::Experiment};

mod answers;
mod records;
#[cfg(test)]
mod tests;

pub(super) use answers::collect;

/// A measured number to six figures, for a sentence; a whole number stays as it is.
pub(super) fn figure(value: f64) -> String {
    if !value.is_finite() || value.fract() == 0.0 {
        return value.to_string();
    }
    format!("{value:.5e}")
        .parse::<f64>()
        .map_or_else(|_| value.to_string(), |short| short.to_string())
}

/// The first answers are the ten counted questions; the rest are about judgement and currency.
pub(super) const COUNTED: usize = 10;

/// Where the words of a `.trust-item` start, past its padding and sign.
const UNDER_SIGN: f32 = 36.0;
const ITEM_PAD: i8 = 12;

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

pub(super) fn section(b: &mut Board<'_>, ui: &mut Ui, target: &TreeTarget, room: Room) {
    // A page of measurements carries its own point; a click on it does not move the lab.
    let shown = match b.open_page.as_ref() {
        Some(Page::Workspace(PageKind::Data, at)) => at.experiment.clone(),
        _ => b.nav.current.experiment.clone(),
    };
    if let Some(subject) = subject(b.w, target, shown.as_ref()) {
        draw(b, ui, &subject, room);
    }
}

/// For a selected point that no tree row stands for.
pub(super) fn focus_section(b: &mut Board<'_>, ui: &mut Ui, focus: &ExperimentFocus, room: Room) {
    if let Some(subject) = selected(Some(focus), &focus.id, None) {
        draw(b, ui, &subject, room);
    }
}

/// Where the part stands. A page has room for the answers and shows them. In the Details panel
/// ten answers push the links and the origin off the panel, so there they open on demand and the
/// head says how many are answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Room {
    Page,
    /// The column of a document: the answers are shown, and the words of the part start on the
    /// left edge of the text.
    Document,
    Details,
}

fn draw(b: &mut Board<'_>, ui: &mut Ui, subject: &Subject, room: Room) {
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
    let title = l.t("Can I rely on this?", "Czy można na tym polegać?");
    let count = format!(
        "{} {} {COUNTED} {}",
        answered(&answers),
        l.t("of", "z"),
        l.t("answered", "z odpowiedzią")
    );
    let key = format!("trust {subject:?}");
    let in_document = room == Room::Document;
    let body = |ui: &mut Ui| {
        inset(ui, in_document, |ui| {
            ui.weak(l.t(
                "✓ from the records · ◆ worth a look · ○ not written down · — does not apply",
                "✓ z zapisów · ◆ warto sprawdzić · ○ nie zapisano · — nie dotyczy",
            ));
        });
        for (index, answer) in answers.iter().enumerate() {
            if index == COUNTED {
                look::hairline(ui);
                let judged = l.t("Judgement and currency", "Ocena i aktualność");
                inset(ui, in_document, |ui| {
                    look::label(ui, judged);
                });
            }
            ui.push_id(index, |ui| row(b, ui, answer, in_document));
        }
    };
    match room {
        Room::Page => view_pane::show_words(ui, &key, title, Some(&count), false, body),
        Room::Document => view_pane::show(ui, &key, title, Some(&count), false, body),
        Room::Details => view_pane::show_words_folded(ui, &key, title, Some(&count), false, body),
    };
}

/// The padding the items of the list have, for what stands between them.
fn inset(ui: &mut Ui, in_document: bool, add: impl FnOnce(&mut Ui)) {
    let side = if in_document { 0 } else { ITEM_PAD };
    let margin = egui::Margin::symmetric(side, 3);
    egui::Frame::new().inner_margin(margin).show(ui, add);
}

fn row(b: &mut Board<'_>, ui: &mut Ui, answer: &Answer, in_document: bool) {
    let l = b.l;
    let (state, meaning) = match answer.state {
        State::Answered => (Trust::Recorded, l.t("from the records", "z zapisów")),
        State::Look => (Trust::Warn, l.t("worth a look", "warto sprawdzić")),
        State::NotRecorded => (Trust::NotRecorded, l.t("not written down", "nie zapisano")),
        State::NotApplicable => (Trust::NotApplicable, l.t("does not apply", "nie dotyczy")),
    };
    let question = answer.question.label(l);
    let label = format!("{question}: {meaning}, {}", answer.value);
    let item = TrustItem {
        state,
        name: question,
        value: &answer.value,
        note: "",
        badge: None,
        label: &label,
        acts: false,
    };
    trust_item(ui, &item).on_hover_text(meaning);
    if let Some((label, page)) = &answer.opens {
        // In a document a link stands at the right edge: an indent would be a second left edge.
        if in_document {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                claim_compare::link(b, ui, label, page.clone());
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(UNDER_SIGN);
                claim_compare::link(b, ui, label, page.clone());
            });
        }
    }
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
