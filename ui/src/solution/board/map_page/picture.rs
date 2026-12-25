//! The map drawn: the data, the runs that read them, the results and the claim.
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
        },
        Thing {
            id: claim.alias.clone(),
            caption: format!("{} {}", l.t("version", "wersja"), claim.revision),
            ink: Ink::Claim,
            icon: crate::icons::of(crate::icons::Thing::Claim),
            at: egui::pos2(710.0, MIDDLE),
            page: Some(Page::Claim(key.clone())),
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
    let nodes: Vec<_> = things
        .iter()
        .map(|thing| Node {
            id: &thing.id,
            caption: &thing.caption,
            ink: thing.ink,
            icon: thing.icon,
            at: thing.at,
        })
        .collect();
    let edges: Vec<_> = links
        .iter()
        .map(|link| Edge {
            from: link.from,
            to: link.to,
            label: &link.label,
            side: link.side,
        })
        .collect();
    let picked = look::graph(
        ui,
        &experiment.id,
        &Graph {
            nodes: &nodes,
            edges: &edges,
            chosen: Some(Picked::Node(CLAIM)),
            fit: l.t("Fit", "Dopasuj"),
        },
    );
    // Only the kinds that are on this map.
    let kinds = [
        (Ink::Data, l.t("Data set", "Zbiór danych")),
        (Ink::Run, l.t("Run", "Przebieg")),
        (Ink::Finding, l.t("Result", "Wynik")),
        (Ink::Conflict, l.t("Result that disagrees", "Wynik przeciw")),
        (Ink::Claim, l.t("Claim", "Teza")),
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
