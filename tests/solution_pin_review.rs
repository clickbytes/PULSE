use pulse::solution::{
    pins::{PinError, PinMapping, PinSelector, SavedPin},
    Mapping, Workspace,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const FIRST: &str = "lab/first/source/a/claims/C-0007.md";
const SECOND: &str = "lab/second/source/b/claims/C-0007.md";

fn manifest(first: &str, second: &str) -> String {
    let node = |name, root| {
        json!({
            "id":name, "name":name, "kind":"research",
            "bindings":[{"repo":"source", "role":"main","root":root},
                        {"repo":"source","role":"data","root":root}]
        })
    };
    json!({
        "formatVersion":1,"framework":"research-boilerplate",
        "labId":"lab", "solutionId":"same-solution", "entry":"lab",
        "repositories":[{"id":"source","name":"Source"}],
        "nodes":[{"id":"lab","name":"Group","kind":"group","children":["first","second"]},
                 node("first", first), node("second", second)]
    })
    .to_string()
}

fn mapping(root: &Path, value: f64) -> Mapping {
    for branch in ["a", "b"] {
        let dir = root.join(branch);
        fs::create_dir_all(dir.join("claims")).unwrap();
        fs::write(
            dir.join("claims/C-0007.md"),
            format!("---\nid: C-0007\nkind: claim\nmeasurement: source/{branch}/measure.samples.json\n---\n\n## Statement\n\nObservation {branch}\n"),
        ).unwrap();
        fs::write(
            dir.join("measure.samples.json"),
            json!({"unit":"ms","threshold":2.0,"samples":{"S013":value,"S014":null}}).to_string(),
        )
        .unwrap();
    }
    serde_json::from_value(json!({"source":{"provider":"folder","path":root}})).unwrap()
}

fn select(key: &str, sample: &str) -> PinSelector {
    PinSelector::Document {
        key: key.into(),
        sample: Some(sample.into()),
    }
}

#[test]
fn matching_solution_ids_cannot_substitute_bindings_or_mapping_bytes() {
    let temp = tempfile::tempdir().unwrap();
    let original = mapping(&temp.path().join("original"), -1.0);
    let other = mapping(&temp.path().join("other"), 99.0);
    let w = Workspace::load(manifest("a", "b"), &original).unwrap();
    let changed = Workspace::load(manifest("b", "a"), &other).unwrap();
    let receipt = temp.path().join("study.json");
    w.save(&receipt, false).unwrap();
    let pin = SavedPin::capture_displayed(&receipt, select(FIRST, "S013"), &w).unwrap();
    assert_eq!(
        pin.reopen(Some(PinMapping {
            manifest_hash: &changed.receipt.manifest_hash,
            mapping: &other,
        }))
        .unwrap_err(),
        PinError::WrongMapping
    );
    assert!(matches!(
        pin.reopen(Some(PinMapping { manifest_hash: pin.manifest_hash(), mapping: &other })),
        Err(PinError::Unavailable { source, .. }) if source == "source"
    ));
    let original_view = pin
        .reopen(Some(PinMapping {
            manifest_hash: pin.manifest_hash(),
            mapping: &original,
        }))
        .unwrap();
    assert_eq!(
        original_view.view.series["source/a/measure.samples.json"].samples["S013"],
        Some(-1.0)
    );

    let replacement = temp.path().join("replacement.json");
    changed.save(&replacement, false).unwrap();
    fs::copy(&replacement, &receipt).unwrap();
    assert_eq!(pin.reopen(None).unwrap_err(), PinError::ReceiptChanged);
}

#[test]
fn forged_selector_cannot_redirect_even_with_same_alias_and_same_sample() {
    let temp = tempfile::tempdir().unwrap();
    let live = mapping(&temp.path().join("source"), -1.0);
    let w = Workspace::load(manifest("a", "b"), &live).unwrap();
    let receipt = temp.path().join("retained.json");
    w.save_selection(&receipt, true, Some(FIRST.into()), Some("S013".into()))
        .unwrap();
    let pin = SavedPin::capture(&receipt, select(FIRST, "S013"), None).unwrap();
    let mut forged = serde_json::to_value(&pin).unwrap();
    forged["selector"] = serde_json::to_value(select(SECOND, "S013")).unwrap();
    let forged: SavedPin = serde_json::from_value(forged).unwrap();
    assert_eq!(forged.reopen(None).unwrap_err(), PinError::SelectionChanged);
    assert!(matches!(
        SavedPin::capture(&receipt, select(FIRST, "S999"), None),
        Err(PinError::Invalid(_))
    ));
    let missing_value = SavedPin::capture(&receipt, select(FIRST, "S014"), None).unwrap();
    let view = missing_value.reopen(None).unwrap();
    assert_eq!(missing_value.selector(), &select(FIRST, "S014"));
    assert_eq!(
        view.view.series["source/a/measure.samples.json"].samples["S014"],
        None
    );
    let another = SavedPin::capture(&receipt, select(SECOND, "S013"), None).unwrap();
    assert_eq!(another.selector(), &select(SECOND, "S013"));
    assert_eq!(
        another.reopen(None).unwrap().receipt.selected.as_deref(),
        Some(FIRST)
    );
}

#[test]
fn invalid_document_sample_in_the_receipt_blocks_an_unrelated_pin() {
    let temp = tempfile::tempdir().unwrap();
    let live = mapping(&temp.path().join("source"), -1.0);
    let w = Workspace::load(manifest("a", "b"), &live).unwrap();
    let path = temp.path().join("damaged-selection.json");
    w.save(&path, true).unwrap();
    let mut receipt: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    receipt["selected"] = FIRST.into();
    receipt["sample"] = "S999".into();
    fs::write(&path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(matches!(
        SavedPin::capture(&path, PinSelector::Study { study: "second".into() }, None),
        Err(PinError::Invalid(reason)) if reason.contains("sample")
    ));
}
