use super::*;
use crate::solution::look::{self, Ink};
use pulse::solution::experiment::history::HistoryProjection;
use pulse::solution::Kind;
use std::collections::BTreeMap;

pub(super) fn show(board: &mut Board<'_>, ui: &mut Ui) {
    let w = board.w;
    let l = board.l;
    let title = board.title(&w.manifest.entry);
    let projects: Vec<_> = w
        .manifest
        .nodes
        .iter()
        .filter(|node| node.kind == Kind::Research)
        .collect();
    let counted = counted(l, w, projects.len());
    look::page_title(ui, "", &title, |ui| {
        ui.weak(&counted);
    });
    if projects.is_empty() {
        ui.label(l.t("No research projects", "Brak projektów badawczych"));
    }
    about(ui, l);
    let tasks = board.tasks.map(|tasks| tasks.all());
    let rows = problems::cached(ui, w, tasks, board.staleness, l);
    let page = widgets::page_with_labels(
        ui,
        "lab-overview-projects",
        projects.len(),
        l.t("Previous projects", "Poprzednie projekty"),
        l.t("Next projects", "Następne projekty"),
    );
    for project in &projects[page] {
        ui.push_id(&project.id, |ui| {
            let target = TreeTarget::Study(project.id.clone());
            let page = explorer::open_page(w, &target);
            let mut opened = None;
            page_sections::section(
                ui,
                &project.name,
                crate::icons::of(crate::icons::Thing::Project),
            );
            look::card_with_tools(
                ui,
                Some(crate::icons::of(crate::icons::Thing::Project)),
                &project.name,
                None,
                |ui| {
                    let Some(page) = page else { return };
                    let end = egui::Layout::right_to_left(egui::Align::Center);
                    ui.with_layout(end, |ui| {
                        let words = l.t("Open", "Otwórz");
                        let response = look::button(ui, words, look::ButtonStyle::Soft);
                        let name = l.t("Open project", "Otwórz projekt");
                        let enabled = response.enabled();
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, enabled, name)
                        });
                        if response.clicked() {
                            opened = Some((page, response.id));
                        }
                    });
                },
                |ui| {
                    if project_status::changed(board.start_changes, &project.id) {
                        ui.colored_label(theme::AMBER(), l.t("Changed", "Zmieniony"));
                    }
                    summary(board, ui, project, &rows);
                },
            );
            if opened.is_some() {
                board.page_out = opened;
            }
        });
    }
    names(ui, l, w);
}

fn counted(l: Lang, w: &SolutionView, projects: usize) -> String {
    let total = w.manifest.repositories.len();
    let found = total.saturating_sub(w.view.unavailable.len());
    let missing = total - found;
    if l.0 {
        let mut words = format!("Projekty: {projects} · znalezione foldery: {found}");
        if missing > 0 {
            words = format!("{words} · brakujące: {missing}");
        }
        words
    } else {
        let project = if projects == 1 { "project" } else { "projects" };
        let folder = if found == 1 { "folder" } else { "folders" };
        let mut words = format!("{projects} {project} · {found} {folder} found");
        if missing > 0 {
            words = format!("{words}, {missing} missing");
        }
        words
    }
}

fn about(ui: &mut Ui, l: Lang) {
    ui.label(l.t(
        "A lab is a set of projects that you open together.",
        "Laboratorium to zestaw projektów otwieranych razem.",
    ));
}

/// Names that two projects both use, for different things.
fn names(ui: &mut Ui, l: Lang, w: &SolutionView) {
    let mut claims: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut datasets: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for experiment in w.view.experiments.values() {
        let project = w
            .manifest
            .nodes
            .iter()
            .find(|node| node.id == experiment.node)
            .map_or(experiment.node.as_str(), |node| node.name.as_str());
        let evaluation = &experiment.evaluation;
        claims
            .entry(&evaluation.claim.alias)
            .or_default()
            .insert(project);
        datasets
            .entry(&evaluation.dataset.alias)
            .or_default()
            .insert(project);
    }
    let mut shared = false;
    for (names, meaning) in [
        (claims, l.t("different claims", "różne tezy")),
        (datasets, l.t("different data sets", "różne zbiory danych")),
    ] {
        for (name, projects) in names.iter().filter(|(_, projects)| projects.len() > 1) {
            let projects = projects.iter().copied().collect::<Vec<_>>().join(", ");
            shared = true;
            ui.weak(format!(
                "{name} {} {projects}: {meaning}.",
                l.t("is used in", "występuje w")
            ));
        }
    }
    if shared {
        ui.weak(l.t(
            "A number only counts inside its own project.",
            "Numer liczy się tylko wewnątrz swojego projektu.",
        ));
    }
}

/// What waits in a project, and whether its folders are here.
fn state(ui: &mut Ui, l: Lang, w: &SolutionView, project: &str, decisions: usize, over: usize) {
    let folders = w
        .manifest
        .nodes
        .iter()
        .filter(|node| node.id == project)
        .flat_map(|node| &node.bindings)
        .map(|binding| explorer::binding_availability(w, &binding.repo, &binding.root))
        .collect::<Vec<_>>();
    look::row::line(
        ui,
        |ui| {
            if decisions > 0 {
                let words = match (l.0, decisions) {
                    (true, _) => format!("◆ Do Twojej decyzji: {decisions}"),
                    (false, 1) => "◆ 1 thing needs your decision".to_owned(),
                    (false, _) => format!("◆ {decisions} things need your decision"),
                };
                ui.colored_label(theme::ACCENT_TEXT(), words);
            }
            if over > 0 {
                let words = match (l.0, over) {
                    (true, _) => format!("▲ Punkty ponad limitem: {over}"),
                    (false, 1) => "▲ 1 point is over the limit".to_owned(),
                    (false, _) => format!("▲ {over} points are over the limit"),
                };
                look::pill(ui, &words, Ink::Rose);
            }
        },
        |ui| {
            if folders.contains(&Some(false)) {
                ui.colored_label(theme::AMBER(), l.t("folder not found", "brak folderu"));
            } else if !folders.is_empty() && folders.iter().all(|found| *found == Some(true)) {
                ui.weak(l.t("folder found", "folder znaleziony"));
            } else {
                ui.weak(l.t("folder not checked", "folderu nie sprawdzono"));
            }
        },
    );
}

fn summary(
    board: &mut Board<'_>,
    ui: &mut Ui,
    project: &pulse::solution::Node,
    rows: &[problems::Row],
) {
    let w = board.w;
    let l = board.l;
    let experiments: Vec<_> = w
        .manifest
        .experiments
        .iter()
        .filter(|experiment| experiment.node == project.id)
        .collect();
    let documents: Vec<_> = w
        .view
        .documents
        .iter()
        .filter(|(_, document)| document.node == project.id)
        .collect();

    let mut questions = BTreeMap::new();
    for reference in &experiments {
        if let Some(question) = reference
            .lineage
            .as_ref()
            .and_then(|note| note.question.as_ref())
        {
            questions
                .entry((&question.id, &question.text))
                .or_insert(&reference.id);
        }
    }
    if questions.is_empty() && documents.iter().all(|(_, doc)| doc.kind != "questions") {
        ui.weak(l.t(
            "No recorded research question",
            "Brak zapisanego pytania badawczego",
        ));
    } else {
        for ((_, question), id) in questions {
            let target = TreeTarget::Question(id.clone());
            let strong = egui::RichText::new(question.as_str())
                .strong()
                .color(theme::TEXT());
            if let Some(page) = link(ui, w, &target, strong) {
                board.page_out = Some(page);
            }
            if let Some(words) = explorer::naming(w, &target).summary {
                ui.weak(words);
            }
        }
        for &(key, doc) in &documents {
            if doc.kind == "questions" {
                let target = TreeTarget::Document(key.clone());
                let title = explorer::title(l, w, &target);
                if let Some(page) = link(ui, w, &target, &title) {
                    board.page_out = Some(page);
                }
            }
        }
    }

    let decisions = rows
        .iter()
        .filter(|row| row.family == problems::Family::Decision)
        .filter(|row| row.projects.contains(&project.id))
        .count();
    let over = experiments
        .iter()
        .filter_map(|reference| w.view.experiments.get(&reference.id))
        .flat_map(|experiment| experiment.evaluation.samples.values())
        .filter(|sample| sample.exceeds)
        .count();
    state(ui, l, w, &project.id, decisions, over);

    let mut claims = documents
        .iter()
        .filter(|(_, doc)| doc.kind == "claims")
        .count();
    let mut findings = documents
        .iter()
        .filter(|(_, doc)| doc.kind == "findings")
        .count();
    let mut latest = Vec::new();
    for reference in &experiments {
        let Some(experiment) = w.view.experiments.get(&reference.id) else {
            continue;
        };
        claims += 1;
        findings += lineage::claim_findings(experiment)
            .map(|finding| finding.source.as_str())
            .collect::<BTreeSet<_>>()
            .len();
        if let Some(HistoryProjection::Available(history)) = &experiment.history {
            if let Some((run, target)) =
                lineage::experiment_runs(experiment).max_by_key(|(run, _)| {
                    history
                        .milestones
                        .iter()
                        .position(|milestone| milestone.id == run.at)
                })
            {
                latest.push((experiment, run, target));
            }
        }
    }
    ui.horizontal_wrapped(|ui| {
        ui.weak(format!(
            "{} {claims} · {} {} · {} {findings}",
            l.t("Claims", "Tezy"),
            l.t("Experiments", "Eksperymenty"),
            experiments.len(),
            l.t("Findings", "Wyniki")
        ));
        if latest.is_empty() {
            ui.weak(l.t(
                "· No declared recent runs",
                "· Brak zadeklarowanych ostatnich przebiegów",
            ));
            return;
        }
        ui.weak(l.t(
            "· Latest declared runs:",
            "· Ostatnie zadeklarowane przebiegi:",
        ));
        for (experiment, run, target) in latest {
            let target = TreeTarget::Run(workbench::ClaimKey::new(experiment), target);
            let words = format!("{} · {} · {}", experiment.id, run.at, run.id);
            if let Some(page) = link(ui, w, &target, words) {
                board.page_out = Some(page);
            }
        }
    });

    for reference in &experiments {
        let Some(experiment) = w.view.experiments.get(&reference.id) else {
            continue;
        };
        let exceeded = experiment
            .evaluation
            .samples
            .values()
            .filter(|sample| sample.exceeds)
            .count();
        if exceeded > 0 {
            let target = TreeTarget::Dataset(experiment.id.clone());
            ui.horizontal_wrapped(|ui| {
                ui.weak(l.t("Over the limit in", "Ponad limitem w"));
                if let Some(page) = link(ui, w, &target, &experiment.id) {
                    board.page_out = Some(page);
                }
            });
        }
    }

    let mut missing = BTreeMap::new();
    for binding in &project.bindings {
        let reason = w
            .view
            .unavailable
            .get(&binding.repo)
            .or_else(|| w.receipt.missing.get(&binding.repo));
        if explorer::binding_availability(w, &binding.repo, &binding.root) == Some(false) {
            missing.insert((&binding.repo, &binding.root), reason);
        }
    }
    if !missing.is_empty() {
        look::label(ui, l.t("Unavailable sources", "Niedostępne źródła"));
        for ((repo, root), reason) in missing {
            let target = TreeTarget::Binding(project.id.clone(), repo.clone(), root.clone());
            let label = format!("{repo} / {root}");
            ui.horizontal_wrapped(|ui| {
                if let Some(page) = link(ui, w, &target, &label) {
                    board.page_out = Some(page);
                }
                if let Some(reason) = reason {
                    ui.weak(if reason == "unmapped" {
                        l.t("Source is not mapped", "Źródło bez mapowania")
                    } else {
                        reason
                    });
                }
            });
        }
    }
    for reference in &experiments {
        if let Some(reason) = w.view.experiment_problems.get(&reference.id) {
            let target = TreeTarget::Experiment(reference.id.clone());
            ui.horizontal_wrapped(|ui| {
                if let Some(page) = link(ui, w, &target, &reference.id) {
                    board.page_out = Some(page);
                }
                ui.weak(reason);
            });
        }
    }
}

fn link(
    ui: &mut Ui,
    w: &SolutionView,
    target: &TreeTarget,
    label: impl Into<egui::WidgetText>,
) -> Option<(Page, egui::Id)> {
    let page = explorer::open_page(w, target)?;
    let response = ui
        .push_id(format!("{target:?}"), |ui| {
            widgets::reveal_focus(ui.link(label))
        })
        .inner;
    response.clicked().then_some((page, response.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{solution::testkit, PulseApp};
    use egui_kittest::{kittest::Queryable, Harness};
    use pulse::solution::Workspace;
    use std::{fs, path::Path};

    #[test]
    fn the_lab_says_what_it_is_and_which_names_differ() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let examples = root.join("docs/examples/experiments");
        let mut mapping: Mapping =
            serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
        for entry in mapping.values_mut() {
            entry.path = root.join(&entry.path);
        }
        let workspace = Workspace::load(
            fs::read_to_string(examples.join("history.solution.json")).unwrap(),
            &mapping,
        )
        .unwrap();
        let h = Harness::builder()
            .with_context_setup(theme::apply)
            .with_size(egui::vec2(900., 600.))
            .build_ui(move |ui| {
                ui.label(counted(Lang(false), &workspace, 2));
                about(ui, Lang(false));
                names(ui, Lang(false), &workspace);
            });
        h.get_by_label("A lab is a set of projects that you open together.");
        h.get_by_label("2 projects · 2 folders found");
        h.get_by_label("C-017 is used in SEED, SYNAPSE: different claims.");
        h.get_by_label("D-031 is used in SEED, SYNAPSE: different data sets.");
    }

    #[test]
    fn overview_lists_each_project_and_opens_the_missing_binding() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let examples = root.join("docs/examples/experiments");
        let mut mapping: Mapping =
            serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
        mapping.remove("synapse-data");
        for entry in mapping.values_mut() {
            entry.path = root.join(&entry.path);
        }
        let workspace = Workspace::load(
            fs::read_to_string(examples.join("history.solution.json")).unwrap(),
            &mapping,
        )
        .unwrap();
        let mut app = PulseApp::new(None);
        let studio = &mut app.model.solution;
        studio.active = true;
        studio.install(Box::new(workspace), false);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1440., 900.))
            .with_step_dt(1.0 / 60.0)
            .with_max_steps(20)
            .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
        testkit::settle(&mut h);
        testkit::click(&mut h, "Research");
        testkit::click(&mut h, "Open lab overview");
        h.get_by_label("2 projects · 1 folder found, 1 missing");
        h.get_by_label("Which recorded workloads exceed their individual latency budgets?");
        h.get_by_label("Claims 1 · Experiments 1 · Findings 2");
        h.get_by_label("seed-grid · R-041 · RUN-041");
        testkit::click(&mut h, "synapse-data / .");
        let page = h.state().model.solution.workbench.segment.page();
        assert!(matches!(
            page,
            Some(Page::Explorer(TreeTarget::Binding(project, repo, root), _))
                if project == "synapse" && repo == "synapse-data" && root == "."
        ));
    }
}
