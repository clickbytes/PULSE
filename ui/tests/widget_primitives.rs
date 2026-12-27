//! Research widgets through both workspace entry points.
mod support;

use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use std::path::Path;

fn assert_copies(h: &mut Harness<'_, PulseApp>, label: &str, value: &str) {
    h.get_by_label(label).click();
    let expected = egui::OutputCommand::CopyText(value.to_owned());
    for _ in 0..5 {
        h.step();
        if h.output().platform_output.commands.contains(&expected) {
            return;
        }
    }
    panic!("the document link did not copy {value}");
}

#[test]
fn classic_document_copies_the_pinned_commit() {
    let mut w = support::window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    let record = w.h.state().model.records["C-0013"].1.as_ref().unwrap();
    let commit = record.commit.clone();
    w.h.get_by_label(record.title.as_deref().unwrap());
    w.h.get_by_label("Statement");
    assert_copies(&mut w.h, &commit, &commit);
}

#[test]
fn solution_document_names_sections_and_copies_the_full_manifest_hash() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let fixture = repo.join("docs/examples/solution");
    let temp = tempfile::tempdir().unwrap();
    let local = temp.path().join("local.json");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(fixture.join("local.json")).unwrap()).unwrap();
    for source in mapping.values_mut() {
        source.path = repo.join(&source.path);
    }
    std::fs::write(&local, serde_json::to_vec(&mapping).unwrap()).unwrap();
    let manifest = fixture.join("research.solution.json");
    let hash =
        pulse::solution::Workspace::load(std::fs::read_to_string(&manifest).unwrap(), &mapping)
            .unwrap()
            .receipt
            .manifest_hash;
    let mut app = PulseApp::new(None);
    app.open_solution(&manifest, &local);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1420., 860.))
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    // This lab has no experiment, so a fresh window opens on its Start tab alone; the research
    // records are the view behind it.
    for _ in 0..200 {
        h.step();
        if h.query_by_label("Tab · Start").is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.get_by_label("Tab · Start");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    h.run();
    assert!(h.query_by_label("Tab · Start").is_none());
    for _ in 0..200 {
        h.step();
        if h.query_all_by_label_contains("C-0013 · Opóźnienia")
            .next()
            .is_some()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.query_all_by_label_contains("C-0013 · Opóźnienia")
        .next()
        .expect("paper claim")
        .click();
    h.run();
    assert!(h
        .query_all_by_label("Czas odpowiedzi w serii A")
        .next()
        .is_some());
    h.get_by_label("Statement");
    h.get_by_label("Ograniczenia");
    h.get_by_label("Session, checksums and files").click();
    h.run();
    assert_copies(&mut h, &hash[..18], &hash);
}
