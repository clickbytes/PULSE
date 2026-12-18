use super::*;
use std::fs;

fn refresh(studio: &mut Studio) {
    studio.refresh(include_str!("../../../../docs/examples/solution/single.solution.json").into());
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
