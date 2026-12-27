use super::*;
use crate::solution::board::workbench::{ClaimKey, TreeTarget};
use crate::solution::workbench_palette::{command_shown, Action, Item, Shown};
use pulse::command::ExperimentFocus;

mod rows;

pub(in crate::solution::board) fn native_page(loc: &Location) -> Page {
    let kind = if loc.document.is_some() {
        PageKind::Record
    } else if loc.experiment.is_some() {
        PageKind::Data
    } else {
        PageKind::Project
    };
    Page::Workspace(kind, loc.clone())
}

pub(in crate::solution::board) fn context(
    w: &SolutionView,
    page: &Page,
    current: &Location,
) -> Location {
    let (key, run) = match page {
        Page::Workspace(_, loc) | Page::Sample(loc, _) | Page::Explorer(_, loc) => {
            return loc.clone()
        }
        Page::Review(key) => {
            return Location {
                node: key.node.clone(),
                ..Default::default()
            }
        }
        Page::Claim(key)
        | Page::ClaimCompare(key)
        | Page::ClaimImpact(key)
        | Page::Finding(key, _) => (key, None),
        Page::Run(key, target) => (key, Some(target)),
    };
    let experiment = key.resolve(w).and_then(|experiment| {
        if let Some(run) = run {
            return run.focus(experiment);
        }
        let current_focus = current
            .experiment
            .as_ref()
            .filter(|focus| current.node == key.node && focus.id == key.experiment);
        Some(current_focus.cloned().unwrap_or_else(|| ExperimentFocus {
            id: key.experiment.clone(),
            ..Default::default()
        }))
    });
    Location {
        node: key.node.clone(),
        experiment,
        ..Default::default()
    }
}

pub(in crate::solution::board) fn palette_items(
    w: &SolutionView,
    l: Lang,
    current: &Location,
    selected: &Page,
) -> Vec<Item> {
    let location = context(w, selected, current);
    let doc = location
        .document
        .as_ref()
        .and_then(|key| w.view.documents.get(key));
    let mut items: Vec<_> = PageKind::all()
        .filter(|kind| match kind {
            PageKind::Claim
            | PageKind::Impact
            | PageKind::Finding
            | PageKind::Run
            | PageKind::Object => selected.kind() == *kind,
            PageKind::Formula => false,
            PageKind::Project => w
                .manifest
                .nodes
                .iter()
                .any(|node| node.id == location.node && node.kind == Kind::Research),
            PageKind::Data => {
                location
                    .experiment
                    .as_ref()
                    .is_some_and(|e| !e.view.is_empty())
                    || doc.is_some_and(|d| d.measurement.is_some())
            }
            PageKind::Record | PageKind::Compare => doc.is_some(),
            _ => true,
        })
        .map(|kind| {
            let mut aliases = kind.title(Lang(!l.0)).to_owned();
            // Help stands in the list as a question; its words have to find it.
            if kind == PageKind::Help {
                for lang in [l, Lang(!l.0)] {
                    if let Some(shown) = page_shown(w, lang, kind) {
                        aliases = format!("{aliases} · {}", shown.label);
                    }
                }
            }
            Item {
                title: kind.title(l).into(),
                detail: String::new(),
                aliases,
                action: Action::OpenPage(kind),
                shown: page_shown(w, l, kind),
            }
        })
        .collect();
    items.extend(
        w.manifest
            .nodes
            .iter()
            .filter(|node| node.kind == Kind::Research)
            .map(|node| {
                let location = Location {
                    node: node.id.clone(),
                    ..Default::default()
                };
                Item {
                    title: node.name.clone(),
                    detail: l.t("Project", "Projekt").into(),
                    aliases: node.id.clone(),
                    action: Action::OpenProjected(Page::Workspace(PageKind::Project, location)),
                    shown: Some(rows::project(l, w, &node.id, &node.name)),
                }
            }),
    );
    items.extend(w.view.documents.iter().map(|(key, doc)| {
        let project = w
            .manifest
            .nodes
            .iter()
            .find(|node| node.id == doc.node)
            .map_or(doc.node.as_str(), |node| node.name.as_str());
        let title = doc.fields.get("title");
        Item {
            title: title.map_or_else(|| doc.id.clone(), |title| format!("{} · {title}", doc.id)),
            detail: format!("{project} · {} / {}", doc.repo, doc.path),
            aliases: key.clone(),
            action: Action::OpenDocument(key.clone()),
            shown: None,
        }
    }));
    // The project of the page in front, if it is one: with nothing typed only its claim is
    // offered to compare. A row left selected in the tree does not count.
    let front = w
        .manifest
        .nodes
        .iter()
        .find(|node| node.id == current.node && node.kind == Kind::Research)
        .map(|node| node.id.as_str());
    for experiment in w.view.experiments.values() {
        let project = w
            .manifest
            .nodes
            .iter()
            .find(|node| node.id == experiment.node)
            .map_or(experiment.node.as_str(), |node| node.name.as_str());
        let key = ClaimKey::new(experiment);
        let detail = format!("{project} · {} / {}", experiment.repo, experiment.id);
        let mut append = |page: Page| {
            let detail = match stands(l, experiment, &page) {
                Some(stands) => format!("{detail} · {stands}"),
                None => detail.clone(),
            };
            let mut shown = rows::page(l, experiment, &page);
            let mut aliases = format!("{} · {}", key.label(), page.kind().title(Lang(!l.0)));
            if let Some(shown) = &shown {
                aliases = format!("{aliases} · {}", shown.label);
            }
            // The tree shows the short name, so typing it has to find the row.
            let named = match &page {
                Page::Claim(key) => Some(TreeTarget::Claim(key.clone())),
                Page::Finding(key, id) => Some(TreeTarget::Finding(key.clone(), id.clone())),
                Page::Run(key, run) => Some(TreeTarget::Run(key.clone(), run.clone())),
                _ => None,
            };
            let name = named.and_then(|target| explorer::naming(w, &target).name);
            if let Some(name) = name {
                aliases = format!("{aliases} · {name}");
            }
            let compares = matches!(page, Page::ClaimCompare(_) | Page::ClaimImpact(_));
            let elsewhere = compares && front.is_some_and(|front| front != experiment.node);
            if let Some(shown) = &mut shown {
                shown.project = Some(project.to_owned());
                shown.name = name.map(str::to_owned);
                shown.elsewhere = elsewhere;
                shown.beside_twin = compares && !elsewhere && front.is_some();
                if let Some(about) = command_shown(&Action::OpenProjected(page.clone()), "", l) {
                    shown.about = about.about;
                }
            }
            items.push(Item {
                title: page.title(l, w),
                detail,
                aliases,
                action: Action::OpenProjected(page),
                shown,
            })
        };
        append(Page::Claim(key.clone()));
        // A first version has nothing to be compared with.
        if experiment.evaluation.claim.revision > 1 {
            append(Page::ClaimCompare(key.clone()));
        }
        append(Page::ClaimImpact(key.clone()));
        append(Page::Workspace(
            PageKind::Formula,
            formula::location(experiment),
        ));
        let mut findings = BTreeSet::new();
        for (run, target) in lineage::experiment_runs(experiment) {
            if findings.insert(&run.finding) {
                append(Page::Finding(key.clone(), run.finding.clone()));
            }
            append(Page::Run(key.clone(), target));
        }
    }
    items.extend(rows::records(w, l));
    items.extend(points(w, l));
    // The third entry: other words the line is found by, here for what the settings page holds.
    for (english, polish, also, action) in [
        (
            "Settings",
            "Ustawienia",
            " theme appearance motyw wygląd",
            Action::OpenSettings,
        ),
        ("Check again", "Sprawdź ponownie", "", Action::Reload),
    ] {
        let title = l.t(english, polish);
        items.push(Item {
            title: title.into(),
            detail: String::new(),
            aliases: format!("{}{also}", l.t(polish, english)),
            shown: command_shown(&action, title, l),
            action,
        });
    }
    // Stable: the order inside a group stays as pushed above.
    items.sort_by_key(|item| list_group(w, item));
    let projects: BTreeSet<_> = w.view.experiments.values().map(|e| &e.node).collect();
    name_project_of_twins(&mut items, front.is_none() && projects.len() > 1);
    items
}

/// The project stays on a row only when another row would read the same without it. A
/// comparison or narrowing also keeps it when rows of several projects are listed together
/// (`all_listed`), or when its project is not the one in front.
fn name_project_of_twins(items: &mut [Item], all_listed: bool) {
    let reads = |shown: &Shown| (shown.label.clone(), shown.name.clone());
    let mut count = std::collections::BTreeMap::new();
    for shown in items.iter().filter_map(|item| item.shown.as_ref()) {
        *count.entry(reads(shown)).or_insert(0) += 1;
    }
    for item in items.iter_mut() {
        let compares = matches!(
            item.action,
            Action::OpenProjected(Page::ClaimCompare(_) | Page::ClaimImpact(_))
        );
        let Some(shown) = &mut item.shown else {
            continue;
        };
        let keep = compares && (all_listed || shown.elsewhere);
        if !keep && count.get(&reads(shown)) == Some(&1) {
            shown.project = None;
        }
    }
}

/// The second line of a page that stands in the list by its name, and Help's name as a question.
fn page_shown(w: &SolutionView, l: Lang, kind: PageKind) -> Option<Shown> {
    let mut label = kind.title(l).to_owned();
    let detail = match kind {
        PageKind::Start => l.t("start page", "strona startowa").to_owned(),
        PageKind::Lab => {
            let lab = w
                .manifest
                .nodes
                .iter()
                .find(|node| node.id == w.manifest.entry)
                .map_or(w.manifest.lab_id.as_str(), |node| node.name.as_str());
            let projects = w
                .manifest
                .nodes
                .iter()
                .filter(|node| node.kind == Kind::Research)
                .count();
            format!("{lab} · {}: {projects}", l.t("projects", "projekty"))
        }
        PageKind::Graph | PageKind::History | PageKind::Review => l.t("page", "strona").to_owned(),
        PageKind::Help => {
            label = l
                .t(
                    "What do these words mean? (Help)",
                    "Co znaczą te słowa? (Pomoc)",
                )
                .to_owned();
            String::new()
        }
        _ => return None,
    };
    Some(Shown {
        label,
        detail,
        ..Default::default()
    })
}

/// Where a row stands in the list before anything is typed: the things of the lab by kind, then
/// the pages and the rest. The order of kinds is that of the mockup's "go to" list
/// (`design/mockup/workbench/content/app/palette.json`).
fn list_group(w: &SolutionView, item: &Item) -> u8 {
    const OTHER_RECORD: u8 = 7;
    const PAGE: u8 = 8;
    let described = item.shown.as_ref().is_some_and(|shown| shown.described);
    match &item.action {
        // A hypothesis that is only named opens the page of the claim that tests it.
        Action::OpenProjected(Page::Claim(_)) if described => 6,
        Action::OpenProjected(Page::Claim(_)) => 0,
        Action::OpenProjected(Page::Finding(..)) => 1,
        Action::OpenProjected(Page::Run(..)) => 2,
        Action::OpenProjected(Page::Workspace(PageKind::Data, _)) => 3,
        Action::OpenProjected(Page::Explorer(TreeTarget::Experiment(_), _)) => 5,
        Action::OpenDocument(key) => match w.view.documents.get(key).map(|doc| doc.kind.as_str()) {
            Some("claims") => 0,
            Some("findings") => 1,
            Some("runs") => 2,
            Some("datasets") => 3,
            Some("decisions") => 4,
            Some("experiments") => 5,
            Some("questions" | "hypotheses") => 6,
            _ => OTHER_RECORD,
        },
        _ => PAGE,
    }
}

/// Every point of every experiment once, in the widest view that holds it.
fn points(w: &SolutionView, l: Lang) -> Vec<Item> {
    let mut items = Vec::new();
    for experiment in w.view.experiments.values() {
        let project = w
            .manifest
            .nodes
            .iter()
            .find(|node| node.id == experiment.node)
            .map_or(experiment.node.as_str(), |node| node.name.as_str());
        let evaluation = &experiment.evaluation;
        for (id, sample) in &evaluation.samples {
            let Some((_, view, rank)) = evaluation
                .views
                .iter()
                .filter_map(|(name, view)| {
                    let rank = view.ids.iter().position(|row| row == id)?;
                    Some((view.ids.len(), name, rank))
                })
                .max_by_key(|(size, ..)| *size)
            else {
                continue;
            };
            let value = widgets::residuals::signed(sample.value, evaluation.method.unit());
            let over = if sample.exceeds {
                l.t(" · over the limit", " · ponad limitem")
            } else {
                ""
            };
            items.push(Item {
                title: id.clone(),
                detail: format!("{project} · {} · {value}{over}", experiment.id),
                aliases: String::new(),
                shown: None,
                action: Action::OpenPoint(Page::Workspace(
                    PageKind::Data,
                    Location {
                        node: experiment.node.clone(),
                        experiment: Some(ExperimentFocus {
                            id: experiment.id.clone(),
                            view: view.clone(),
                            sample: Some(id.clone()),
                            rank: Some(rank),
                        }),
                        ..Default::default()
                    },
                )),
            });
        }
    }
    items
}

/// What the declared history says about the thing behind a row.
fn stands(
    l: Lang,
    experiment: &pulse::solution::experiment::Experiment,
    page: &Page,
) -> Option<String> {
    let relations = || lineage::claim_findings(experiment);
    match page {
        Page::Claim(_) => {
            let against: BTreeSet<_> = relations()
                .filter(|row| row.role == "challenges")
                .map(|row| row.source.as_str())
                .collect();
            Some(if !against.is_empty() {
                crate::solution::board::disagreeing(l, against.len())
            } else if relations().next().is_some() {
                l.t("no result disagrees", "żaden wynik nie przeczy").into()
            } else {
                l.t("no result yet", "nie ma jeszcze wyniku").into()
            })
        }
        Page::Finding(_, finding) => {
            let role = &relations().find(|row| row.source == *finding)?.role;
            Some(
                if role == "supports" {
                    l.t("supports", "wspiera")
                } else {
                    l.t("disagrees", "przeczy")
                }
                .into(),
            )
        }
        Page::Run(..) => Some(l.t("only described", "tylko opisany").into()),
        _ => None,
    }
}

pub(in crate::solution::board) fn preview(ui: &mut Ui, l: Lang, w: &SolutionView, page: &Page) {
    // The head of the quick look already names a claim.
    if let Page::Claim(key) | Page::ClaimCompare(key) | Page::ClaimImpact(key) = page {
        if let Some(exp) = key.resolve(w) {
            ui.strong(&exp.evaluation.claim.text);
            return;
        }
    }
    crate::widgets::record_title(ui, &page.title(l, w));
    match page {
        Page::Explorer(target, _) => {
            explorer::details(ui, l, w, target, explorer::Surface::Preview);
            return;
        }
        Page::Claim(_) | Page::ClaimCompare(_) | Page::ClaimImpact(_) => {}
        Page::Finding(key, finding) => {
            if let Some(exp) = key.resolve(w) {
                if let Some(relation) =
                    lineage::claim_findings(exp).find(|row| row.source == *finding)
                {
                    ui.label(format!(
                        "{} · {} · {}",
                        relation.source, relation.role, relation.target
                    ));
                    ui.weak(&relation.qualification);
                    return;
                }
            }
        }
        Page::Run(key, target) => {
            if let Some((exp, record, run)) = key.resolve(w).and_then(|exp| {
                target
                    .declared_run(exp)
                    .map(|(record, run)| (exp, record, run))
            }) {
                ui.label(format!("{} · {} · {}", run.id, run.finding, run.view));
                if let Some(sample) = &run.sample {
                    ui.label(sample);
                }
                ui.weak(format!("{} / {}", exp.repo, record.provenance.history.path));
                return;
            }
        }
        Page::Review(_) => {}
        Page::Workspace(_, loc) | Page::Sample(loc, _) => {
            if let Some(key) = &loc.document {
                if let Some(doc) = w.view.documents.get(key) {
                    document_preview(ui, l, w, doc);
                    return;
                }
            } else if let Some(focus) = &loc.experiment {
                if let Some(exp) = w
                    .view
                    .experiments
                    .get(&focus.id)
                    .filter(|exp| exp.node == loc.node)
                {
                    ui.label(format!("{} · {}", exp.id, focus.view));
                    if let Some(id) = &focus.sample {
                        if let Some(sample) = focus
                            .visible_sample()
                            .and_then(|id| exp.evaluation.samples.get(id))
                        {
                            let value = widgets::residuals::signed(
                                sample.value,
                                exp.evaluation.method.unit(),
                            );
                            ui.label(format!("{id} · {value}"));
                        } else {
                            ui.label(format!(
                                "{} · {id}",
                                l.t("Absent from this view", "Brak w tym widoku")
                            ));
                        }
                    }
                    ui.weak(format!("{} / {}", exp.repo, exp.dataset.path));
                    return;
                }
            } else if w.manifest.nodes.iter().any(|node| node.id == loc.node) {
                workbench::details(ui, l, w, &TreeTarget::Study(loc.node.clone()));
                return;
            }
        }
    }
    ui.weak(l.t("Preview unavailable", "Podgląd niedostępny"));
}

fn document_preview(ui: &mut Ui, l: Lang, w: &SolutionView, doc: &Document) {
    Board::document_title(ui, doc);
    if let Some(version) = w.receipt.versions.get(&doc.repo) {
        identifier(
            ui,
            l.t("Source revision", "Wersja źródła"),
            &version.revision,
        );
    }
    let body = doc
        .raw
        .split_once("\n---")
        .map_or(doc.raw.as_str(), |(_, body)| body.trim());
    let excerpt = body.chars().take(900).collect::<String>();
    ui.label(&excerpt);
    if excerpt.len() < body.len() {
        ui.weak(l.t(
            "Open the record to read the rest.",
            "Otwórz rekord, aby przeczytać resztę.",
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use experiment::history::HistoryProjection;

    #[test]
    fn rows_say_what_stands_and_the_two_plain_commands_are_listed() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let examples = root.join("docs/examples/experiments");
        let mut mapping: Mapping =
            serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
        for source in mapping.values_mut() {
            source.path = root.join(&source.path);
        }
        let workspace = Workspace::load(
            std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
            &mapping,
        )
        .unwrap();
        let lab = Location {
            node: workspace.manifest.entry.clone(),
            ..Default::default()
        };
        let items = palette_items(&workspace, Lang(false), &lab, &native_page(&lab));
        let detail = |title| {
            &items
                .iter()
                .find(|item| item.title == title)
                .unwrap()
                .detail
        };
        assert!(detail("C-017@2").ends_with("a result disagrees"));
        assert!(detail("F-042").ends_with("supports"));
        assert!(detail("F-057").ends_with("disagrees"));
        let sign = |title| {
            items
                .iter()
                .find(|item| item.title == title)
                .unwrap()
                .look()
                .0
        };
        assert_eq!(sign("F-057"), crate::icons::Icon::Conflicts);
        assert_eq!(sign("F-042"), crate::icons::Icon::Check);
        assert!(detail("RUN-041").ends_with("only described"));
        let settings = items
            .iter()
            .find(|item| item.action == Action::OpenSettings);
        let words = &settings.unwrap().aliases;
        assert!(
            words.contains("theme") && words.contains("motyw"),
            "{words}"
        );
        assert!(items.iter().any(|item| item.action == Action::Reload));
    }

    #[test]
    fn lab_catalog_opens_the_exact_scoped_claim_finding_and_run() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let examples = root.join("docs/examples/experiments");
        let mut mapping: Mapping =
            serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
        for source in mapping.values_mut() {
            source.path = root.join(&source.path);
        }
        let mut workspace = Workspace::load(
            std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
            &mapping,
        )
        .unwrap();
        let lab = Location {
            node: workspace.manifest.entry.clone(),
            ..Default::default()
        };
        let items = palette_items(&workspace, Lang(false), &lab, &native_page(&lab));
        let target = |title| match &items
            .iter()
            .find(|item| item.title == title)
            .unwrap()
            .action
        {
            Action::OpenProjected(page) => page.clone(),
            action => panic!("expected scoped page for {title}, got {action:?}"),
        };
        assert!(matches!(target("C-017@2"), Page::Claim(key) if key.node == "seed"));
        assert!(
            matches!(target("F-057"), Page::Finding(key, id) if key.node == "seed" && id == "F-057")
        );
        let run = target("RUN-041");
        let location = context(&workspace, &run, &lab);
        let focus = location.experiment.unwrap();
        assert_eq!(location.node, "seed");
        assert_eq!(focus.view, "fine");
        assert_eq!(focus.visible_sample(), Some("S013"));

        let experiment = workspace.view.experiments.get_mut("seed-grid").unwrap();
        let Some(HistoryProjection::Available(record)) = &mut experiment.history else {
            panic!("missing history");
        };
        record.provenance.history.sha256 = "new source receipt".into();
        assert!(context(&workspace, &run, &lab).experiment.is_none());
    }

    #[test]
    fn the_things_of_the_lab_come_before_the_pages_grouped_by_kind() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let examples = root.join("docs/examples/experiments");
        let mut mapping: Mapping =
            serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
        for source in mapping.values_mut() {
            source.path = root.join(&source.path);
        }
        let workspace = Workspace::load(
            std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
            &mapping,
        )
        .unwrap();
        let lab = Location {
            node: workspace.manifest.entry.clone(),
            ..Default::default()
        };
        let items = palette_items(&workspace, Lang(false), &lab, &native_page(&lab));
        let at = |title: &str| {
            items
                .iter()
                .position(|item| item.title == title)
                .unwrap_or_else(|| panic!("no row {title}"))
        };
        let first_page = items
            .iter()
            .position(|item| matches!(item.action, Action::OpenPage(_)))
            .unwrap();
        // One thing of each kind, then the first page.
        let order = [
            at("C-017@2"),
            at("F-042"),
            at("RUN-041"),
            at("Data set D-031"),
            at("Experiment seed-grid"),
            at("Hypothesis H-03"),
            first_page,
        ];
        assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
        for (position, item) in items.iter().enumerate() {
            let thing = matches!(
                item.action,
                Action::OpenDocument(_)
                    | Action::OpenProjected(Page::Claim(_) | Page::Finding(..) | Page::Run(..))
            );
            assert!(!thing || position < first_page, "{}", item.title);
        }
        // No group is split in two.
        let groups: Vec<_> = items
            .iter()
            .map(|item| list_group(&workspace, item))
            .collect();
        assert!(
            groups.windows(2).all(|pair| pair[0] <= pair[1]),
            "{groups:?}"
        );

        // The order inside a group is the order the rows were made in.
        let kinds: Vec<_> = items
            .iter()
            .filter_map(|item| match item.action {
                Action::OpenPage(kind) => Some(kind),
                _ => None,
            })
            .collect();
        let registered: Vec<_> = PageKind::all()
            .filter(|kind| kinds.contains(kind))
            .collect();
        assert_eq!(kinds, registered);
        let runs: Vec<_> = items
            .iter()
            .filter(|item| matches!(item.action, Action::OpenProjected(Page::Run(..))))
            .map(|item| item.title.clone())
            .collect();
        let declared: Vec<_> = workspace
            .view
            .experiments
            .values()
            .flat_map(|experiment| {
                lineage::experiment_runs(experiment).map(|(run, _)| run.id.clone())
            })
            .collect();
        assert_eq!(runs, declared);
        let last = |action: Action| items.iter().position(|item| item.action == action).unwrap();
        assert!(last(Action::OpenSettings) < last(Action::Reload));
    }

    #[test]
    fn palette_finds_a_run_by_its_name() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let examples = root.join("docs/examples/experiments");
        let mut mapping: Mapping =
            serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
        for source in mapping.values_mut() {
            source.path = root.join(&source.path);
        }
        let workspace = Workspace::load(
            std::fs::read_to_string(examples.join("named.solution.json")).unwrap(),
            &mapping,
        )
        .unwrap();
        let lab = Location {
            node: workspace.manifest.entry.clone(),
            ..Default::default()
        };
        let items = palette_items(&workspace, Lang(false), &lab, &native_page(&lab));
        // The words a row is found by hold its name, and no other row's words do.
        for (name, title) in [
            ("Fine check, every point", "RUN-041"),
            ("Fine points: S013 is over the limit", "F-057"),
            ("Made-up values compared with exp(s)", "Data set D-031"),
        ] {
            let found: Vec<_> = items
                .iter()
                .filter(|item| item.aliases.contains(name))
                .map(|item| item.title.as_str())
                .collect();
            assert_eq!(found, [title], "{name}");
        }
    }

    #[test]
    fn palette_finds_unnamed_records_by_their_codes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let examples = root.join("docs/examples/experiments");
        let mut mapping: Mapping =
            serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
        for source in mapping.values_mut() {
            source.path = root.join(&source.path);
        }
        let mut manifest: serde_json::Value =
            serde_json::from_slice(&std::fs::read(examples.join("named.solution.json")).unwrap())
                .unwrap();
        let mut names = Vec::new();
        let experiment = manifest["experiments"][0].as_object_mut().unwrap();
        for field in ["runs", "results"] {
            let records = experiment.remove(field).unwrap();
            for record in records.as_object().unwrap().values() {
                names.push(record["name"].as_str().unwrap().to_owned());
            }
        }
        let data = experiment.remove("data").unwrap();
        names.push(data["name"].as_str().unwrap().to_owned());
        assert_eq!(names.len(), 5);
        let workspace = Workspace::load(manifest.to_string(), &mapping).unwrap();
        let lab = Location {
            node: workspace.manifest.entry.clone(),
            ..Default::default()
        };
        let items = palette_items(&workspace, Lang(false), &lab, &native_page(&lab));
        // A row's title is part of what is searched, so the code in it finds the row.
        for title in ["RUN-041", "F-057"] {
            let found = items.iter().filter(|item| item.title == title).count();
            assert_eq!(found, 1, "{title}");
        }
        // SYNAPSE has a data set with the same code; the file in the detail tells SEED's apart.
        let data = items
            .iter()
            .filter(|item| item.title == "Data set D-031" && item.detail.starts_with("seed.csv · "))
            .count();
        assert_eq!(data, 1);
        for item in &items {
            for name in &names {
                assert!(!item.aliases.contains(name), "{}: {name}", item.title);
            }
        }
    }
}
