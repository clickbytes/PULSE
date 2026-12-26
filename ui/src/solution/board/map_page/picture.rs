//! The map drawn: the experiment, the data, the runs that read them, the results, the claim and
//! what the claim tests.
use super::*;
use crate::icons::Icon;
use crate::solution::look::{self, Edge, Graph, Ink, Node, Picked, Side};

struct Thing {
    id: String,
    caption: String,
    ink: Ink,
    icon: Icon,
    at: egui::Pos2,
    page: Option<Page>,
    /// Why there is no page, where more is known than that.
    reason: Option<&'static str>,
}

struct Link {
    from: usize,
    to: usize,
    label: String,
    side: Side,
    page: Option<Page>,
}

const DATA: usize = 0;
const CLAIM: usize = 1;
const MIDDLE: f32 = 227.0;
/// The line of the experiment and the hypothesis, above everything else.
const TOP: f32 = 38.0;
/// Under the claim, for a second hypothesis.
const BOTTOM: f32 = 375.0;

/// The experiment above the data, with a line to each run. A map with no run has none.
fn add_experiment(
    b: &Board<'_>,
    experiment: &Experiment,
    things: &mut Vec<Thing>,
    links: &mut Vec<Link>,
) {
    let runs: Vec<_> = (0..things.len())
        .filter(|at| things[*at].ink == Ink::Run)
        .collect();
    if runs.is_empty() {
        return;
    }
    let target = TreeTarget::Experiment(experiment.id.clone());
    let from = things.len();
    things.push(Thing {
        id: super::experiment_id(experiment).to_owned(),
        caption: explorer::naming(b.w, &target)
            .name
            .unwrap_or_default()
            .to_owned(),
        ink: Ink::Experiment,
        icon: crate::icons::of(crate::icons::Thing::Experiment),
        at: egui::pos2(90.0, TOP),
        page: explorer::open_page(b.w, &target),
        reason: None,
    });
    for to in runs {
        links.push(Link {
            from,
            to,
            label: b.l.t("describes", "opisuje").to_owned(),
            side: Side::Plain,
            page: things[to].page.clone(),
        });
    }
}

/// What the claim tests: above the claim, a second one under it, further ones to the left.
fn add_hypotheses(
    b: &Board<'_>,
    experiment: &Experiment,
    things: &mut Vec<Thing>,
    links: &mut Vec<Link>,
) {
    for (index, target) in super::tested(experiment).into_iter().enumerate() {
        let page = super::tested_page(b.w, experiment, target);
        let written = super::written(b.w, experiment, target).is_some();
        let caption = match written {
            true => "",
            false => b.l.t("not written down", "nie zapisana"),
        };
        let reason = (!written).then(|| {
            b.l.t(
                "Not written down: the history only names it, so there is no page to open.",
                "Nie ma zapisu: historia tylko to wymienia, więc nie ma strony do otwarcia.",
            )
        });
        let x = 710.0 - 105.0 * (index / 2) as f32;
        let y = if index % 2 == 0 { TOP } else { BOTTOM };
        let to = things.len();
        things.push(Thing {
            id: target.to_owned(),
            caption: caption.to_owned(),
            ink: Ink::Question,
            icon: crate::icons::of(crate::icons::Thing::Hypothesis),
            at: egui::pos2(x, y),
            page: page.clone(),
            reason,
        });
        links.push(Link {
            from: CLAIM,
            to,
            label: b.l.t("tests", "testuje").to_owned(),
            side: Side::Plain,
            page,
        });
    }
}

/// Why a thing opens nothing when it is clicked. A thing with a page has no such words.
fn closed(l: Lang, thing: &Thing) -> Option<&'static str> {
    if thing.page.is_some() {
        return None;
    }
    let plain = l.t("There is no page to open.", "Nie ma strony do otwarcia.");
    Some(thing.reason.unwrap_or(plain))
}

/// The switch above the drawing. Kept while the window is open, like zoom and pan.
fn neighbours_only(b: &Board<'_>, ui: &mut Ui, experiment: &Experiment) -> bool {
    let l = b.l;
    let base = ui.make_persistent_id(("map-neighbours", &experiment.id));
    let mut only: bool = ui.data(|data| data.get_temp(base)).unwrap_or_default();
    let words = if only {
        l.t("Show all", "Pokaż wszystko")
    } else {
        l.t("Direct neighbours only", "Tylko bezpośrednie sąsiedztwo")
    };
    if look::toggle_button(ui, words, only).clicked() {
        only = !only;
        ui.data_mut(|data| data.insert_temp(base, only));
    }
    only
}

/// Keeps the claim and what is joined to it, and numbers the links again. Returns where the
/// claim stands now.
fn keep_neighbours(things: &mut Vec<Thing>, links: &mut Vec<Link>) -> usize {
    links.retain(|link| link.from == CLAIM || link.to == CLAIM);
    let kept: Vec<bool> = (0..things.len())
        .map(|at| at == CLAIM || links.iter().any(|link| link.from == at || link.to == at))
        .collect();
    let now = |old: usize| kept[..old].iter().filter(|kept| **kept).count();
    for link in links.iter_mut() {
        link.from = now(link.from);
        link.to = now(link.to);
    }
    let claim = now(CLAIM);
    let mut keep = kept.iter();
    things.retain(|_| keep.next() == Some(&true));
    claim
}

pub(super) fn draw(b: &mut Board<'_>, ui: &mut Ui, experiment: &Experiment, paths: &[Path]) {
    let l = b.l;
    let key = ClaimKey::new(experiment);
    let claim = &experiment.evaluation.claim;
    let file = experiment
        .dataset
        .path
        .rsplit('/')
        .next()
        .unwrap_or(&experiment.dataset.path);
    let mut things = vec![
        Thing {
            id: experiment.evaluation.dataset.alias.clone(),
            caption: file.to_owned(),
            ink: Ink::Data,
            icon: crate::icons::of(crate::icons::Thing::Data),
            at: egui::pos2(90.0, MIDDLE),
            page: explorer::open_page(b.w, &TreeTarget::Dataset(experiment.id.clone())),
            reason: None,
        },
        Thing {
            id: claim.alias.clone(),
            caption: format!("{} {}", l.t("version", "wersja"), claim.revision),
            ink: Ink::Claim,
            icon: crate::icons::of(crate::icons::Thing::Claim),
            at: egui::pos2(710.0, MIDDLE),
            page: Some(Page::Claim(key.clone())),
            reason: None,
        },
    ];
    let mut links = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        let y = 455.0 * (index + 1) as f32 / (paths.len() + 1) as f32;
        let supports = path.role == "supports";
        let page = Some(Page::Finding(key.clone(), path.finding.clone()));
        let finding = things.len();
        things.push(Thing {
            id: path.finding.clone(),
            caption: path.qualification.clone(),
            ink: if supports {
                Ink::Finding
            } else {
                Ink::Conflict
            },
            icon: if supports {
                crate::icons::of(crate::icons::Thing::Result)
            } else {
                Icon::Conflicts
            },
            at: egui::pos2(500.0, y),
            page: page.clone(),
            reason: None,
        });
        let from = match &path.run {
            Some((run, points, to_run)) => {
                if let Some(at) = things.iter().position(|thing| thing.id == *run) {
                    at
                } else {
                    let at = things.len();
                    things.push(Thing {
                        id: run.clone(),
                        caption: format!("{points} {}", l.t("points", "punktów")),
                        ink: Ink::Run,
                        icon: crate::icons::of(crate::icons::Thing::Run),
                        at: egui::pos2(290.0, y),
                        page: Some(to_run.clone()),
                        reason: None,
                    });
                    // The run is listed only when its view is one of this data set.
                    links.push(Link {
                        from: DATA,
                        to: at,
                        label: l.t("read by", "czytany przez").to_owned(),
                        side: Side::Plain,
                        page: Some(to_run.clone()),
                    });
                    at
                }
            }
            None => DATA,
        };
        // A run's record names its result. Without the run the line only keeps the result on the
        // map, so it says nothing.
        let gave = match path.run {
            Some(_) => l.t("gave", "dał"),
            None => "",
        };
        links.push(Link {
            from,
            to: finding,
            label: gave.to_owned(),
            side: Side::Plain,
            page: page.clone(),
        });
        links.push(Link {
            from: finding,
            to: CLAIM,
            label: super::role_words(l, &path.role).to_owned(),
            side: if supports { Side::For } else { Side::Against },
            page,
        });
    }
    add_experiment(b, experiment, &mut things, &mut links);
    add_hypotheses(b, experiment, &mut things, &mut links);
    let centre = if neighbours_only(b, ui, experiment) {
        keep_neighbours(&mut things, &mut links)
    } else {
        CLAIM
    };
    let nodes: Vec<_> = things
        .iter()
        .map(|thing| Node {
            id: &thing.id,
            caption: &thing.caption,
            ink: thing.ink,
            icon: thing.icon,
            at: thing.at,
            closed: closed(l, thing),
        })
        .collect();
    let edges: Vec<_> = links
        .iter()
        .map(|link| Edge {
            from: link.from,
            to: link.to,
            label: &link.label,
            side: link.side,
            opens: link.page.is_some(),
            // A line with no page of its own says what the thing it leads to says.
            closed: match link.page {
                Some(_) => None,
                None => closed(l, &things[link.to]),
            },
        })
        .collect();
    let picked = look::graph(
        ui,
        &experiment.id,
        &Graph {
            nodes: &nodes,
            edges: &edges,
            chosen: Some(Picked::Node(centre)),
            fit: l.t("Fit", "Dopasuj"),
        },
    );
    // Only the kinds that are on this map.
    let kinds = [
        (Ink::Experiment, l.t("Experiment", "Eksperyment")),
        (Ink::Data, l.t("Data set", "Zbiór danych")),
        (Ink::Run, l.t("Run", "Przebieg")),
        (Ink::Finding, l.t("Result", "Wynik")),
        (Ink::Conflict, l.t("Result that disagrees", "Wynik przeciw")),
        (Ink::Claim, l.t("Claim", "Teza")),
        (Ink::Question, l.t("Hypothesis", "Hipoteza")),
    ];
    let present: Vec<_> = kinds
        .into_iter()
        .filter(|(ink, _)| things.iter().any(|thing| thing.ink == *ink))
        .collect();
    look::legend::dots(ui, &present);
    if let Some((what, id)) = picked {
        let page = match what {
            Picked::Node(i) => things[i].page.clone(),
            Picked::Edge(i) => links[i].page.clone(),
        };
        if let Some(page) = page {
            b.page_out = Some((page, id));
        }
    }
}
