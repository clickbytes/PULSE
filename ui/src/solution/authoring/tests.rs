use super::*;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};

type Window = Harness<'static, Form>;

fn window(polish: bool) -> Window {
    let manifest = Manifest::parse(
        r#"{
        "formatVersion":1,"framework":"research-boilerplate",
        "labId":"lab","solutionId":"program","entry":"core",
        "repositories":[{"id":"main","name":"Methods"}],
        "nodes":[{"id":"core","name":"Original study","kind":"research",
                  "bindings":[{"repo":"main","role":"main","root":"."}]}]
    }"#,
    )
    .unwrap();
    Harness::builder()
        .with_size(egui::vec2(440., 800.))
        .with_context_setup(theme::apply)
        .with_accessibility_check(true)
        .build_ui_state(
            move |ui, form| {
                egui::ScrollArea::vertical().show(ui, |ui| form.show(ui, Lang(polish)));
            },
            Form::new(manifest),
        )
}

fn press(h: &mut Window, caption: &str) {
    h.get_by_label(caption).focus();
    h.run();
    assert!(h.get_by_label(caption).is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
}

fn text(h: &mut Window, label: &str, value: &str) {
    let node = h
        .query_all_by_label(label)
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::TextInput)
        .expect("labelled authoring field");
    node.focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text(value.into()));
    h.run();
}

#[test]
fn keyboard_adds_second_study_and_reuses_repository_without_rewriting_ids() {
    let mut h = window(false);
    press(&mut h, "Add repository");
    assert!(h.state().pending_edits());
    text(&mut h, "Repository ID", "metrics");
    text(&mut h, "Display name", "Measurements");
    press(&mut h, "Apply change");
    assert!(!h.state().pending_edits());

    press(&mut h, "Add study");
    text(&mut h, "Study ID", "replica");
    text(&mut h, "Display name", "Independent replication");
    press(&mut h, "Apply change");

    press(&mut h, "Add binding");
    assert!(h.get_by_label("Repository · Methods · main").is_focused());
    press(&mut h, "Repository · Methods · main");
    press(&mut h, "Measurements · metrics");
    assert!(h
        .get_by_label("Repository · Measurements · metrics")
        .is_focused());
    assert!(h.query_by_label("Measurements · metrics").is_none());
    text(&mut h, "Repository root", "shared");
    press(&mut h, "Apply change");

    press(&mut h, "Study or group · Independent replication · replica");
    press(&mut h, "Original study · core");
    press(&mut h, "Add binding");
    press(&mut h, "Repository · Methods · main");
    assert!(h.query_by_label("Measurements · metrics").is_some());
    press(&mut h, "Discard change");
    assert!(h
        .get_by_label("Study or group · Original study · core")
        .is_focused());
    press(&mut h, "Add binding");
    assert!(h.query_by_label("Measurements · metrics").is_none());
    press(&mut h, "Repository · Methods · main");
    press(&mut h, "Measurements · metrics");
    text(&mut h, "Repository root", "shared");
    press(&mut h, "Apply change");

    let manifest = h.state().manifest();
    let group = manifest
        .nodes
        .iter()
        .find(|node| node.id == manifest.entry)
        .unwrap();
    assert_eq!(group.children, ["core", "replica"]);
    assert_eq!(manifest.solution_id, "program");
    assert_eq!(
        manifest.nodes.iter().find(|n| n.id == "core").unwrap().name,
        "Original study"
    );
    let uses = manifest.uses("metrics").collect::<Vec<_>>();
    assert_eq!(uses.len(), 2);
    for (_, binding) in uses {
        assert_eq!(binding.root, "shared");
        assert_eq!(binding.role, Role::Data);
    }
    assert!(!h.state().pending_edits());
}

#[test]
fn rejected_polish_root_stays_editable_and_discard_preserves_the_original() {
    let mut h = window(true);
    press(&mut h, "Edytuj powiązanie · Główne · main · .");
    text(&mut h, "Zakres w repozytorium", "../local");
    press(&mut h, "Zastosuj zmianę");
    assert!(h.state().pending_edits());
    assert_eq!(h.state().manifest().nodes[0].bindings[0].root, ".");
    assert!(h
        .state()
        .problem
        .as_deref()
        .is_some_and(|p| p.contains("unsafe")));
    press(&mut h, "Odrzuć zmianę");
    assert!(!h.state().pending_edits());
    h.get_by_label("Struktura poprawna");

    press(&mut h, "Edytuj nazwę elementu");
    text(&mut h, "Nazwa", "Badanie po zmianie");
    press(&mut h, "Zastosuj zmianę");
    let node = &h.state().manifest().nodes[0];
    assert_eq!(node.id, "core");
    assert_eq!(node.name, "Badanie po zmianie");

    press(&mut h, "Dodaj grupę");
    text(&mut h, "ID grupy", "program");
    text(&mut h, "Nazwa", "Program badań");
    press(&mut h, "Zastosuj zmianę");
    let manifest = h.state().manifest();
    assert_eq!(manifest.entry, "program");
    assert_eq!(
        manifest
            .nodes
            .iter()
            .find(|n| n.id == "program")
            .unwrap()
            .children,
        ["core"]
    );
}

#[test]
fn repository_removal_confirms_exact_unused_id_and_can_be_cancelled() {
    let mut h = window(false);
    for id in ["sibling", "other"] {
        press(&mut h, "Add repository");
        text(&mut h, "Repository ID", id);
        text(&mut h, "Display name", "Same label");
        press(&mut h, "Apply change");
    }
    press(&mut h, "Review repository removal");
    assert!(h.get_by_label("Discard change").is_focused());
    h.get_by_label("Same label · other");
    press(&mut h, "Discard change");
    assert_eq!(h.state().manifest().repositories.len(), 3);
    assert!(h
        .get_by_label("Repository · Same label · other")
        .is_focused());

    press(&mut h, "Review repository removal");
    press(&mut h, "Remove repository");
    let ids: Vec<_> = h
        .state()
        .manifest()
        .repositories
        .iter()
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(ids, ["main", "sibling"]);
    assert!(!h.state().pending_edits());
}
