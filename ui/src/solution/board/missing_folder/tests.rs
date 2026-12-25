use super::*;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::solution::{Mapping, Workspace};
use std::{fs, path::Path};

fn without_synapse() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    mapping.remove("synapse-data");
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

#[test]
fn a_missing_folder_is_said_once_and_can_be_looked_for() {
    let w = without_synapse();
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(850., 600.))
        .build_ui_state(
            move |ui, chosen: &mut Option<TreeTarget>| {
                assert!(show(ui, Lang(false), &w, "seed").is_none());
                if let Some(target) = show(ui, Lang(false), &w, "synapse") {
                    *chosen = Some(target);
                }
            },
            None,
        );
    h.get_by_label("A folder is missing");
    h.get_by_label("Folder synapse-data was not found");
    h.get_by_label("No folder is set for it on this computer.");
    h.get_by_label("Nothing was deleted.");
    h.get_by_label("Find the folder…").click();
    h.run();
    assert!(matches!(
        h.state(),
        Some(TreeTarget::Binding(project, repo, _))
            if project == "synapse" && repo == "synapse-data"
    ));
}
