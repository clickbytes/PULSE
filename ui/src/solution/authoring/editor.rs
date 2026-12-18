use super::*;
use fields::{binding, button, caption, choose, error, focused_field, uses};
use widgets::{field, reveal_focus};

pub(super) enum Edit {
    NewRepository {
        id: String,
        name: String,
    },
    RenameRepository {
        id: String,
        name: String,
    },
    RemoveRepository {
        id: String,
        name: String,
    },
    RenameNode {
        id: String,
        name: String,
    },
    NewStudy {
        parent: String,
        parents: Vec<(String, String)>,
        id: String,
        name: String,
        main: Binding,
    },
    NewGroup {
        child: String,
        parent: String,
        id: String,
        name: String,
    },
    Binding {
        study: String,
        index: Option<usize>,
        value: Binding,
    },
    Experiment(Box<experiments::Draft>),
    Dashboard(model::Dashboard),
}

pub(super) enum Change {
    Repository(String),
    RepositoryRemoved,
    Node(String),
    Binding,
    Experiment(String),
    Dashboard,
}

pub(super) enum Action {
    Apply,
    RemoveBinding,
    Discard,
}

impl Edit {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        manifest: &Manifest,
        repos: &[(String, String)],
        problem: Option<&str>,
        focus_editor: &mut bool,
    ) -> Option<Action> {
        if let Self::RemoveRepository { id, name } = self {
            ui.strong(l.t(
                "Remove unused repository?",
                "Usunąć nieużywane repozytorium?",
            ));
            ui.label(caption(name, id));
            error(ui, l, problem);
            return ui
                .horizontal_wrapped(|ui| {
                    if button(ui, l.t("Remove repository", "Usuń repozytorium")) {
                        Some(Action::Apply)
                    } else if focus(ui, l.t("Discard change", "Odrzuć zmianę"), focus_editor) {
                        Some(Action::Discard)
                    } else {
                        None
                    }
                })
                .inner;
        }
        let mut remove = false;
        match self {
            Self::NewRepository { id, name } => {
                ui.strong(l.t("New repository", "Nowe repozytorium"));
                focused_field(
                    ui,
                    l.t("Repository ID", "ID repozytorium"),
                    id,
                    focus_editor,
                );
                field(ui, l.t("Display name", "Nazwa"), name);
                ui.weak(l.t(
                    "The local copy is set separately.",
                    "Lokalną kopię ustawia się osobno.",
                ));
            }
            Self::RenameRepository { id, name } | Self::RenameNode { id, name } => {
                ui.strong(l.t("Edit name", "Edytuj nazwę"));
                ui.label(format!("{} · {id}", l.t("Stable ID", "Stałe ID")));
                focused_field(ui, l.t("Display name", "Nazwa"), name, focus_editor);
            }
            Self::RemoveRepository { .. } => unreachable!("removal has its own confirmation"),
            Self::NewStudy {
                parent,
                parents,
                id,
                name,
                main,
            } => {
                ui.strong(l.t("New study", "Nowe badanie"));
                if parent.is_empty() {
                    ui.weak(l.t(
                        "The root group will contain both studies.",
                        "Grupa główna będzie zawierać oba badania.",
                    ));
                }
                if parents.len() > 1 {
                    choose(
                        ui,
                        l,
                        l.t("Parent group", "Grupa nadrzędna"),
                        "parent",
                        parent,
                        parents,
                    );
                }
                focused_field(ui, l.t("Study ID", "ID badania"), id, focus_editor);
                field(ui, l.t("Display name", "Nazwa"), name);
                binding(ui, l, repos, main, true, focus_editor);
                uses(ui, l, manifest, &main.repo);
            }
            Self::NewGroup {
                child,
                parent,
                id,
                name,
            } => {
                ui.strong(l.t("New group", "Nowa grupa"));
                ui.label(format!(
                    "{} · {child}",
                    l.t("Grouped item", "Grupowany element")
                ));
                let parents: Vec<_> = manifest
                    .nodes
                    .iter()
                    .filter(|node| node.children.contains(child))
                    .map(|node| (node.id.clone(), caption(&node.name, &node.id)))
                    .collect();
                if parents.len() > 1 {
                    choose(
                        ui,
                        l,
                        l.t("Parent branch", "Gałąź nadrzędna"),
                        "parent",
                        parent,
                        &parents,
                    );
                }
                focused_field(ui, l.t("Group ID", "ID grupy"), id, focus_editor);
                field(ui, l.t("Display name", "Nazwa"), name);
            }
            Self::Binding {
                study,
                index,
                value,
            } => {
                let title = index.map_or_else(
                    || l.t("New binding", "Nowe powiązanie").to_owned(),
                    |index| {
                        format!(
                            "{} · {}",
                            l.t("Edit binding", "Edytuj powiązanie"),
                            index + 1
                        )
                    },
                );
                ui.strong(format!("{title} · {study}"));
                binding(ui, l, repos, value, false, focus_editor);
                uses(ui, l, manifest, &value.repo);
                remove = index.is_some();
            }
            Self::Dashboard(draft) => dashboard::show(ui, l, draft, focus_editor),
            Self::Experiment(draft) => draft.show(ui, l, manifest, focus_editor),
        }
        error(ui, l, problem);
        ui.horizontal_wrapped(|ui| {
            if focus(ui, l.t("Apply change", "Zastosuj zmianę"), focus_editor) {
                Some(Action::Apply)
            } else if remove && button(ui, l.t("Remove binding", "Usuń powiązanie")) {
                Some(Action::RemoveBinding)
            } else if button(ui, l.t("Discard change", "Odrzuć zmianę")) {
                Some(Action::Discard)
            } else {
                None
            }
        })
        .inner
    }

    pub(super) fn apply(&self, model: &mut model::Model) -> Result<Change> {
        Ok(match self {
            Self::NewRepository { id, name } => {
                model.add_repository(Repository {
                    id: id.clone(),
                    name: name.clone(),
                })?;
                Change::Repository(id.clone())
            }
            Self::RenameRepository { id, name } => {
                model.rename_repository(id, name.clone())?;
                Change::Repository(id.clone())
            }
            Self::RemoveRepository { id, .. } => {
                model.remove_repository(id)?;
                Change::RepositoryRemoved
            }
            Self::RenameNode { id, name } => {
                model.rename_node(id, name.clone())?;
                Change::Node(id.clone())
            }
            Self::NewStudy {
                parent,
                id,
                name,
                main,
                ..
            } => {
                model.add_study(
                    (!parent.is_empty()).then_some(parent.as_str()),
                    id.clone(),
                    name.clone(),
                    main.clone(),
                )?;
                Change::Node(id.clone())
            }
            Self::NewGroup {
                child,
                parent,
                id,
                name,
            } => {
                model.group_child(
                    (!parent.is_empty()).then_some(parent.as_str()),
                    child,
                    id.clone(),
                    name.clone(),
                )?;
                Change::Node(id.clone())
            }
            Self::Dashboard(draft) => {
                model.apply_dashboard(draft)?;
                Change::Dashboard
            }
            Self::Experiment(draft) => {
                draft.apply(model)?;
                Change::Experiment(draft.return_target())
            }
            Self::Binding {
                study,
                index,
                value,
            } => {
                if let Some(index) = index {
                    model.replace_binding(study, *index, value.clone())?;
                } else {
                    model.add_binding(study, value.clone())?;
                }
                Change::Binding
            }
        })
    }

    pub(super) fn remove(&self, model: &mut model::Model) -> Result<Change> {
        let Self::Binding {
            study,
            index: Some(index),
            ..
        } = self
        else {
            unreachable!("remove is available only for an existing binding");
        };
        model.remove_binding(study, *index)?;
        Ok(Change::Binding)
    }
}

/// Focus the visible first editor action after entering or leaving an edit.
pub(super) fn focus(ui: &mut Ui, label: &str, request: &mut bool) -> bool {
    let response = reveal_focus(ui.button(label));
    if std::mem::take(request) {
        response.request_focus();
    }
    response.clicked()
}
