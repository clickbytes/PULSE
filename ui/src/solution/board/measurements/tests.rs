use super::*;
use pulse::solution::{Mapping, Workspace};
use std::path::Path;

const EN: Lang = Lang(false);

fn demo() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

#[test]
fn the_heading_names_the_file_the_data_set_and_its_size() {
    let w = demo();
    let (title, line) = heading(EN, &w.view.experiments["seed-grid"]);
    assert_eq!(title, "Measurements · seed.csv");
    assert_eq!(line, "Data set D-031 · 17 points · made-up test data");
}

#[test]
fn each_row_holds_the_numbers_of_the_file_and_marks_the_point_over_the_limit() {
    let w = demo();
    let experiment = &w.view.experiments["seed-grid"];
    assert_eq!(rows(experiment, "coarse").len(), 9);
    let fine = rows(experiment, "fine");
    assert_eq!(fine.len(), 17);
    let row = fine.iter().find(|row| row.sample == "S013").unwrap();
    assert!(row.over);
    assert_eq!(row.cells[0], "0.0125");
    assert_eq!(row.cells[1], "1.0160212182758726");
    assert!(row.cells[3].starts_with("+0.34"), "{}", row.cells[3]);
    assert_eq!(fine.iter().filter(|row| row.over).count(), 1);
    assert!(rows(experiment, "no such view").is_empty());
}
