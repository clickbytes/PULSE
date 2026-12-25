//! Needs attention: gaps in the written record, and evidence that waits for a person's decision.
use super::*;
use pulse::{
    command::Location,
    solution::staleness::Staleness,
    verification::{CheckResult, FrozenSample, Task},
};

mod decision;
mod record;
mod stale;
#[cfg(test)]
mod tests;
mod view;
pub(super) use decision::{document_page, sample_page};
pub(super) use view::{made, name_field, show};

const FIX: &str = "workbench-problems-fix";

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Family {
    Record,
    Decision,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Point {
    Experiment {
        experiment: String,
        view: String,
        sample: String,
    },
    Document {
        document: String,
        sample: String,
    },
}

impl Point {
    pub(super) fn freeze(&self, w: &SolutionView) -> Result<FrozenSample> {
        match self {
            Self::Experiment {
                experiment,
                view,
                sample,
            } => FrozenSample::from_experiment(w, experiment, view, sample),
            Self::Document { document, sample } => {
                FrozenSample::from_workspace(w, document, sample)
            }
        }
    }

    /// Whether a local check of this point with the current inputs is already stored.
    fn queued(&self, w: &SolutionView, tasks: &[Task], staleness: Option<&Staleness>) -> bool {
        tasks
            .iter()
            .filter(|task| ours(w, &task.target))
            .any(|task| match self {
                Self::Experiment {
                    experiment, sample, ..
                } => w.view.experiments.get(experiment).is_some_and(|current| {
                    task.target.experiment().is_some_and(|frozen| {
                        let pin = &frozen.selection;
                        pin.experiment == *experiment
                            && pin.sample == *sample
                            && pin.manifest_hash == current.manifest.hash
                            && pin.dataset_hash == current.dataset.hash
                    })
                }),
                Self::Document { document, sample } => {
                    task.target.document_key() == Some(document.as_str())
                        && task.target.sample() == sample
                        && staleness.is_some()
                        && old_results::outdated(staleness, &task.id).is_none()
                }
            })
    }
}

#[derive(Clone, Debug)]
pub(super) enum Act {
    Open(Page),
    Setup(TreeTarget),
    Queue(Point),
    Draft(Point),
    /// The claim page's draft form for the current location.
    Narrow,
    /// The stored record of this check task, shown in place.
    OldResult(String),
}

#[derive(Clone, Debug)]
pub(super) struct Offer {
    pub id: &'static str,
    pub label: String,
    pub effect: String,
    /// The reason it cannot be done now, when it cannot.
    pub act: std::result::Result<Act, String>,
}

#[derive(Clone, Debug)]
pub(super) struct Row {
    pub id: String,
    pub family: Family,
    pub title: String,
    pub detail: String,
    pub page: std::result::Result<Page, String>,
    pub links: Vec<(String, Page)>,
    pub actions: Vec<Offer>,
    /// Empty when the row concerns the lab as a whole.
    pub projects: BTreeSet<String>,
}

pub(super) fn collect(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    l: Lang,
) -> Vec<Row> {
    let mut rows = Vec::new();
    record::collect(&mut rows, w, l);
    decision::collect(&mut rows, w, tasks, staleness, l);
    stale::collect(&mut rows, w, tasks, staleness, l);
    rows
}

/// Record issues and items that need a decision, in that order.
pub(super) fn counts(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
) -> (usize, usize) {
    let rows = collect(w, tasks, staleness, Lang(false));
    let record = rows.iter().filter(|r| r.family == Family::Record).count();
    (record, rows.len() - record)
}

/// Open the action list of the chosen row on the next frame the panel is drawn.
pub(super) fn offer_fixes(ctx: &egui::Context) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique(FIX), true));
}

fn offer(id: &'static str, label: &str, effect: &str, act: Option<Act>, reason: &str) -> Offer {
    Offer {
        id,
        label: label.into(),
        effect: effect.into(),
        act: act.ok_or_else(|| reason.into()),
    }
}

fn uses(w: &SolutionView, l: Lang, target: &TreeTarget) -> Offer {
    let page = match explorer::dispatch(w, target, explorer::Action::Uses) {
        Some(explorer::Dispatch::Page(page)) => Some(Act::Open(page)),
        _ => None,
    };
    offer(
        "uses",
        l.t("Where is this used?", "Gdzie to jest używane?"),
        l.t(
            "Shows the known links. Changes nothing.",
            "Pokazuje znane powiązania. Niczego nie zmienia.",
        ),
        page,
        l.t("No other use is known", "Nie jest znane inne użycie"),
    )
}

fn setup(w: &SolutionView, l: Lang, target: Option<TreeTarget>, reason: &str) -> Offer {
    let act = target
        .filter(|target| explorer::dispatch(w, target, explorer::Action::Setup).is_some())
        .map(Act::Setup);
    offer(
        "setup",
        l.t("Choose the folder in Setup", "Wskaż folder w Konfiguracji"),
        l.t(
            "Opens Setup. Your files are not changed.",
            "Otwiera Konfigurację. Pliki pozostają bez zmian.",
        ),
        act,
        reason,
    )
}

fn review(l: Lang, node: &str) -> Offer {
    let location = Location {
        node: node.into(),
        ..Default::default()
    };
    offer(
        "review",
        l.t("Open To review", "Otwórz Do oceny"),
        l.t(
            "Opens the judgements page. Nothing is saved from here.",
            "Otwiera stronę ocen. Stąd nic nie jest zapisywane.",
        ),
        Some(Act::Open(Page::Workspace(PageKind::Review, location))),
        "",
    )
}

fn narrow(l: Lang) -> Offer {
    offer(
        "narrow",
        l.t("Narrow the claim (as a draft)", "Zawęź tezę (jako szkic)"),
        l.t(
            "Opens the claim draft form. Check the project there; the published claim is not changed.",
            "Otwiera formularz szkicu tezy. Sprawdź w nim projekt; opublikowana teza się nie zmienia.",
        ),
        Some(Act::Narrow),
        "",
    )
}

/// The local check and the claim draft both start from the exact point.
fn from_point(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    l: Lang,
    point: Option<Point>,
) -> [Offer; 2] {
    let absent = l.t(
        "No current view contains this point",
        "Żaden bieżący widok nie zawiera tego punktu",
    );
    let (check, reason) = match (&point, tasks) {
        (None, _) => (None, absent),
        (Some(_), None) => (
            None,
            l.t(
                "No local check database is open",
                "Nie otwarto lokalnej bazy sprawdzeń",
            ),
        ),
        (Some(point), Some(tasks)) if point.queued(w, tasks, staleness) => (
            None,
            l.t(
                "This point with these inputs is already in the local check list",
                "Ten punkt z tymi danymi jest już na liście sprawdzeń",
            ),
        ),
        (Some(point), Some(_)) => (Some(Act::Queue(point.clone())), ""),
    };
    [
        offer(
            "queue",
            l.t(
                "Queue a local check of this point",
                "Dodaj lokalne sprawdzenie punktu",
            ),
            l.t(
                "Adds it to the local check list. Nothing runs until you run it.",
                "Dodaje pozycję do listy sprawdzeń. Nic się nie liczy, dopóki tego nie uruchomisz.",
            ),
            check,
            reason,
        ),
        offer(
            "draft",
            l.t(
                "Start a claim draft with this point",
                "Zacznij szkic tezy z tym punktem",
            ),
            l.t(
                "Opens the draft with this point attached. No claim text is written for you.",
                "Otwiera szkic z dołączonym punktem. Treści tezy nikt nie pisze za ciebie.",
            ),
            point.map(Act::Draft),
            absent,
        ),
    ]
}

fn ours(w: &SolutionView, target: &FrozenSample) -> bool {
    target.lab() == w.manifest.lab_id && target.solution() == w.manifest.solution_id
}
