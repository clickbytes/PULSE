use super::*;
use crate::solution::testkit::*;
use crate::PulseApp;
use egui_kittest::{kittest::Queryable, Harness};

mod dashboard;

#[test]
fn unchanged_form_round_trips_the_exact_file_and_advanced_fields() {
    let raw = include_str!("../../../../docs/examples/experiments/annotated.solution.json");
    let mut wizard = Wizard::new(raw, Mapping::new()).unwrap();
    wizard.review().unwrap();
    assert_eq!(wizard.preview.unwrap().raw, raw);
    let unknown = raw.replacen('{', "{\"extension\": 3,", 1);
    let mut s = Studio {
        editor: unknown.clone(),
        ..Default::default()
    };
    s.start_wizard();
    assert!(s.failed && s.wizard.is_none());
    assert_eq!(s.editor, unknown);
}

type Window = Harness<'static, PulseApp>;

fn blank(size: egui::Vec2) -> Window {
    let mut app = PulseApp::new(None);
    app.model.solution.active = true;
    Harness::builder()
        .with_size(size)
        .with_max_steps(80)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app)
}

fn fill(h: &mut Window, label: &str, value: &str) {
    use egui_kittest::kittest::NodeT;
    h.query_all_by_label(label)
        .find(|n| {
            matches!(
                n.accesskit_node().role(),
                egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
            )
        })
        .unwrap_or_else(|| panic!("missing {label}"))
        .focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text(value.into()));
    h.run();
}

fn link_data(h: &mut Window) {
    press(h, "Add binding");
    press(h, "Repository · Main · main");
    press(h, "Measurements · measurements");
    fill(h, "Repository root", "series/a");
    press(h, "Apply change");
}

#[test]
fn keyboard_creates_portable_siblings_and_opens_one_shared_measurement() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("research.solution.json");
    let mut h = blank(VIEW);
    press(&mut h, "Single research");
    press(&mut h, "Add repository");
    fill(&mut h, "Repository ID", "measurements");
    fill(&mut h, "Display name", "Measurements");
    press(&mut h, "Apply change");
    link_data(&mut h);
    press(&mut h, "Add study");
    fill(&mut h, "Study ID", "replica");
    fill(&mut h, "Display name", "Replication");
    press(&mut h, "Apply change");
    link_data(&mut h);
    h.key_press(egui::Key::F5);
    settle(&mut h);
    press(&mut h, "Review structure");
    assert!(h.state().model.solution.workspace.is_none());
    let example = workspace();
    press(&mut h, "Git · measurements");
    let map = &h.state().model.solution.wizard.as_ref().unwrap().mapping;
    assert_eq!(map["measurements"].provider, Provider::Git);
    assert_eq!(map["main"].provider, Provider::Folder);
    press(&mut h, "Folder · measurements");
    fill(&mut h, "New file path", file.to_str().unwrap());
    for (id, source) in [("main", "papers"), ("measurements", "measurements")] {
        fill(
            &mut h,
            &format!("Local path · {id}"),
            example.mapping[source].path.to_str().unwrap(),
        );
    }
    assert!(!file.exists());
    press(&mut h, "Create file");
    let raw = std::fs::read_to_string(&file).unwrap();
    let m = Manifest::parse(&raw).unwrap();
    assert_eq!(m.uses("measurements").count(), 2);
    assert!(!raw.contains("local.json") && !raw.contains("provider") && !raw.contains("examples"));
    assert!(h.state().model.solution.workspace.is_none());
    press(&mut h, "Open created solution");
    let s = &h.state().model.solution;
    let active = s.workspace.as_ref().unwrap();
    assert_eq!(s.opened_from.manifest_path(), Some(file.as_path()));
    let shared = "measurements/series/a/latency.samples.json";
    assert_eq!(active.view.consumers[shared].len(), 2);
    for study in ["study", "replica"] {
        let key = format!("{}/{study}/main/claims/C-0013.md", m.lab_id);
        assert_eq!(
            active.view.documents[&key].measurement.as_deref(),
            Some(shared)
        );
    }
    let mut restored = Studio::default();
    restored.restore(&serde_json::to_value(&s.prefs).unwrap());
    let copy = root.path().join("copy.json");
    std::fs::write(&copy, &raw).unwrap();
    for (path, count) in [(&copy, 0), (&file, 2)] {
        restored.open(path);
        let ctx = egui::Context::default();
        for _ in 0..400 {
            restored.poll(&ctx);
            if restored.pending.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(
            !restored.failed && restored.pending.is_none(),
            "{}",
            restored.message
        );
        assert_eq!(restored.workspace.as_ref().unwrap().mapping.len(), count);
    }
}

fn rejected(h: &mut Window, label: &str) {
    h.get_by_label(label).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    for _ in 0..400 {
        h.step();
        if h.state().model.solution.pending.is_none() && h.state().model.solution.failed {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("expected failed {label}");
}

#[test]
fn created_bytes_must_match_before_local_sources_are_read() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("research.solution.json");
    std::fs::write(&file, "original").unwrap();
    let mut h = blank(egui::vec2(1180., 760.));
    click(&mut h, "Group");
    click(&mut h, "Review structure");
    fill(&mut h, "New file path", file.to_str().unwrap());
    rejected(&mut h, "Create file");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "original");
    let second = root.path().join("second.json");
    fill(&mut h, "New file path", second.to_str().unwrap());
    click(&mut h, "Create file");
    let mut raw = std::fs::read_to_string(&second).unwrap();
    raw.push(' ');
    std::fs::write(&second, raw).unwrap();
    rejected(&mut h, "Open created solution");
    let s = &h.state().model.solution;
    assert!(s.message.contains("manifest changed"));
    assert!(s.wizard.is_some() && s.workspace.is_none() && s.prefs.maps.is_empty());
}

#[cfg(feature = "snapshots")]
mod visual;

use crate::solution::testkit::startup_alias;

#[test]
fn same_bytes_through_a_redirected_directory_do_not_inherit_the_map() {
    let root = tempfile::tempdir().unwrap();
    let a = root.path().join("a");
    let b = root.path().join("b");
    std::fs::create_dir(&a).unwrap();
    std::fs::create_dir(&b).unwrap();
    let link = startup_alias::Alias::new(root.path().join("current"), &a);
    let path = link.0.join("research.solution.json");
    let mut h = blank(VIEW);
    press(&mut h, "Single research");
    press(&mut h, "Review structure");
    fill(&mut h, "New file path", path.to_str().unwrap());
    fill(&mut h, "Local path · main", a.to_str().unwrap());
    press(&mut h, "Create file");
    std::fs::copy(&path, b.join("research.solution.json")).unwrap();
    link.retarget(&b);
    rejected(&mut h, "Open created solution");
    let s = &h.state().model.solution;
    assert!(s.message.contains("manifest changed") && s.workspace.is_none());
    assert!(s.prefs.maps.is_empty());
}

#[test]
fn deleting_and_readding_the_same_repo_id_discards_its_path() {
    let mut h = blank(egui::vec2(440., 560.));
    press(&mut h, "Single research");
    for name in ["Old", "New"] {
        press(&mut h, "Add repository");
        fill(&mut h, "Repository ID", "aux");
        fill(&mut h, "Display name", name);
        press(&mut h, "Apply change");
        press(&mut h, "Review structure");
        if name == "Old" {
            fill(&mut h, "Local path · aux", "unused-location");
            press(&mut h, "Back to form");
            press(&mut h, "Review repository removal");
            press(&mut h, "Remove repository");
        }
    }
    let draft = h.state().model.solution.wizard.as_ref().unwrap();
    assert!(draft.mapping["aux"].path.as_os_str().is_empty());
}

#[test]
fn raw_editor_preview_does_not_mount_an_unrelated_same_alias() {
    let mut h = blank(VIEW);
    let s = &mut h.state_mut().model.solution;
    s.install(Box::new(workspace()), false);
    assert!(!s.mapping.is_empty());
    s.editor = s.editor.replace("sol-01", "unrelated");
    s.preview_editor();
    settle(&mut h);
    let s = &h.state().model.solution;
    let w = s.workspace.as_ref().unwrap();
    assert_eq!(w.manifest.solution_id, "unrelated");
    assert!(w.view.documents.is_empty() && w.mapping.is_empty());
}

#[test]
fn keyboard_declares_an_experiment_then_opens_the_authored_question() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("repo");
    let nested = source.join("tests/synapse");
    std::fs::create_dir_all(&nested).unwrap();
    for file in ["manifest.json", "synapse.csv"] {
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../fixtures/synapse")
                .join(file),
            nested.join(file),
        )
        .unwrap();
    }
    let file = dir.path().join("research.solution.json");
    let mut h = blank(VIEW);
    press(&mut h, "Single research");
    press(&mut h, "Add binding");
    fill(&mut h, "Repository root", "tests");
    press(&mut h, "Apply change");
    press(&mut h, "Experiments");
    press(&mut h, "Add experiment");
    fill(&mut h, "Experiment ID", "trial");
    fill(&mut h, "Contract JSON path", "tests/synapse/manifest.json");
    fill(&mut h, "Dataset CSV path", "tests/synapse/synapse.csv");
    press(&mut h, "Authored question");
    fill(&mut h, "Question ID", "Q-speed");
    fill(&mut h, "Question text", "Which item is over budget?");
    press(&mut h, "Apply change");
    press(&mut h, "Review structure");
    press(&mut h, "Experiment declarations");
    h.get_by_label("Experiment · Research · study · trial");
    h.get_by_label("Matching Data roots · 1");
    fill(&mut h, "Local path · main", source.to_str().unwrap());
    fill(&mut h, "New file path", file.to_str().unwrap());
    press(&mut h, "Create file");
    press(&mut h, "Open created solution");
    let w = h.state().model.solution.workspace.as_ref().unwrap();
    let result = &w.view.experiments["trial"];
    assert_eq!(result.evaluation.samples["S002"].value, 4.);
    assert!(result.history.is_none());
    press(&mut h, "Show protocol and coverage");
    h.get_by_label("Q-speed · Which item is over budget?");
    let raw = std::fs::read_to_string(file).unwrap();
    assert_eq!(Manifest::parse(&raw).unwrap().experiments.len(), 1);
    assert!(!raw.contains(source.to_str().unwrap()));
}

#[test]
fn polish_walkthrough_authors_synapse_from_the_fixture_root() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("research.solution.json");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures/synapse")
        .canonicalize()
        .unwrap();
    let mut h = blank(VIEW);

    press(&mut h, "PL / EN");
    press(&mut h, "Jedno badanie");
    press(&mut h, "Dodaj powiązanie");
    press(&mut h, "Dane");
    fill(&mut h, "Zakres w repozytorium", ".");
    press(&mut h, "Zastosuj zmianę");

    press(&mut h, "Eksperymenty");
    press(&mut h, "Dodaj eksperyment");
    fill(&mut h, "ID eksperymentu", "trial");
    fill(&mut h, "Ścieżka kontraktu JSON", "manifest.json");
    fill(&mut h, "Ścieżka zbioru danych CSV", "synapse.csv");
    press(&mut h, "Pytanie badawcze");
    fill(&mut h, "ID pytania", "Q-speed");
    fill(&mut h, "Treść pytania", "Który pomiar przekracza budżet?");
    press(&mut h, "Zastosuj zmianę");
    press(&mut h, "Sprawdź strukturę");

    press(&mut h, "Katalog · main");
    fill(&mut h, "Ścieżka lokalna · main", source.to_str().unwrap());
    fill(&mut h, "Ścieżka nowego pliku", file.to_str().unwrap());
    press(&mut h, "Utwórz plik");

    let raw = std::fs::read_to_string(&file).unwrap();
    let manifest = Manifest::parse(&raw).unwrap();
    let reference = &manifest.experiments[0];
    assert_eq!((&*reference.id, &*reference.repo), ("trial", "main"));
    assert_eq!(
        (&*reference.manifest, &*reference.dataset),
        ("manifest.json", "synapse.csv")
    );
    assert!(manifest
        .uses("main")
        .any(|(_, binding)| binding.role == Role::Data && binding.root == "."));
    assert!(!raw.contains("fixtures") && !raw.contains("provider"));

    press(&mut h, "Otwórz utworzone rozwiązanie");
    press(&mut h, "Pierwsze przekroczenie");
    h.get_by_label("systems/synapse/D-031@1#S002");
    h.get_by_label("Przekroczenie · +4 ms");
    let w = h.state().model.solution.workspace.as_ref().unwrap();
    assert_eq!(w.mapping["main"].provider, Provider::Folder);
    assert_eq!(w.mapping["main"].path.canonicalize().unwrap(), source);
    let trial = &w.view.experiments["trial"];
    assert_eq!(trial.evaluation.samples["S002"].value, 4.);
    assert!(trial.evaluation.samples["S002"].exceeds);
}

#[test]
fn keyboard_portable_dashboard_keeps_order_across_local_visibility_and_save_open() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("layout.solution.json");
    let source = dir.path().join("main");
    std::fs::create_dir(&source).unwrap();
    let mut h = blank(VIEW);
    h.state_mut().model.solution.prefs.hidden =
        vec![Widget::Overview, Widget::Queue, Widget::Timeline];
    press(&mut h, "Single research");
    press(&mut h, "Edit dashboard");
    press(&mut h, "Hide · Tasks");
    press(&mut h, "Discard change");
    assert!(h.get_by_label("Edit dashboard").is_focused());
    press(&mut h, "Edit dashboard");
    h.get_by_label("Default dashboard");
    for name in [
        "Measurements",
        "Inputs and dependencies",
        "Iterations and decisions",
        "Changes since previous load",
    ] {
        press(&mut h, &format!("Hide · {name}"));
    }
    press(&mut h, "Move up · Tasks");
    press(&mut h, "Apply change");
    assert!(h.get_by_label("Edit dashboard").is_focused());
    press(&mut h, "Review structure");
    press(&mut h, "Portable dashboard · 2");
    h.get_by_label("1 · Tasks");
    h.get_by_label("2 · Research overview");
    fill(&mut h, "New file path", file.to_str().unwrap());
    fill(&mut h, "Local path · main", source.to_str().unwrap());
    press(&mut h, "Create file");
    press(&mut h, "Open created solution");
    let raw = std::fs::read_to_string(&file).unwrap();
    assert_eq!(
        Manifest::parse(&raw).unwrap().widgets,
        [Widget::Queue, Widget::Overview]
    );
    press(&mut h, "Unhide these widgets on this device");
    assert_eq!(h.state().model.solution.prefs.hidden, [Widget::Timeline]);
    assert!(
        h.get_by_label("Tasks").rect().max.y < h.get_by_label("Research overview").rect().min.y
    );
    assert!(h.query_by_label("Inputs and dependencies").is_none());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), raw);
}
