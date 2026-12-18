use super::*;
use std::fs;

fn finish(studio: &mut Studio) {
    let ctx = egui::Context::default();
    for _ in 0..600 {
        studio.poll(&ctx);
        if studio.pending.is_none() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("worker did not finish")
}
fn open(tmp: &Path) -> Studio {
    let manifest = tmp.join("research.solution.json");
    let file = tmp.join("map.json");
    let mut m: Mapping =
        serde_json::from_str(include_str!("../../../docs/examples/solution/local.json")).unwrap();
    for v in m.values_mut() {
        v.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&v.path)
    }
    fs::write(
        &manifest,
        include_str!("../../../docs/examples/solution/research.solution.json"),
    )
    .unwrap();
    fs::write(&file, serde_json::to_vec(&m).unwrap()).unwrap();
    let mut studio = Studio::default();
    studio.open_mapped(&manifest, &file);
    finish(&mut studio);
    assert_eq!(studio.workspace.as_ref().unwrap().view.unavailable.len(), 0);
    studio
}
#[test]
fn refresh_does_not_grant_an_edited_manifest_the_old_mapping() {
    let tmp = tempfile::tempdir().unwrap();
    let mut studio = open(tmp.path());
    let original = studio.workspace.clone().unwrap();
    let file = tmp.path().join("research.solution.json");
    let mut m = original.manifest.clone();
    m.nodes[1].name.push_str(" edited");
    fs::write(&file, serde_json::to_vec(&m).unwrap()).unwrap();
    studio.reload();
    finish(&mut studio);
    let edited = studio.workspace.clone().unwrap();
    assert!(edited.mapping.is_empty());
    assert_eq!(edited.view.unavailable.len(), 3);
    assert!(studio.settings);
    assert!(studio.changes.as_ref().unwrap().manifest_changed);
    fs::write(&file, &original.receipt.manifest).unwrap();
    studio.reload();
    finish(&mut studio);
    assert_eq!(
        studio.workspace.as_ref().unwrap().view.documents.len(),
        original.view.documents.len()
    );
}
#[test]
fn refresh_of_a_replaced_snapshot_never_switches_the_selection() {
    let tmp = tempfile::tempdir().unwrap();
    let mut studio = open(tmp.path());
    let w = studio.workspace.clone().unwrap();
    let file = tmp.path().join("snapshot.json");
    w.save(&file, false).unwrap();
    studio.save_path = file.display().to_string();
    studio.load(true);
    finish(&mut studio);
    let pinned = studio.workspace.clone().unwrap();
    let mut replaced = pinned.receipt.clone();
    replaced.selected = Some("lab-01/latency/papers/claims/C-0013.md".into());
    replaced.sample = Some("A-02".into());
    fs::write(&file, serde_json::to_vec(&replaced).unwrap()).unwrap();
    studio.reload();
    finish(&mut studio);
    assert!(studio.failed);
    assert!(Arc::ptr_eq(&pinned, studio.workspace.as_ref().unwrap()));
    assert!(studio.nav.current.document.is_none());
}
