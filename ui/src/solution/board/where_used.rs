//! "Where is this used?" at the head of the Find panel, for the id of something in the lab.
use super::{lineage, workbench::ClaimKey, *};
use crate::icons::{self, Icon, Thing as Kinded};
use crate::solution::look::{sign::Sign, Ink};
use pulse::{
    solution::{
        experiment::{
            history::AuthoredRelation, lineage::AuthoredQuestion, Experiment, ExperimentRef,
        },
        staleness::Staleness,
    },
    verification::Task,
};

#[cfg(test)]
mod tests;
mod view;

use view::draw;
#[cfg(test)]
use view::summary;

#[derive(Debug)]
struct Item {
    sign: Sign,
    /// The picture of a kind of thing, drawn instead of the sign.
    icon: Option<Icon>,
    ink: Ink,
    name: String,
    second: String,
    /// Only a file says so.
    described: bool,
    open: Option<Page>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Group {
    Written,
    Links,
    Attention,
    Checks,
}

struct Found {
    /// The id as the files write it.
    id: String,
    project: String,
    /// Only the groups that hold something.
    groups: Vec<(Group, Vec<Item>)>,
    /// The same id in other projects: the project and where its own one opens.
    others: Vec<(String, Option<Page>)>,
}

/// One thing that carries the typed id.
enum Thing<'a> {
    Claim(&'a Experiment),
    Finding(&'a Experiment, &'a str),
    Dataset(&'a Experiment),
    Experiment(&'a Experiment),
    Run(&'a Experiment, &'a str),
    Record(&'a str),
    /// A hypothesis no record writes down: its project and id.
    Hypothesis(&'a str, &'a str),
    /// The first experiment of a project that asks the question.
    Question(&'a ExperimentRef),
}

fn asked(reference: &ExperimentRef) -> Option<&AuthoredQuestion> {
    reference.lineage.as_ref()?.question.as_ref()
}

/// The claims of one project that the history files say test `id`, each with what they say.
fn testing<'a>(
    w: &'a SolutionView,
    node: &'a str,
    id: &'a str,
) -> impl Iterator<Item = (&'a Experiment, &'a AuthoredRelation)> + 'a {
    w.view
        .experiments
        .values()
        .filter(move |exp| exp.node == node)
        .flat_map(move |exp| {
            map_page::test_relations(exp)
                .filter(move |relation| relation.target == id)
                .map(move |relation| (exp, relation))
        })
}

impl<'a> Thing<'a> {
    fn node(&self, w: &'a SolutionView) -> &'a str {
        match self {
            Self::Claim(exp)
            | Self::Finding(exp, _)
            | Self::Dataset(exp)
            | Self::Experiment(exp)
            | Self::Run(exp, _) => &exp.node,
            Self::Record(key) => w.view.documents.get(*key).map_or("", |doc| &doc.node),
            Self::Hypothesis(node, _) => node,
            Self::Question(reference) => &reference.node,
        }
    }

    fn id(&self, w: &'a SolutionView) -> &'a str {
        match self {
            Self::Claim(exp) => &exp.evaluation.claim.alias,
            Self::Finding(_, id) | Self::Run(_, id) | Self::Hypothesis(_, id) => id,
            Self::Dataset(exp) => &exp.evaluation.dataset.alias,
            Self::Experiment(exp) => &exp.id,
            Self::Record(key) => w.view.documents.get(*key).map_or(key, |doc| &doc.id),
            Self::Question(reference) => asked(reference).map_or("", |question| &question.id),
        }
    }

    fn page(&self, w: &SolutionView) -> Option<Page> {
        let target = match self {
            Self::Claim(exp) => TreeTarget::Claim(ClaimKey::new(exp)),
            Self::Finding(exp, id) => TreeTarget::Finding(ClaimKey::new(exp), (*id).into()),
            Self::Dataset(exp) => TreeTarget::Dataset(exp.id.clone()),
            Self::Experiment(exp) => TreeTarget::Experiment(exp.id.clone()),
            Self::Run(exp, id) => return run_page(exp, id),
            Self::Record(key) => TreeTarget::Document((*key).into()),
            Self::Hypothesis(node, id) => {
                let (exp, _) = testing(w, node, id).next()?;
                TreeTarget::Claim(ClaimKey::new(exp))
            }
            Self::Question(reference) => TreeTarget::Question(reference.id.clone()),
        };
        explorer::open_page(w, &target)
    }
}

fn run_page(exp: &Experiment, id: &str) -> Option<Page> {
    lineage::experiment_runs(exp)
        .find(|(run, _)| run.id == id)
        .map(|(_, target)| Page::Run(ClaimKey::new(exp), target))
}

/// Every thing of that id, in the order of the lab file's projects.
fn things<'a>(w: &'a SolutionView, typed: &str) -> Vec<Thing<'a>> {
    let is = |id: &str| id.eq_ignore_ascii_case(typed);
    let mut things = Vec::new();
    for exp in w.view.experiments.values() {
        if is(&exp.evaluation.claim.alias) {
            things.push(Thing::Claim(exp));
        }
        if let Some(relation) = lineage::claim_findings(exp).find(|r| is(&r.source)) {
            things.push(Thing::Finding(exp, &relation.source));
        }
        if is(&exp.evaluation.dataset.alias) {
            things.push(Thing::Dataset(exp));
        }
        if is(&exp.id) {
            things.push(Thing::Experiment(exp));
        }
        if let Some((run, _)) = lineage::experiment_runs(exp).find(|(run, _)| is(&run.id)) {
            things.push(Thing::Run(exp, &run.id));
        }
        // A written one is found below, as the record it is.
        if let Some(id) = map_page::tested(exp).into_iter().find(|id| is(id)) {
            let listed = things
                .iter()
                .any(|thing| matches!(thing, Thing::Hypothesis(node, _) if *node == exp.node));
            if !listed && map_page::written(w, exp, id).is_none() {
                things.push(Thing::Hypothesis(&exp.node, id));
            }
        }
    }
    for reference in &w.manifest.experiments {
        let listed = things
            .iter()
            .any(|thing| matches!(thing, Thing::Question(held) if held.node == reference.node));
        // A question written down as a record is found below, as that record.
        let written = w
            .view
            .documents
            .values()
            .any(|doc| doc.node == reference.node && is(&doc.id));
        if !listed && !written && asked(reference).is_some_and(|question| is(&question.id)) {
            things.push(Thing::Question(reference));
        }
    }
    for (key, doc) in &w.view.documents {
        if is(&doc.id) {
            things.push(Thing::Record(key));
        }
    }
    let order = |node: &str| w.manifest.nodes.iter().position(|held| held.id == node);
    things.sort_by_key(|thing| order(thing.node(w)));
    things
}

fn project(l: Lang, w: &SolutionView, node: &str) -> String {
    explorer::title(l, w, &TreeTarget::Study(node.into()))
}

/// Whether a sentence names the id as a word of its own.
fn names(text: &str, id: &str) -> bool {
    text.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
        .any(|word| word == id)
}

fn claim_name(l: Lang, exp: &Experiment) -> String {
    let claim = &exp.evaluation.claim;
    format!("{} {}", l.t("claim", "teza"), claim.alias)
}

fn result_relation(l: Lang, exp: &Experiment, finding: &str, role: &str) -> String {
    let verb = match role {
        "supports" => l.t("supports", "wspiera"),
        "challenges" => l.t("disagrees with", "nie zgadza się z"),
        _ => l.t("is linked to", "łączy się z"),
    };
    format!(
        "{} {finding} {verb} {}",
        l.t("Result", "Wynik"),
        claim_name(l, exp)
    )
}

fn relation_sign(role: &str) -> (Sign, Ink) {
    match role {
        "supports" => (Sign::Within, Ink::Green),
        "challenges" => (Sign::Above, Ink::Rose),
        _ => (Sign::Declared, Ink::Muted),
    }
}

fn run_item(l: Lang, exp: &Experiment, id: &str, view: &str, finding: &str) -> Item {
    Item {
        sign: Sign::Declared,
        icon: None,
        ink: Ink::Muted,
        name: format!(
            "{} {id} {} {finding}",
            l.t("Run", "Przebieg"),
            l.t("gave result", "dał wynik")
        ),
        second: format!("{} {view}", l.t("view", "widok")),
        described: true,
        open: run_page(exp, id),
    }
}

/// Where the thing itself is written.
fn written(l: Lang, w: &SolutionView, thing: &Thing<'_>) -> Item {
    let description = l.t("in the description file", "w pliku opisu");
    let history = l.t("in the history file", "w pliku historii");
    let id = thing.id(w);
    let (name, second) = match thing {
        Thing::Claim(exp) => (
            format!(
                "{} {id}, {} {} · {}",
                l.t("Claim", "Teza"),
                l.t("version", "wersja"),
                exp.evaluation.claim.revision,
                l.t("text", "treść")
            ),
            description.to_owned(),
        ),
        Thing::Finding(..) => (
            format!("{} {id}", l.t("Result", "Wynik")),
            history.to_owned(),
        ),
        Thing::Dataset(exp) => (
            format!(
                "{} {id} · {}",
                l.t("Data set", "Zbiór danych"),
                exp.dataset.path
            ),
            description.to_owned(),
        ),
        Thing::Experiment(exp) => (
            format!("{} {id}", l.t("Experiment", "Eksperyment")),
            exp.manifest.path.clone(),
        ),
        Thing::Run(..) => (
            format!("{} {id}", l.t("Run", "Przebieg")),
            history.to_owned(),
        ),
        Thing::Record(key) => (
            id.to_owned(),
            w.view
                .documents
                .get(*key)
                .map_or_else(String::new, |doc| format!("{}/{}", doc.repo, doc.path)),
        ),
        Thing::Hypothesis(..) => (
            format!("{} {id}", l.t("Hypothesis", "Hipoteza")),
            l.t(
                "named in the history file, not written down",
                "wymieniona w pliku historii, nie zapisana",
            )
            .to_owned(),
        ),
        Thing::Question(reference) => (
            format!("{} {id}", l.t("Question", "Pytanie")),
            asked(reference).map_or_else(String::new, |question| question.text.clone()),
        ),
    };
    let (icon, ink) = match thing {
        Thing::Claim(_) => (Kinded::Claim, Ink::Claim),
        Thing::Finding(..) => (Kinded::Result, Ink::Finding),
        Thing::Dataset(_) => (Kinded::Data, Ink::Data),
        Thing::Experiment(_) => (Kinded::Experiment, Ink::Experiment),
        Thing::Run(..) => (Kinded::Run, Ink::Run),
        Thing::Record(_) => (Kinded::File, Ink::Other),
        Thing::Hypothesis(..) => (Kinded::Hypothesis, Ink::Question),
        Thing::Question(_) => (Kinded::Question, Ink::Question),
    };
    Item {
        sign: Sign::Info,
        icon: Some(icons::of(icon)),
        ink,
        name,
        second,
        described: matches!(thing, Thing::Hypothesis(..)),
        open: thing.page(w),
    }
}

fn links(l: Lang, w: &SolutionView, tasks: Option<&[Task]>, thing: &Thing<'_>) -> Vec<Item> {
    let mut items = Vec::new();
    let claim_item = |exp: &Experiment, name: String, second: String| Item {
        sign: Sign::Declared,
        icon: None,
        ink: Ink::Muted,
        name,
        second,
        described: true,
        open: Some(Page::Claim(ClaimKey::new(exp))),
    };
    let tests_item = |exp: &Experiment, relation: &AuthoredRelation| {
        let name = format!(
            "{} {} {} {}",
            l.t("Claim", "Teza"),
            exp.evaluation.claim.alias,
            l.t("tests", "testuje"),
            relation.target
        );
        let mut item = claim_item(exp, name, relation.qualification.clone());
        item.icon = Some(Icon::Branch);
        item
    };
    // The experiments of a project that ask the question of that id, each with its claim.
    let asking_items = |items: &mut Vec<Item>, node: &str, id: &str| {
        let asking = w.manifest.experiments.iter().filter(|reference| {
            reference.node == node
                && asked(reference).is_some_and(|question| question.id.eq_ignore_ascii_case(id))
        });
        for reference in asking {
            let target = TreeTarget::Experiment(reference.id.clone());
            items.push(Item {
                sign: Sign::Declared,
                icon: None,
                ink: Ink::Muted,
                name: format!("{} {}", l.t("Experiment", "Eksperyment"), reference.id),
                second: l.t("asks this question", "stawia to pytanie").into(),
                described: true,
                open: explorer::open_page(w, &target),
            });
            if let Some(exp) = w.view.experiments.get(&reference.id) {
                let claim = &exp.evaluation.claim;
                let name = format!("{} {}", l.t("Claim", "Teza"), claim.alias);
                items.push(claim_item(exp, name, claim.text.clone()));
            }
        }
    };
    match thing {
        Thing::Claim(exp) => {
            let key = ClaimKey::new(exp);
            for relation in lineage::claim_findings(exp) {
                let (sign, ink) = relation_sign(&relation.role);
                let target = TreeTarget::Finding(key.clone(), relation.source.clone());
                items.push(Item {
                    sign,
                    icon: None,
                    ink,
                    name: result_relation(l, exp, &relation.source, &relation.role),
                    second: relation.qualification.clone(),
                    described: true,
                    open: explorer::open_page(w, &target),
                });
            }
            if let Some(summary) = claim_page::summary(w, tasks, &key) {
                for (name, qualification, written) in summary.tests {
                    let words = format!(
                        "{} {} {} {name}",
                        l.t("Claim", "Teza"),
                        summary.alias,
                        l.t("is tested by", "jest sprawdzana przez")
                    );
                    let second = if written {
                        qualification
                    } else {
                        format!(
                            "{qualification} · {}",
                            l.t("not written down", "nie zapisano")
                        )
                    };
                    let mut item = claim_item(exp, words, second);
                    item.icon = Some(Icon::Branch);
                    items.push(item);
                }
            }
        }
        Thing::Finding(exp, finding) => {
            for relation in lineage::claim_findings(exp).filter(|r| r.source == *finding) {
                let (sign, ink) = relation_sign(&relation.role);
                let name = result_relation(l, exp, finding, &relation.role);
                let mut item = claim_item(exp, name, relation.qualification.clone());
                (item.sign, item.ink) = (sign, ink);
                items.push(item);
            }
            for (run, _) in lineage::experiment_runs(exp).filter(|(run, _)| run.finding == *finding)
            {
                items.push(run_item(l, exp, &run.id, &run.view, finding));
            }
        }
        Thing::Dataset(exp) | Thing::Experiment(exp) => {
            let claim = &exp.evaluation.claim;
            let name = format!(
                "{} {} {} {} {}",
                l.t("Claim", "Teza"),
                claim.alias,
                l.t("is measured on", "jest mierzona na"),
                l.t("data set", "zbiorze danych"),
                exp.evaluation.dataset.alias
            );
            items.push(claim_item(exp, name, claim.text.clone()));
            for (run, _) in lineage::experiment_runs(exp) {
                items.push(run_item(l, exp, &run.id, &run.view, &run.finding));
            }
        }
        Thing::Run(exp, id) => {
            for (run, _) in lineage::experiment_runs(exp).filter(|(run, _)| run.id == *id) {
                items.push(run_item(l, exp, &run.id, &run.view, &run.finding));
            }
        }
        Thing::Record(key) => {
            let Some(doc) = w.view.documents.get(*key) else {
                return items;
            };
            for mention in doc.links.values() {
                let pulse::solution::Mention::Resolved { key: to } = mention else {
                    continue;
                };
                let target = TreeTarget::Document(to.clone());
                items.push(Item {
                    sign: Sign::Declared,
                    icon: None,
                    ink: Ink::Muted,
                    name: explorer::title(l, w, &target),
                    second: l.t("mentioned in it", "wspomniane w nim").into(),
                    described: true,
                    open: explorer::open_page(w, &target),
                });
            }
            for (exp, relation) in testing(w, &doc.node, &doc.id) {
                items.push(tests_item(exp, relation));
            }
            asking_items(&mut items, &doc.node, &doc.id);
        }
        Thing::Hypothesis(node, id) => {
            for (exp, relation) in testing(w, node, id) {
                items.push(tests_item(exp, relation));
            }
        }
        Thing::Question(first) => asking_items(&mut items, &first.node, thing.id(w)),
    }
    items
}

/// The rows of the check queue that are about the thing.
fn checks(
    l: Lang,
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    thing: &Thing<'_>,
) -> Vec<Item> {
    let scope = w.manifest.scope(thing.node(w));
    let views: Vec<&str> = match thing {
        Thing::Finding(exp, id) => lineage::experiment_runs(exp)
            .filter(|(run, _)| run.finding == *id)
            .map(|(run, _)| run.view.as_str())
            .collect(),
        Thing::Run(exp, id) => lineage::experiment_runs(exp)
            .filter(|(run, _)| run.id == *id)
            .map(|(run, _)| run.view.as_str())
            .collect(),
        _ => Vec::new(),
    };
    checks_overview::collect(w, tasks, &scope, staleness)
        .into_iter()
        .filter(|row| match thing {
            Thing::Claim(exp) => row
                .claim
                .as_ref()
                .is_some_and(|(alias, _)| *alias == exp.evaluation.claim.alias),
            Thing::Dataset(exp) | Thing::Experiment(exp) => row.group == exp.id,
            Thing::Finding(exp, _) | Thing::Run(exp, _) => {
                row.group == exp.id && row.view.as_deref().is_some_and(|v| views.contains(&v))
            }
            Thing::Record(key) => row.group == *key,
            // No row of the queue is about either.
            Thing::Hypothesis(..) | Thing::Question(_) => false,
        })
        .map(|row| {
            let (sign, ink) = row.status.sign();
            let subject = match (&row.local, &row.view) {
                (None, Some(view)) => format!("{} {view}", l.t("View", "Widok")),
                _ => row.subject(l),
            };
            Item {
                sign,
                icon: None,
                ink,
                name: format!("{subject} · {}", row.status.word(l)),
                second: row.result(l),
                described: false,
                open: row.open.clone(),
            }
        })
        .collect()
}

fn find(
    l: Lang,
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    current: &str,
    typed: &str,
) -> Option<Found> {
    let mut things = things(w, typed);
    if things.is_empty() {
        return None;
    }
    // The open project's own one, else the first of the lab file.
    let chosen = things.iter().position(|thing| thing.node(w) == current);
    let thing = things.remove(chosen.unwrap_or(0));
    let (id, node) = (thing.id(w), thing.node(w));
    let attention = problems::collect(w, tasks, staleness, l)
        .into_iter()
        .filter(|row| row.projects.is_empty() || row.projects.contains(node))
        .filter(|row| names(&row.title, id) || names(&row.detail, id))
        .map(|row| Item {
            sign: Sign::Warning,
            icon: None,
            ink: Ink::Amber,
            name: row.title,
            second: row.detail,
            described: row.declared,
            open: row.page.ok(),
        })
        .collect();
    let groups = [
        (Group::Written, vec![written(l, w, &thing)]),
        (Group::Links, links(l, w, tasks, &thing)),
        (Group::Attention, attention),
        (Group::Checks, checks(l, w, tasks, staleness, &thing)),
    ]
    .into_iter()
    .filter(|(_, items)| !items.is_empty())
    .collect();
    let others = things
        .iter()
        .filter(|other| other.node(w) != node)
        .map(|other| (project(l, w, other.node(w)), other.page(w)))
        .collect();
    Some(Found {
        id: id.into(),
        project: project(l, w, node),
        groups,
        others,
    })
}

/// Draws nothing until the typed text is the id of something.
pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui, typed: &str) {
    let typed = typed.trim();
    if typed.is_empty() {
        return;
    }
    let (l, w) = (b.l, b.w);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let current = b.nav.current.node.as_str();
    let made = (
        problems::made(w, tasks, b.staleness, l),
        typed.to_owned(),
        current.to_owned(),
    );
    let staleness = b.staleness;
    let found = review_queue::kept(ui, egui::Id::unique("find-where-used"), made, || {
        find(l, w, tasks, staleness, current, typed)
    });
    let Some(found) = found.as_ref() else {
        return;
    };
    if let Some(open) = draw(ui, l, found) {
        b.page_out = Some(open);
    }
}
