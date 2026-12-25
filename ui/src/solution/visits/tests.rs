use super::*;
use std::fs;

fn refresh(studio: &mut Studio) {
    studio.refresh(include_str!("../../../../docs/examples/solution/single.solution.json").into());
    finish(studio);
}

fn finish(studio: &mut Studio) {
    let ctx = egui::Context::default();
    for _ in 0..500 {
        studio.poll(&ctx);
        if studio.pending.is_none() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("no solution response")
}

#[test]
fn workbench_confirmation_persists_a_baseline_and_refresh_reports_later_changes() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("notebook");
    fs::create_dir(&repo).unwrap();
    let document = repo.join("note.md");
    fs::write(&document, "original").unwrap();
    let manifest = temp.path().join("research.solution.json");
    fs::write(
        &manifest,
        include_str!("../../../../docs/examples/solution/single.solution.json"),
    )
    .unwrap();
    let mut mapping = Mapping::default();
    mapping.insert(
        "notebook".into(),
        Local {
            provider: Provider::Folder,
            path: repo,
        },
    );
    let map_file = temp.path().join("mapping.json");
    fs::write(&map_file, serde_json::to_vec(&mapping).unwrap()).unwrap();
    let state = temp.path().join("state.json");
    let mut studio = Studio::default();
    studio.set_workbench_visit_location(Some(&state));
    studio.open_mapped(&manifest, &map_file);
    finish(&mut studio);
    let workspace = studio.workspace.clone().unwrap();
    studio.acknowledge_workbench_visit(&workspace);
    finish(&mut studio);
    assert!(studio.basis == Basis::Confirmed);
    assert!(!studio.can_acknowledge_workbench_visit(&workspace));
    let confirmed = studio
        .prefs
        .visits
        .get(&studio.opened_from.visit_key(&workspace.manifest))
        .unwrap();
    assert!(Path::new(&confirmed.file).is_file());
    let mut reopened = Studio::default();
    reopened.restore(&serde_json::to_value(&studio.prefs).unwrap());
    reopened.set_workbench_visit_location(Some(&state));
    fs::write(&document, "changed").unwrap();
    reopened.open_mapped(&manifest, &map_file);
    finish(&mut reopened);
    assert!(reopened.basis == Basis::Confirmed);
    assert_eq!(reopened.changes.as_ref().unwrap().affected, ["notes"]);
    let workspace = reopened.workspace.clone().unwrap();
    assert!(reopened.can_acknowledge_workbench_visit(&workspace));
    reopened.opened_from = OpenedFrom::Receipt(PathBuf::from(&confirmed.file));
    assert!(!reopened.can_acknowledge_workbench_visit(&workspace));
}

#[test]
fn refresh_does_not_acknowledge_changes_or_substitute_another_receipt() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("notebook");
    fs::create_dir(&repo).unwrap();
    let doc = repo.join("note.md");
    fs::write(&doc, "original").unwrap();
    let mut first = Studio::default();
    first.mapping.insert(
        "notebook".to_owned(),
        Local {
            provider: Provider::Folder,
            path: repo,
        },
    );
    refresh(&mut first);
    let old = first.workspace.as_ref().unwrap();
    let file = temp.path().join("confirmed.json");
    old.save(&file, false).unwrap();
    let v = Visit::from_snapshot(file.display().to_string(), old).unwrap();
    first.prefs.visits.insert(identity(&old.manifest), v);
    let mut studio = Studio::default();
    studio.restore(&serde_json::to_value(first.prefs).unwrap());
    studio.mapping = first.mapping;
    fs::write(&doc, "changed").unwrap();
    for _ in 0..2 {
        refresh(&mut studio);
        assert!(studio.basis == Basis::Confirmed);
        assert_eq!(studio.changes.as_ref().unwrap().affected, ["notes"]);
    }
    fs::write(
        &file,
        serde_json::to_vec(&studio.workspace.as_ref().unwrap().receipt).unwrap(),
    )
    .unwrap();
    refresh(&mut studio);
    assert!(studio.basis == Basis::Unavailable);
    assert!(studio.changes.is_none());
    assert!(studio.message.contains("modified"));
}
