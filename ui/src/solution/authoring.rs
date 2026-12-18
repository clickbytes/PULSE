use super::*;
use fields::{button, caption, choose, uses};
use widgets::{card, page, reveal_focus, Lang};

mod dashboard;
mod editor;
mod experiments;
mod fields;
mod model;

use editor::{Action, Change, Edit};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Repositories,
    Studies,
    Experiments,
    Dashboard,
}

pub(super) fn experiment_review(ui: &mut Ui, l: Lang, manifest: &Manifest) {
    experiments::review(ui, l, manifest);
}

pub(super) struct Form {
    model: model::Model,
    repository: String,
    node: String,
    edit: Option<Edit>,
    problem: Option<String>,
    focus_editor: bool,
    edit_revision: usize,
    return_focus: Option<Section>,
    return_experiment: String,
    structure_problem: Option<String>,
}

impl Form {
    pub(super) fn new(manifest: Manifest) -> Self {
        let model = model::Model::new(manifest);
        let manifest = model.manifest();
        Self {
            repository: manifest
                .repositories
                .first()
                .map_or_else(String::new, |r| r.id.clone()),
            node: manifest.entry.clone(),
            structure_problem: model.validate().err().map(|error| error.0),
            model,
            edit: None,
            problem: None,
            focus_editor: false,
            edit_revision: 0,
            return_focus: None,
            return_experiment: String::new(),
        }
    }

    pub(super) fn manifest(&self) -> &Manifest {
        self.model.manifest()
    }

    pub(super) fn pending_edits(&self) -> bool {
        self.edit.is_some()
    }

    pub(super) fn show(&mut self, ui: &mut Ui, l: Lang) {
        let manifest = self.model.manifest();
        let form_id = egui::IdSalt::new((
            "solution-authoring",
            &manifest.lab_id,
            &manifest.solution_id,
        ));
        ui.push_id(form_id, |ui| {
            let repos = self
                .model
                .manifest()
                .repositories
                .iter()
                .map(|r| (r.id.clone(), caption(&r.name, &r.id)))
                .collect::<Vec<_>>();
            if let Some(edit) = &mut self.edit {
                let section = match edit {
                    Edit::NewRepository { .. }
                    | Edit::RenameRepository { .. }
                    | Edit::RemoveRepository { .. } => Section::Repositories,
                    Edit::Experiment(_) => Section::Experiments,
                    Edit::Dashboard(_) => Section::Dashboard,
                    _ => Section::Studies,
                };
                let mut action = None;
                ui.push_id(("draft-change", self.edit_revision), |ui| {
                    card(ui, l.t("Draft change", "Zmiana w szkicu"), |ui| {
                        action = edit.show(
                            ui,
                            l,
                            self.model.manifest(),
                            &repos,
                            self.problem.as_deref(),
                            &mut self.focus_editor,
                        );
                    });
                });
                let Some(action) = action else {
                    return;
                };
                let result = match action {
                    Action::Apply => edit.apply(&mut self.model),
                    Action::RemoveBinding => edit.remove(&mut self.model),
                    Action::Discard => {
                        if let Edit::Experiment(draft) = edit {
                            self.return_experiment = draft.existing_target();
                        }
                        self.edit = None;
                        self.problem = None;
                        self.return_focus = Some(section);
                        return;
                    }
                };
                match result {
                    Ok(change) => {
                        match change {
                            Change::Repository(id) => self.repository = id,
                            Change::RepositoryRemoved => {
                                self.repository = self
                                    .model
                                    .manifest()
                                    .repositories
                                    .first()
                                    .map_or_else(String::new, |repo| repo.id.clone());
                            }
                            Change::Node(id) => self.node = id,
                            Change::Experiment(id) => self.return_experiment = id,
                            Change::Binding | Change::Dashboard => {}
                        }
                        self.edit = None;
                        self.problem = None;
                        self.structure_problem = None;
                        self.return_focus = Some(section);
                    }
                    Err(error) => self.problem = Some(error.0),
                }
                return;
            }
            let mut edit = None;
            widgets::paired(ui, |ui, side| {
                let selected = match side {
                    0 => self.repositories(ui, l, &repos),
                    _ => self.studies(ui, l, &repos),
                };
                if selected.is_some() {
                    edit = selected;
                }
            });
            let layout = reveal_focus(ui.button(l.t("Edit dashboard", "Edytuj pulpit")));
            if self.return_focus == Some(Section::Dashboard) {
                layout.request_focus();
                layout.scroll_to_me(None);
                self.return_focus = None;
            }
            if layout.clicked() {
                edit = Some(Edit::Dashboard(model::Dashboard::new(
                    self.model.manifest(),
                )));
            }
            if let Some(edit) = edit {
                self.edit = Some(edit);
                self.edit_revision = self.edit_revision.wrapping_add(1);
                self.focus_editor = true;
            }
            if let Some(problem) = &self.structure_problem {
                fields::error(ui, l, Some(problem));
            } else {
                ui.label(l.t("Structure valid", "Struktura poprawna"));
            }
        });
    }

    fn repositories(&mut self, ui: &mut Ui, l: Lang, repos: &[(String, String)]) -> Option<Edit> {
        let mut edit = None;
        card(ui, l.t("Repositories", "Repozytoria"), |ui| {
            let selector = choose(
                ui,
                l,
                l.t("Repository", "Repozytorium"),
                "repo",
                &mut self.repository,
                repos,
            );
            if self.return_focus == Some(Section::Repositories) {
                selector.request_focus();
                self.return_focus = None;
            }
            ui.horizontal_wrapped(|ui| {
                if button(ui, l.t("Add repository", "Dodaj repozytorium")) {
                    edit = Some(Edit::NewRepository {
                        id: String::new(),
                        name: String::new(),
                    });
                }
                if let Some(r) = self
                    .model
                    .manifest()
                    .repositories
                    .iter()
                    .find(|r| r.id == self.repository)
                {
                    if button(ui, l.t("Edit repository name", "Edytuj nazwę repozytorium")) {
                        edit = Some(Edit::RenameRepository {
                            id: r.id.clone(),
                            name: r.name.clone(),
                        });
                    }
                    let unused = self.model.manifest().uses(&r.id).next().is_none();
                    if reveal_focus(ui.add_enabled(
                        unused,
                        egui::Button::new(l.t(
                            "Review repository removal",
                            "Sprawdź usunięcie repozytorium",
                        )),
                    ))
                    .clicked()
                    {
                        edit = Some(Edit::RemoveRepository {
                            id: r.id.clone(),
                            name: r.name.clone(),
                        });
                    }
                }
            });
            uses(ui, l, self.model.manifest(), &self.repository);
        });
        edit
    }

    fn studies(&mut self, ui: &mut Ui, l: Lang, repos: &[(String, String)]) -> Option<Edit> {
        let manifest = self.model.manifest();
        let nodes = manifest
            .nodes
            .iter()
            .map(|n| (n.id.clone(), caption(&n.name, &n.id)))
            .collect::<Vec<_>>();
        let mut edit = None;
        card(ui, l.t("Studies and groups", "Badania i grupy"), |ui| {
            let selector = choose(
                ui,
                l,
                l.t("Study or group", "Badanie lub grupa"),
                "node",
                &mut self.node,
                &nodes,
            );
            if self.return_focus == Some(Section::Studies) {
                selector.request_focus();
                self.return_focus = None;
            }
            let Some(node) = manifest.nodes.iter().find(|node| node.id == self.node) else {
                return;
            };
            let parents: Vec<_> = manifest
                .nodes
                .iter()
                .filter(|n| n.children.contains(&node.id))
                .collect();
            let groups: Vec<_> = if node.kind == Kind::Group {
                vec![(node.id.clone(), caption(&node.name, &node.id))]
            } else {
                parents
                    .iter()
                    .filter(|parent| parent.kind == Kind::Group)
                    .map(|parent| (parent.id.clone(), caption(&parent.name, &parent.id)))
                    .collect()
            };
            ui.label(l.t(
                if node.kind == Kind::Group {
                    "Group"
                } else {
                    "Study"
                },
                if node.kind == Kind::Group {
                    "Grupa"
                } else {
                    "Badanie"
                },
            ));
            ui.horizontal_wrapped(|ui| {
                if button(ui, l.t("Edit item name", "Edytuj nazwę elementu")) {
                    edit = Some(Edit::RenameNode {
                        id: node.id.clone(),
                        name: node.name.clone(),
                    });
                }
                if button(ui, l.t("Add study", "Dodaj badanie")) {
                    edit = Some(Edit::NewStudy {
                        parent: groups
                            .first()
                            .map_or_else(String::new, |(id, _)| id.clone()),
                        parents: groups,
                        id: String::new(),
                        name: String::new(),
                        main: new_binding(repos.first(), Role::Main),
                    });
                }
                if button(ui, l.t("Add group", "Dodaj grupę")) {
                    edit = Some(Edit::NewGroup {
                        child: node.id.clone(),
                        parent: parents.first().map_or_else(String::new, |p| p.id.clone()),
                        id: String::new(),
                        name: String::new(),
                    });
                }
            });
            if node.kind == Kind::Research {
                if let Some(binding_edit) = show_bindings(ui, l, node, repos) {
                    edit = Some(binding_edit);
                }
            }
            let restore_experiment = (self.return_focus == Some(Section::Experiments)).then(|| {
                self.return_focus = None;
                std::mem::take(&mut self.return_experiment)
            });
            if let Some(experiment) =
                experiments::study(ui, l, manifest, node, restore_experiment.as_deref())
            {
                edit = Some(experiment);
            }
            if !node.children.is_empty() {
                ui.label(format!(
                    "{} · {}",
                    l.t("Children", "Elementy podrzędne"),
                    node.children.len()
                ));
                for child in
                    &node.children[page(ui, l, ("children", &node.id), node.children.len())]
                {
                    let display = nodes
                        .iter()
                        .find(|(id, _)| id == child)
                        .map_or(child, |(_, label)| label);
                    if button(ui, display) {
                        self.node = child.clone();
                    }
                }
            }
        });
        edit
    }
}

fn new_binding(repo: Option<&(String, String)>, role: Role) -> Binding {
    Binding {
        repo: repo.map_or_else(String::new, |(id, _)| id.clone()),
        root: ".".into(),
        role,
    }
}

fn show_bindings(ui: &mut Ui, l: Lang, node: &Node, repos: &[(String, String)]) -> Option<Edit> {
    let mut edit = None;
    ui.push_id(&node.id, |ui| {
        ui.strong(l.t("Study bindings", "Powiązania badania"));
        let range = page(ui, l, "bindings", node.bindings.len());
        for index in range {
            let binding = &node.bindings[index];
            ui.push_id(index, |ui| {
                let label = format!(
                    "{} · {} · {} · {}",
                    l.t("Edit binding", "Edytuj powiązanie"),
                    l.role(binding.role),
                    binding.repo,
                    binding.root
                );
                if reveal_focus(ui.button(label)).clicked() {
                    edit = Some(Edit::Binding {
                        study: node.id.clone(),
                        index: Some(index),
                        value: binding.clone(),
                    });
                }
            });
        }
        if button(ui, l.t("Add binding", "Dodaj powiązanie")) {
            edit = Some(Edit::Binding {
                study: node.id.clone(),
                index: None,
                value: new_binding(repos.first(), Role::Data),
            });
        }
    });
    edit
}

#[cfg(test)]
mod tests;
