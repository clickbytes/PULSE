use super::*;
use widgets::{field, page, reveal_focus};

pub(super) fn button(ui: &mut Ui, label: &str) -> bool {
    reveal_focus(ui.button(label)).clicked()
}

pub(super) fn caption(name: &str, id: &str) -> String {
    format!("{name} · {id}")
}

/// A paged disclosure keeps the options in the normal keyboard tab order.
pub(super) fn choose(
    ui: &mut Ui,
    l: Lang,
    label: &str,
    key: &str,
    selected: &mut String,
    items: &[(String, String)],
) -> egui::Response {
    ui.push_id(key, |ui| {
        let current = items
            .iter()
            .find(|(id, _)| id == selected)
            .map_or_else(|| l.t("Choose", "Wybierz"), |(_, title)| title.as_str());
        let state = ui.make_persistent_id("open");
        let mut open = ui.data(|data| data.get_temp::<bool>(state).unwrap_or_default());
        let label = format!("{label} · {current}");
        let marker = if open { "-" } else { "+" };
        let toggle = reveal_focus(ui.button(format!("{marker} {label}"))).accessible_name(label);
        if toggle.clicked() {
            open = !open;
        }
        if open {
            for (id, title) in &items[page(ui, l, "options", items.len())] {
                let choice = ui
                    .push_id(id, |ui| {
                        reveal_focus(ui.selectable_label(selected == id, title))
                    })
                    .inner;
                if choice.clicked() {
                    selected.clone_from(id);
                    toggle.request_focus();
                    open = false;
                }
            }
        }
        if open {
            ui.data_mut(|data| data.insert_temp(state, true));
        } else {
            ui.data_mut(|data| data.remove::<bool>(state));
        }
        toggle
    })
    .inner
}

pub(super) fn focused_field(ui: &mut Ui, title: &str, value: &mut String, focus: &mut bool) {
    let label = ui.label(title);
    let response = reveal_focus(
        ui.add(
            egui::TextEdit::singleline(value)
                .desired_width(f32::INFINITY)
                .hint_text(title),
        )
        .labelled_by(label.id),
    );
    if std::mem::take(focus) {
        response.request_focus();
    }
}

pub(super) fn binding(
    ui: &mut Ui,
    l: Lang,
    repos: &[(String, String)],
    value: &mut Binding,
    fixed_main: bool,
    focus_repository: &mut bool,
) {
    let response = choose(
        ui,
        l,
        l.t("Repository", "Repozytorium"),
        "repository",
        &mut value.repo,
        repos,
    );
    if std::mem::take(focus_repository) {
        response.request_focus();
    }
    if fixed_main {
        ui.label(format!("{} · {}", l.t("Role", "Rola"), l.role(Role::Main)));
    } else {
        ui.label(l.t("Role", "Rola"));
        ui.horizontal_wrapped(|ui| {
            for role in [
                Role::Main,
                Role::Records,
                Role::Code,
                Role::Data,
                Role::Reference,
            ] {
                reveal_focus(ui.selectable_value(&mut value.role, role, l.role(role)));
            }
        });
    }
    field(
        ui,
        l.t("Repository root", "Zakres w repozytorium"),
        &mut value.root,
    );
    ui.weak(l.t(
        "Use . for the whole repository.",
        "Użyj . dla całego repozytorium.",
    ));
}

pub(super) fn uses(ui: &mut Ui, l: Lang, manifest: &Manifest, repo: &str) {
    if repo.is_empty() {
        return;
    }
    let affected: Vec<_> = manifest.uses(repo).collect();
    ui.weak(format!(
        "{} · {}",
        l.t(
            "Study bindings for this repository",
            "Powiązania badań z tym repozytorium"
        ),
        affected.len()
    ));
    for (node, binding) in &affected[page(ui, l, ("repository-uses", repo), affected.len())] {
        ui.label(format!(
            "{} · {} · {}",
            caption(&node.name, &node.id),
            l.role(binding.role),
            binding.root
        ));
    }
}

pub(super) fn error(ui: &mut Ui, l: Lang, problem: Option<&str>) {
    if let Some(problem) = problem {
        ui.colored_label(
            theme::AMBER(),
            format!("{} · {problem}", l.t("Change rejected", "Odrzucono zmianę")),
        );
    }
}
