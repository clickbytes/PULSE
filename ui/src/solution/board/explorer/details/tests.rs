use super::*;
use pulse::solution::{Mapping, Workspace};
use std::path::Path;

#[test]
fn a_data_file_says_its_data_set_rows_and_that_it_matches_its_description() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let w = Workspace::load(
        std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap();
    let target = TreeTarget::File("seed".into(), "seed-data".into(), "seed.csv".into());
    let mut model = Details::new(Lang(false), &w, &target);
    file_details(&mut model, Lang(false), &w, &target);
    assert!(
        model.summary.iter().any(|line| line
            == "Data set D-031 · 17 rows · matches the fingerprint in its description file"),
        "{:?}",
        model.summary
    );
}
