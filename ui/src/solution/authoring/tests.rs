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
    window_for(manifest, polish)
}

fn window_for(manifest: Manifest, polish: bool) -> Window {
    window_sized(manifest, polish, egui::vec2(440., 800.))
}

fn window_sized(manifest: Manifest, polish: bool, size: egui::Vec2) -> Window {
    Harness::builder()
        .with_size(size)
        .with_context_setup(theme::apply)
        .with_accessibility_check(true)
        .build_ui_state(
            move |ui, form| {
                egui::ScrollArea::vertical().show(ui, |ui| form.show(ui, Lang(polish)));
            },
            Form::new(manifest),
        )
}

#[test]
fn experiment_source_and_both_notes_fit_responsive_keyboard_layout() {
    let raw = r#"{
        "formatVersion":1,"framework":"research-boilerplate",
        "labId":"lab","solutionId":"program","entry":"core",
        "repositories":[{"id":"main","name":"Methods"},{"id":"metrics","name":"Measurements"}],
        "nodes":[{"id":"core","name":"Original study","kind":"research",
                  "bindings":[{"repo":"main","role":"main","root":"."},
                              {"repo":"metrics","role":"data","root":"bench"}]}]
    }"#;
    for (width, l) in [(440., Lang(true)), (1180., Lang(false))] {
        let mut h = window_sized(Manifest::parse(raw).unwrap(), l.0, egui::vec2(width, 760.));
        press(&mut h, l.t("Experiments", "Eksperymenty"));
        press(&mut h, l.t("Add experiment", "Dodaj eksperyment"));
        press(&mut h, l.t("Authored question", "Pytanie badawcze"));
        press(&mut h, l.t("Authored protocol", "Protokół badawczy"));

        let field = |label, role| {
            h.query_all_by_label(label)
                .find(|node| node.accesskit_node().role() == role)
                .expect("visible authoring field")
                .rect()
        };
        let source = field(
            l.t("Dataset CSV path", "Ścieżka zbioru danych CSV"),
            egui::accesskit::Role::TextInput,
        );
        let question = field(
            l.t("Question text", "Treść pytania"),
            egui::accesskit::Role::MultilineTextInput,
        );
        let protocol = field(
            l.t("Protocol description", "Opis protokołu"),
            egui::accesskit::Role::MultilineTextInput,
        );
        assert!(question.max.y < protocol.min.y);
        for rect in [source, question, protocol] {
            assert!(rect.min.x >= 0. && rect.max.x <= width, "{rect:?}");
        }
        let apply = l.t("Apply change", "Zastosuj zmianę");
        if width == 440. {
            assert!(source.max.y < question.min.y);
            h.get_by_label(apply).focus();
            h.run();
            assert!(h.get_by_label(apply).is_focused());
        } else {
            assert!(source.max.x < question.min.x);
            assert!(source.width() < 0.55 * width);
        }
        let footer = h.get_by_label(apply).rect();
        assert!(footer.min.y >= 0. && footer.max.y <= 760., "{footer:?}");
    }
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
        .find(|node| {
            matches!(
                node.accesskit_node().role(),
                egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
            )
        })
        .unwrap_or_else(|| panic!("missing labelled authoring field {label}"));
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

#[test]
fn narrow_keyboard_declares_an_experiment_with_identified_notes() {
    let manifest = Manifest::parse(r#"{
        "formatVersion":1,"framework":"research-boilerplate",
        "labId":"lab","solutionId":"program","entry":"core",
        "repositories":[{"id":"main","name":"Methods"},{"id":"metrics","name":"Measurements"},{"id":"reports","name":"Other data"}],
        "nodes":[{"id":"core","name":"Original study","kind":"research",
                  "bindings":[{"repo":"main","role":"main","root":"."},
                              {"repo":"metrics","role":"data","root":"bench"},
                              {"repo":"reports","role":"data","root":"."}]}]
    }"#).unwrap();
    let mut h = window_for(manifest, false);
    press(&mut h, "Experiments");
    press(&mut h, "Add experiment");
    assert!(h
        .query_all_by_label("Experiment ID")
        .any(|n| n.is_focused()));
    text(&mut h, "Experiment ID", "latency-trial");
    press(&mut h, "Data repository · Choose");
    assert!(h.query_by_label("Methods · main").is_none());
    press(&mut h, "Measurements · metrics");
    text(&mut h, "Contract JSON path", "bench/run/contract.json");
    text(&mut h, "Dataset CSV path", "outside/rows.csv");
    press(&mut h, "Apply change");
    assert!(h.state().pending_edits());
    assert!(h.state().manifest().experiments.is_empty());
    text(&mut h, "Dataset CSV path", "bench/run/rows.csv");
    h.get_by_label("Matching Data roots · 1");
    press(&mut h, "Authored question");
    text(&mut h, "Question ID", "Q-budget");
    text(
        &mut h,
        "Question text",
        "Is response time within the declared budget?",
    );
    press(&mut h, "Authored protocol");
    text(&mut h, "Protocol ID", "latency");
    text(&mut h, "Protocol revision", "2");
    text(
        &mut h,
        "Protocol description",
        "Compare each workload to its signed budget.",
    );
    press(&mut h, "Apply change");
    assert!(h.get_by_label("Edit notes · latency-trial").is_focused());
    let reference = &h.state().manifest().experiments[0];
    assert_eq!((&*reference.node, &*reference.repo), ("core", "metrics"));
    assert_eq!(reference.dataset, "bench/run/rows.csv");
    assert!(reference.history.is_none());
    let lineage = reference.lineage.as_ref().unwrap();
    assert_eq!(lineage.question.as_ref().unwrap().id, "Q-budget");
    assert_eq!(lineage.protocol.as_ref().unwrap().revision, 2);
}

#[test]
fn polish_note_edit_preserves_exact_source_history_and_other_settings() {
    let raw = include_str!("../../../../docs/examples/experiments/history.solution.json");
    let mut h = window_for(Manifest::parse(raw).unwrap(), true);
    let mut expected = serde_json::to_value(h.state().manifest()).unwrap();
    press(&mut h, "Eksperymenty");
    h.get_by_label("SEED · seed · seed-grid");
    h.get_by_label("SYNAPSE · synapse · synapse-budget");
    assert!(h.query_by_label("Dodaj eksperyment").is_none());

    press(&mut h, "SEED · seed");
    press(&mut h, "Eksperymenty");
    press(&mut h, "Edytuj notatki · seed-grid");
    assert!(h.get_by_label("Pytanie badawcze").is_focused());
    assert!(h.query_by_label("Ścieżka kontraktu JSON").is_none());
    h.get_by_label("Zadeklarowana historia · history.json");
    text(
        &mut h,
        "Treść pytania",
        "Czy dokładniejsze próbkowanie zmienia ocenę?",
    );
    press(&mut h, "Zastosuj zmianę");
    assert!(h.get_by_label("Edytuj notatki · seed-grid").is_focused());
    expected["experiments"][0]["lineage"]["question"]["text"] =
        "Czy dokładniejsze próbkowanie zmienia ocenę?".into();
    assert_eq!(
        serde_json::to_value(h.state().manifest()).unwrap(),
        expected
    );
}

#[test]
fn structure_review_switches_exact_qualified_declarations_without_local_inputs() {
    let raw = include_str!("../../../../docs/examples/experiments/history.solution.json");
    let mut h = Harness::builder()
        .with_size(egui::vec2(440., 800.))
        .with_context_setup(theme::apply)
        .with_accessibility_check(true)
        .build_ui_state(
            |ui, manifest| experiment_review(ui, Lang(false), manifest),
            Manifest::parse(raw).unwrap(),
        );
    h.get_by_label("Experiment declarations").click_accesskit();
    h.run();
    h.get_by_label("Dataset CSV · seed.csv");
    h.get_by_label("Declared history · history.json");
    h.get_by_label("Experiment · SEED · seed · seed-grid")
        .click_accesskit();
    h.run();
    h.get_by_label("SYNAPSE · synapse · synapse-budget")
        .click_accesskit();
    h.run();
    h.get_by_label("Experiment · SYNAPSE · synapse · synapse-budget");
    assert!(h
        .query_by_label("Declared history · history.json")
        .is_none());
    h.get_by_label("Matching Data roots · 1");
}
