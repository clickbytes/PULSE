use super::*;
use pulse::solution::{Mapping, Workspace};

fn demo() -> Workspace {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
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
fn every_declared_result_is_a_path_from_its_run_to_the_claim() {
    let w = demo();
    let found = paths(&w.view.experiments["seed-grid"]);
    let told: Vec<_> = found
        .iter()
        .map(|path| {
            let run = path
                .run
                .as_ref()
                .map(|(id, points, _)| (id.as_str(), *points));
            (path.finding.as_str(), path.role.as_str(), run)
        })
        .collect();
    assert_eq!(
        told,
        [
            ("F-042", "supports", Some(("RUN-031", 9))),
            ("F-057", "challenges", Some(("RUN-041", 17))),
        ]
    );
}
