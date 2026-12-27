use super::*;
use fields::{caption, choose, focused_field};
use model::{data_repositories, experiment_roots};
use pulse::solution::experiment::{
    lineage::{AuthoredProtocol, AuthoredQuestion, LineageNote},
    ExperimentRef,
};
use widgets::{disclosure, excerpt, field, identifier, show_item, text_field};

pub(super) struct Draft {
    reference: ExperimentRef,
    existing: bool,
    question_on: bool,
    question: AuthoredQuestion,
    protocol_on: bool,
    protocol_id: String,
    protocol_revision: String,
    protocol_description: String,
}

impl Draft {
    fn new(reference: ExperimentRef, existing: bool) -> Self {
        let question = reference
            .lineage
            .as_ref()
            .and_then(|note| note.question.clone());
        let protocol = reference
            .lineage
            .as_ref()
            .and_then(|note| note.protocol.as_ref());
        Self {
            question_on: question.is_some(),
            question: question.unwrap_or_else(|| AuthoredQuestion {
                id: String::new(),
                text: String::new(),
                name: None,
                summary: None,
            }),
            protocol_on: protocol.is_some(),
            protocol_id: protocol.map_or_else(String::new, |p| p.id.clone()),
            protocol_revision: protocol.map_or_else(String::new, |p| p.revision.to_string()),
            protocol_description: protocol.map_or_else(String::new, |p| p.description.clone()),
            reference,
            existing,
        }
    }

    pub(super) fn return_target(&self) -> String {
        self.reference.id.clone()
    }

    pub(super) fn existing_target(&self) -> String {
        if self.existing {
            self.return_target()
        } else {
            String::new()
        }
    }

    pub(super) fn show(&mut self, ui: &mut Ui, l: Lang, manifest: &Manifest, focus: &mut bool) {
        ui.strong(if self.existing {
            l.t("Edit experiment notes", "Edytuj notatki eksperymentu")
        } else {
            l.t("New experiment", "Nowy eksperyment")
        });
        widgets::paired(ui, |ui, column| match column {
            0 => self.source_fields(ui, l, manifest, focus),
            _ => self.note_fields(ui, l, focus),
        });
    }

    fn source_fields(&mut self, ui: &mut Ui, l: Lang, manifest: &Manifest, focus: &mut bool) {
        let reference = &mut self.reference;
        if self.existing {
            source(ui, l, manifest, reference);
            ui.weak(l.t(
                "Edit the source declaration in Advanced JSON.",
                "Deklarację źródła edytuj w zaawansowanym JSON.",
            ));
        } else {
            identifier(ui, l.t("Study ID", "ID badania"), &reference.node);
            focused_field(
                ui,
                l.t("Experiment ID", "ID eksperymentu"),
                &mut reference.id,
                focus,
            );
            let eligible = data_repositories(manifest, &reference.node);
            let choices: Vec<_> = manifest
                .repositories
                .iter()
                .filter(|repo| eligible.contains_key(repo.id.as_str()))
                .map(|repo| (repo.id.clone(), caption(&repo.name, &repo.id)))
                .collect();
            choose(
                ui,
                l,
                l.t("Data repository", "Repozytorium danych"),
                "data-repo",
                &mut reference.repo,
                &choices,
            );
            if let Some(roots) = eligible.get(reference.repo.as_str()) {
                roots_row(
                    ui,
                    l.t("Data roots in this study", "Zakresy danych w tym badaniu"),
                    roots,
                );
            }
            field(
                ui,
                l.t("Contract JSON path", "Ścieżka kontraktu JSON"),
                &mut reference.manifest,
            );
            field(
                ui,
                l.t("Dataset CSV path", "Ścieżka zbioru danych CSV"),
                &mut reference.dataset,
            );
            ui.weak(l.t(
                "Use repository-relative paths with / separators.",
                "Podaj ścieżki względem repozytorium z separatorami /.",
            ));
            if !reference.manifest.is_empty() && !reference.dataset.is_empty() {
                show_roots(ui, l, manifest, reference);
            }
        }
    }

    fn note_fields(&mut self, ui: &mut Ui, l: Lang, focus: &mut bool) {
        ui.weak(l.t("Optional notes", "Notatki opcjonalne"));
        let question = reveal_focus(ui.checkbox(
            &mut self.question_on,
            l.t("Authored question", "Pytanie badawcze"),
        ));
        if std::mem::take(focus) {
            question.request_focus();
        }
        if self.question_on {
            ui.push_id("experiment-question", |ui| {
                field(ui, l.t("Question ID", "ID pytania"), &mut self.question.id);
                text_field(
                    ui,
                    l.t("Question text", "Treść pytania"),
                    &mut self.question.text,
                    2,
                );
            });
        }
        reveal_focus(ui.checkbox(
            &mut self.protocol_on,
            l.t("Authored protocol", "Protokół badawczy"),
        ));
        if self.protocol_on {
            ui.push_id("experiment-protocol", |ui| {
                field(
                    ui,
                    l.t("Protocol ID", "ID protokołu"),
                    &mut self.protocol_id,
                );
                field(
                    ui,
                    l.t("Protocol revision", "Rewizja protokołu"),
                    &mut self.protocol_revision,
                );
                text_field(
                    ui,
                    l.t("Protocol description", "Opis protokołu"),
                    &mut self.protocol_description,
                    2,
                );
            });
        }
    }

    pub(super) fn apply(&self, model: &mut model::Model) -> Result<()> {
        let question = self.question_on.then(|| self.question.clone());
        let protocol = if self.protocol_on {
            let revision = self
                .protocol_revision
                .parse()
                .map_err(|_| Error("protocol revision must be a nonnegative integer".into()))?;
            Some(AuthoredProtocol {
                id: self.protocol_id.clone(),
                revision,
                description: self.protocol_description.clone(),
            })
        } else {
            None
        };
        let note = (question.is_some() || protocol.is_some())
            .then_some(LineageNote { question, protocol });
        if self.existing {
            model.edit_experiment_notes(&self.reference.id, note)
        } else {
            let mut reference = self.reference.clone();
            reference.lineage = note;
            model.add_experiment(reference)
        }
    }
}

pub(super) fn study(
    ui: &mut Ui,
    l: Lang,
    manifest: &Manifest,
    node: &Node,
    return_focus: Option<&str>,
) -> Option<Edit> {
    let mut edit = None;
    ui.push_id(("study-experiments", &node.id), |ui| {
        if !disclosure(ui, "show", l.t("Experiments", "Eksperymenty")) && return_focus.is_none() {
            return;
        }
        let scope = (node.kind == Kind::Group).then(|| manifest.scope(&node.id));
        let records = manifest
            .experiments
            .iter()
            .filter(|e| {
                scope
                    .as_ref()
                    .map_or_else(|| e.node == node.id, |scope| scope.contains(&e.node))
            })
            .collect::<Vec<_>>();
        let count = records.len();
        if count == 0 {
            ui.weak(l.t(
                "No experiments declared",
                "Brak zadeklarowanych eksperymentów",
            ));
        } else {
            ui.weak(format!(
                "{} · {count}",
                l.t("Declared experiments", "Zadeklarowane eksperymenty")
            ));
        }
        if let Some(rank) = return_focus.and_then(|id| records.iter().position(|e| e.id == id)) {
            show_item(ui, "study-experiment-page", rank);
        }
        for reference in &records[page(ui, l, "study-experiment-page", count)] {
            ui.push_id(&reference.id, |ui| {
                if node.kind == Kind::Group {
                    ui.label(experiment_caption(manifest, reference));
                    return;
                }
                let response = reveal_focus(ui.button(format!(
                    "{} · {}",
                    l.t("Edit notes", "Edytuj notatki"),
                    reference.id,
                )));
                if return_focus == Some(reference.id.as_str()) {
                    response.request_focus();
                    response.scroll_to_me(None);
                }
                if response.clicked() {
                    edit = Some(Edit::Experiment(Box::new(Draft::new(
                        (*reference).clone(),
                        true,
                    ))));
                }
            });
        }
        if node.kind == Kind::Research {
            let repos = data_repositories(manifest, &node.id);
            let response = reveal_focus(ui.add_enabled(
                !repos.is_empty(),
                egui::Button::new(l.t("Add experiment", "Dodaj eksperyment")),
            ));
            if return_focus == Some("") {
                response.request_focus();
                response.scroll_to_me(None);
            }
            if response.clicked() {
                let repo = if repos.len() == 1 {
                    repos.keys().next().unwrap().to_string()
                } else {
                    String::new()
                };
                let draft = Draft::new(
                    ExperimentRef {
                        id: String::new(),
                        node: node.id.clone(),
                        repo,
                        manifest: String::new(),
                        dataset: String::new(),
                        name: None,
                        summary: None,
                        claim: None,
                        runs: Default::default(),
                        results: Default::default(),
                        data: None,
                        lineage: None,
                        history: None,
                    },
                    false,
                );
                edit = Some(Edit::Experiment(Box::new(draft)));
            }
            if repos.is_empty() {
                ui.weak(l.t(
                    "Add a Data binding to this study first.",
                    "Najpierw dodaj powiązanie danych do tego badania.",
                ));
            }
        }
    });
    edit
}

fn experiment_caption(manifest: &Manifest, reference: &ExperimentRef) -> String {
    let name = manifest
        .nodes
        .iter()
        .find(|node| node.id == reference.node)
        .map_or(reference.node.as_str(), |node| &node.name);
    format!("{} · {} · {}", name, reference.node, reference.id)
}

pub(in crate::solution) fn review(ui: &mut Ui, l: Lang, manifest: &Manifest) {
    if manifest.experiments.is_empty() {
        return;
    }
    ui.push_id(
        ("experiment-review", &manifest.lab_id, &manifest.solution_id),
        |ui| {
            if !disclosure(
                ui,
                "show",
                l.t("Experiment declarations", "Deklaracje eksperymentów"),
            ) {
                return;
            }
            let selected_id = ui.make_persistent_id("selected");
            let choices = manifest
                .experiments
                .iter()
                .map(|e| (e.id.clone(), experiment_caption(manifest, e)))
                .collect::<Vec<_>>();
            let mut selected = ui
                .data(|d| d.get_temp::<String>(selected_id))
                .unwrap_or_default();
            if !choices.iter().any(|(id, _)| id == &selected) {
                selected.clone_from(&choices[0].0);
            }
            choose(
                ui,
                l,
                l.t("Experiment", "Eksperyment"),
                "pick",
                &mut selected,
                &choices,
            );
            ui.data_mut(|d| d.insert_temp(selected_id, selected.clone()));
            if let Some(reference) = manifest.experiments.iter().find(|e| e.id == selected) {
                ui.push_id(&reference.id, |ui| {
                    source(ui, l, manifest, reference);
                    if let Some(note) = &reference.lineage {
                        if disclosure(ui, "notes", l.t("Authored notes", "Notatki autora")) {
                            notes(ui, l, note);
                        }
                    }
                });
            }
        },
    );
}

fn source(ui: &mut Ui, l: Lang, manifest: &Manifest, reference: &ExperimentRef) {
    identifier(
        ui,
        l.t("Stable experiment ID", "Stałe ID eksperymentu"),
        &reference.id,
    );
    identifier(ui, l.t("Study ID", "ID badania"), &reference.node);
    identifier(
        ui,
        l.t("Data repository", "Repozytorium danych"),
        &reference.repo,
    );
    ui.label(format!(
        "{} · {}",
        l.t("Contract JSON", "Kontrakt JSON"),
        reference.manifest
    ));
    ui.label(format!(
        "{} · {}",
        l.t("Dataset CSV", "Zbiór danych CSV"),
        reference.dataset
    ));
    show_roots(ui, l, manifest, reference);
    if let Some(history) = &reference.history {
        ui.label(format!(
            "{} · {}",
            l.t("Declared history", "Zadeklarowana historia"),
            history.path
        ));
        identifier(ui, l.t("History digest", "Skrót historii"), &history.sha256);
    }
}

fn show_roots(ui: &mut Ui, l: Lang, manifest: &Manifest, reference: &ExperimentRef) {
    let roots = experiment_roots(
        manifest,
        &reference.node,
        &reference.repo,
        &reference.manifest,
        &reference.dataset,
        reference.history.as_ref().map(|h| h.path.as_str()),
    );
    roots_row(
        ui,
        l.t("Matching Data roots", "Pasujące zakresy danych"),
        &roots,
    );
}

fn roots_row(ui: &mut Ui, label: &str, roots: &[&str]) {
    ui.horizontal_wrapped(|ui| {
        ui.weak(format!("{label} · {}", roots.len()));
        for root in roots {
            ui.monospace(*root);
        }
    });
}

fn notes(ui: &mut Ui, l: Lang, note: &LineageNote) {
    if let Some(question) = &note.question {
        ui.push_id("question", |ui| {
            ui.strong(format!("{} · {}", l.t("Question", "Pytanie"), question.id));
            excerpt(
                ui,
                &question.text,
                l.t("Show full question", "Pokaż całe pytanie"),
                l.t("Hide full question", "Zwiń pytanie"),
            );
        });
    }
    if let Some(protocol) = &note.protocol {
        ui.push_id("protocol", |ui| {
            ui.strong(format!(
                "{} · {}@{}",
                l.t("Protocol", "Protokół"),
                protocol.id,
                protocol.revision
            ));
            excerpt(
                ui,
                &protocol.description,
                l.t("Show full protocol", "Pokaż cały protokół"),
                l.t("Hide full protocol", "Zwiń protokół"),
            );
        });
    }
}
