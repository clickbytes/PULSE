use super::*;
use crate::solution::look::{self, Ink};
use pulse::{
    command::Location,
    solution::experiment::{history::HistoryProjection, ExperimentRef},
};

pub(super) fn show(board: &mut Board<'_>, ui: &mut Ui, loc: &Location) {
    let Some(project) = board
        .w
        .manifest
        .nodes
        .iter()
        .find(|node| node.id == loc.node)
    else {
        return;
    };
    let l = board.l;
    let title = format!("{} {}", l.t("Project", "Projekt"), project.name);
    let (challenged, made_up, over) = standing(board.w, &loc.node);
    let incomplete = missing_folder::folder_missing(board.w, &loc.node);
    let unreadable = missing_folder::unreadable(board.w, &loc.node);
    ui.add_space(4.0);
    look::row::strip(ui, |ui| {
        let words = look::text(title, 19.0, true).color(theme::TEXT());
        ui.add(egui::Label::new(words).wrap());
        if unreadable {
            let words = l.t(
                "Cannot be read: a folder is missing",
                "Nie da się odczytać: brakuje folderu",
            );
            look::pill(ui, words, Ink::Amber);
        } else if incomplete {
            let words = l.t(
                "Cannot be fully read: a folder is missing",
                "Nie da się odczytać w całości: brakuje folderu",
            );
            look::pill(ui, words, Ink::Amber);
        }
        if challenged {
            let words = l.t("Its claim is challenged", "Jego teza jest podważona");
            look::pill(ui, words, Ink::Rose);
        } else if over > 0 {
            look::pill(ui, &project_head::over_words(l, over), Ink::Rose);
        }
        if made_up {
            let words = l.t("Made-up test data", "Zmyślone dane testowe");
            look::pill(ui, words, Ink::Amber);
        }
    });
    ui.add_space(4.0);
    if !incomplete {
        project_status::show(ui, board.l, board.w, board.start_changes, &loc.node);
    } else if project_status::changed(board.start_changes, &loc.node) {
        // The notice below says which folder; a count of bindings beside it would say it twice.
        ui.colored_label(theme::AMBER(), l.t("Changed", "Zmieniony"));
    }
    if let Some(target) = missing_folder::show(ui, board.l, board.w, &loc.node) {
        board.detail_action = Some((target, explorer::Action::Setup));
    }
    let tasks = board.tasks.map(|tasks| tasks.all());
    let rows = problems::cached(ui, board.w, tasks, board.staleness, board.l);
    match project_head::show(ui, board.l, board.w, &rows, &loc.node) {
        Some(project_head::Choice::Open(page, origin)) => board.page_out = Some((page, origin)),
        Some(project_head::Choice::Attention) => board.panel_request = Some(Panel::Problems),
        None => {}
    }
    if let Some(page) = overview(ui, board.l, board.w, &loc.node) {
        board.page_out = Some(page);
    }
}

/// Whether a declared result disagrees with a claim of the project, whether its data are made up,
/// and how many of its points are over the limit.
fn standing(w: &SolutionView, project: &str) -> (bool, bool, usize) {
    let mut challenged = false;
    let mut made_up = false;
    let mut over = 0;
    for experiment in w.view.experiments.values() {
        if experiment.node != project {
            continue;
        }
        challenged |=
            lineage::claim_findings(experiment).any(|relation| relation.role == "challenges");
        made_up |= start_summary::says_synthetic(experiment);
        let samples = experiment.evaluation.samples.values();
        over += samples.filter(|sample| sample.exceeds).count();
    }
    (challenged, made_up, over)
}

fn overview(ui: &mut Ui, l: Lang, w: &SolutionView, project: &str) -> Option<(Page, egui::Id)> {
    let mut links = Links { l, w, picked: None };
    let experiments: Vec<_> = w
        .manifest
        .experiments
        .iter()
        .filter(|reference| reference.node == project)
        .collect();
    let documents: Vec<_> = w
        .view
        .documents
        .iter()
        .filter(|(_, document)| document.node == project)
        .collect();
    if let Some(node) = w.manifest.nodes.iter().find(|node| node.id == project) {
        let unavailable: BTreeSet<_> = node
            .bindings
            .iter()
            // A folder that is not there is named by the notice at the top of the page.
            .filter(|binding| {
                explorer::binding_availability(w, &binding.repo, &binding.root) != Some(false)
            })
            .filter_map(|binding| {
                let reason = w.view.unavailable.get(&binding.repo)?;
                Some((&binding.repo, &binding.root, reason))
            })
            .collect();
        if !unavailable.is_empty() {
            card(
                ui,
                l.t("Unavailable sources", "Niedostępne źródła"),
                |ui| {
                    for (repo, root, reason) in unavailable {
                        ui.push_id((repo, root), |ui| {
                            links.target(
                                ui,
                                &format!("{repo} / {root}"),
                                TreeTarget::Binding(project.into(), repo.clone(), root.clone()),
                            );
                            ui.label(reason);
                        });
                    }
                },
            );
        }
    }
    links.records(
        ui,
        l.t("Research records", "Rekordy badawcze"),
        documents
            .iter()
            .copied()
            .filter(|(_, doc)| doc.kind != "decisions"),
    );
    if experiments.is_empty() {
        ui.weak(l.t(
            "No declared experiments in this project",
            "Brak zadeklarowanych eksperymentów w tym projekcie",
        ));
    }
    let range = widgets::page_with_labels(
        ui,
        "project-experiments",
        experiments.len(),
        l.t("Previous experiments", "Poprzednie eksperymenty"),
        l.t("Next experiments", "Następne eksperymenty"),
    );
    for reference in &experiments[range] {
        ui.push_id(&reference.id, |ui| {
            card(ui, &reference.id, |ui| links.experiment(ui, reference));
        });
    }
    let experiment_data: BTreeSet<_> = experiments
        .iter()
        .map(|reference| format!("{}/{}", reference.repo, reference.dataset))
        .collect();
    let datasets: Vec<_> = w
        .view
        .declared_data
        .iter()
        .filter(|(source, _)| !experiment_data.contains(*source))
        .filter_map(|(source, schema)| {
            let target = TreeTarget::DeclaredData(project.into(), source.clone());
            explorer::open_page(w, &target).map(|page| (source, schema, page))
        })
        .collect();
    if !datasets.is_empty() {
        card(
            ui,
            l.t("Declared datasets", "Zadeklarowane zbiory danych"),
            |ui| {
                let range = widgets::page_with_labels(
                    ui,
                    "project-datasets",
                    datasets.len(),
                    l.t("Previous datasets", "Poprzednie zbiory danych"),
                    l.t("Next datasets", "Następne zbiory danych"),
                );
                for (source, schema, page) in &datasets[range] {
                    ui.push_id(source, |ui| {
                        links.page(ui, &schema.title, page.clone());
                        ui.weak(*source);
                    });
                }
            },
        );
    }
    if !links.records(
        ui,
        l.t("Decisions", "Decyzje"),
        documents
            .iter()
            .copied()
            .filter(|(_, doc)| doc.kind == "decisions"),
    ) && !missing_folder::unreadable(w, project)
    {
        ui.weak(l.t(
            "No decision records in this read",
            "Brak rekordów decyzji w tym odczycie",
        ));
    }
    links.picked
}

struct Links<'a> {
    l: Lang,
    w: &'a SolutionView,
    picked: Option<(Page, egui::Id)>,
}

impl Links<'_> {
    fn page(&mut self, ui: &mut Ui, label: &str, page: Page) {
        let response = widgets::reveal_focus(ui.link(label));
        if response.clicked() {
            self.picked = Some((page, response.id));
        }
    }

    fn target(&mut self, ui: &mut Ui, label: &str, target: TreeTarget) {
        if let Some(page) = explorer::open_page(self.w, &target) {
            self.page(ui, label, page);
        } else {
            ui.label(label);
        }
    }

    fn records<'a>(
        &mut self,
        ui: &mut Ui,
        heading: &str,
        entries: impl Iterator<Item = (&'a String, &'a Document)>,
    ) -> bool {
        let entries: Vec<_> = entries.collect();
        if entries.is_empty() {
            return false;
        }
        card(ui, heading, |ui| {
            let range = widgets::page_with_labels(
                ui,
                heading,
                entries.len(),
                self.l.t("Previous records", "Poprzednie rekordy"),
                self.l.t("Next records", "Następne rekordy"),
            );
            for (key, document) in &entries[range] {
                ui.push_id(key, |ui| {
                    let caption = document.fields.get("title").map_or_else(
                        || document.id.clone(),
                        |title| format!("{} · {title}", document.id),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.weak(self.l.kind(&document.kind));
                        self.target(ui, &caption, TreeTarget::Document((*key).clone()));
                    });
                    if let Some(text) = document
                        .fields
                        .get("summary")
                        .or_else(|| document.fields.get("description"))
                    {
                        ui.label(text);
                    }
                });
            }
        });
        true
    }

    fn experiment(&mut self, ui: &mut Ui, reference: &ExperimentRef) {
        let l = self.l;
        let w = self.w;
        let exp = w.view.experiments.get(&reference.id);
        let note = reference.lineage.as_ref();
        if let Some(question) = note.and_then(|note| note.question.as_ref()) {
            ui.horizontal_wrapped(|ui| {
                ui.weak(l.t("Research question", "Pytanie badawcze"));
                self.target(ui, &question.id, TreeTarget::Question(reference.id.clone()));
            });
        }
        if let Some(exp) = exp {
            let claim = workbench::ClaimKey::new(exp);
            ui.horizontal_wrapped(|ui| {
                ui.weak(PageKind::Claim.title(l));
                self.page(ui, &claim.label(), Page::Claim(claim));
            });
            ui.horizontal_wrapped(|ui| {
                ui.weak(PageKind::Formula.title(l));
                self.page(
                    ui,
                    exp.evaluation.method.id(),
                    Page::Workspace(PageKind::Formula, formula::location(exp)),
                );
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.weak(l.t("Experiment", "Eksperyment"));
            self.target(
                ui,
                &reference.id,
                TreeTarget::Experiment(reference.id.clone()),
            );
        });
        let Some(exp) = exp else {
            look::notice(
                ui,
                Ink::Amber,
                "",
                l.t("Experiment unavailable", "Eksperyment niedostępny"),
            );
            // Where a folder is missing the notice at the top of the page has said why.
            let reason = w.view.experiment_problems.get(&reference.id);
            if let Some(reason) =
                reason.filter(|_| !missing_folder::folder_missing(w, &reference.node))
            {
                missing_folder::said_by_system(ui, l, reason);
            }
            return;
        };
        let data = &exp.evaluation.dataset;
        ui.horizontal_wrapped(|ui| {
            ui.weak(l.t("Data", "Dane"));
            self.target(
                ui,
                &format!("{}@{}", data.alias, data.revision),
                TreeTarget::Dataset(exp.id.clone()),
            );
            let source = format!("{}/{}", exp.repo, exp.dataset.path);
            if let Some(page) =
                explorer::open_page(w, &TreeTarget::DeclaredData(exp.node.clone(), source))
            {
                self.page(ui, l.t("Declared schema", "Zadeklarowany schemat"), page);
            }
            ui.weak(&exp.dataset.path);
        });

        match exp.history.as_ref() {
            Some(HistoryProjection::Available(record)) if !record.runs.is_empty() => {
                let claim = workbench::ClaimKey::new(exp);
                let range = widgets::page_with_labels(
                    ui,
                    "project-runs",
                    record.runs.len(),
                    l.t("Previous runs", "Poprzednie przebiegi"),
                    l.t("Next runs", "Następne przebiegi"),
                );
                let findings = lineage::claim_findings(exp)
                    .map(|relation| (relation.source.as_str(), relation))
                    .collect::<std::collections::BTreeMap<_, _>>();
                for (run, target) in lineage::experiment_runs(exp)
                    .skip(range.start)
                    .take(range.len())
                {
                    ui.push_id(&run.id, |ui| {
                        look::hairline(ui);
                        ui.horizontal_wrapped(|ui| {
                            ui.weak(PageKind::Run.title(l));
                            self.page(ui, &run.id, Page::Run(claim.clone(), target));
                            ui.weak(&run.view);
                            if let Some(sample) = &run.sample {
                                ui.weak(sample);
                            }
                            ui.weak(PageKind::Finding.title(l));
                            self.page(
                                ui,
                                &run.finding,
                                Page::Finding(claim.clone(), run.finding.clone()),
                            );
                        });
                        if let Some(relation) = findings.get(run.finding.as_str()) {
                            ui.horizontal_wrapped(|ui| {
                                let role = if relation.role == "supports" {
                                    l.t("Supports", "Wspiera")
                                } else {
                                    l.t("Challenges", "Podważa")
                                };
                                ui.weak(format!("{role} · {}", relation.target));
                                ui.weak(&relation.qualification);
                            });
                        }
                    });
                }
            }
            Some(HistoryProjection::Unavailable { reason, .. }) => {
                look::notice(
                    ui,
                    Ink::Amber,
                    "",
                    l.t(
                        "Declared history unavailable",
                        "Zadeklarowana historia niedostępna",
                    ),
                );
                ui.label(reason);
            }
            _ => {
                ui.weak(l.t(
                    "No declared runs or findings",
                    "Brak zadeklarowanych przebiegów i wyników",
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    fn example(include_seed: bool) -> Workspace {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let example = root.join("docs/examples/experiments");
        let mut mapping: Mapping =
            serde_json::from_slice(&std::fs::read(example.join("local.json")).unwrap()).unwrap();
        for mount in mapping.values_mut() {
            mount.path = root.join(&mount.path);
        }
        if !include_seed {
            mapping.remove("seed-data");
        }
        Workspace::load(
            std::fs::read_to_string(example.join("history.solution.json")).unwrap(),
            &mapping,
        )
        .unwrap()
    }

    #[test]
    fn overview_opens_the_exact_seed_finding() {
        let mut h = Harness::builder()
            .with_context_setup(theme::apply)
            .with_size(egui::vec2(850., 1000.))
            .build_ui_state(
                |ui, (w, page)| {
                    if let Some((picked, _)) = overview(ui, Lang(false), w, "seed") {
                        *page = Some(picked);
                    }
                },
                (example(true), None),
            );
        h.get_by_label("Q-grid");
        h.get_by_label("C-017@2");
        h.get_by_label("exp-v1");
        h.get_by_label("RUN-041");
        assert!(h.query_by_label("Q-budget").is_none());
        h.get_by_label("F-057").click();
        h.run();
        let (w, selected) = h.state();
        let expected = Page::Finding(
            workbench::ClaimKey::new(&w.view.experiments["seed-grid"]),
            "F-057".into(),
        );
        assert_eq!(selected.as_ref(), Some(&expected));
    }

    #[test]
    fn overview_keeps_the_declared_question_when_the_source_is_unavailable() {
        let h = Harness::builder()
            .with_context_setup(theme::apply)
            .with_size(egui::vec2(850., 1000.))
            .build_ui_state(
                |ui, w| {
                    overview(ui, Lang(true), w, "seed");
                },
                example(false),
            );
        h.get_by_label("Q-grid");
        h.get_by_label("Eksperyment niedostępny");
        assert!(h.query_by_label("F-057").is_none());
    }
}
