use super::*;
use pulse::solution::{Mapping, Workspace};
use std::path::Path;

const EN: Lang = Lang(false);
const RINGS: &str = "tree-ring-data/last-9000-years.csv";

fn load(folder: &str, manifest: &str) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let example = root.join(folder);
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(example.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        std::fs::read_to_string(example.join(manifest)).unwrap(),
        &mapping,
    )
    .unwrap()
}

fn radiocarbon() -> Workspace {
    load("docs/examples/radiocarbon", "radiocarbon.solution.json")
}

fn seed() -> Workspace {
    load("docs/examples/experiments", "history.solution.json")
}

/// The axis of the tree rings after `change` was made to their description.
fn has_axis(change: impl FnOnce(&mut DeclaredData)) -> bool {
    let mut w = radiocarbon();
    change(w.view.declared_data.get_mut(RINGS).unwrap());
    let e = &w.view.experiments["last-9000-years"].evaluation;
    let places = places(e).unwrap();
    axis(&w.view.declared_data[RINGS], &e.dataset.key, &places).is_some()
}

#[test]
fn the_axis_shows_the_declared_column() {
    let w = radiocarbon();
    let e = &w.view.experiments["last-9000-years"].evaluation;
    let places = places(e).unwrap();
    let axis = axis(&w.view.declared_data[RINGS], &e.dataset.key, &places).unwrap();
    assert_eq!(axis.title, "Calendar age before 1950");
    assert_eq!(axis.unit, "years");
    assert_eq!(axis.values.len(), places.len());
    let words: Vec<_> = ticks(&axis, &places)
        .into_iter()
        .map(|(_, words)| words)
        .collect();
    assert_eq!(words, ["9000", "6750", "4500", "2250", "0"]);
    assert_eq!(
        caption(EN, Some(&axis), 10.0, false),
        "Across: Calendar age before 1950 (years) · up: difference from exp(s), in %; \
         dashed lines: the limit ±10%"
    );
}

#[test]
fn an_unusable_or_missing_description_keeps_s() {
    let w = seed();
    let experiment = &w.view.experiments["seed-grid"];
    let e = &experiment.evaluation;
    let places = places(e).unwrap();
    let source = format!("{}/{}", experiment.repo, experiment.dataset.path);
    let declared = w.view.declared_data.get(&source);
    assert!(declared
        .and_then(|declared| axis(declared, &e.dataset.key, &places))
        .is_none());
    assert_eq!(
        caption(EN, None, 0.2, false),
        "Across: s (the scan parameter) · up: difference from exp(s), in %; \
         dashed lines: the limit ±0.2%"
    );

    assert!(has_axis(|_| {}));
    assert!(!has_axis(|declared| declared.usable = false));
    assert!(!has_axis(|declared| declared.shape.x = None));
    assert!(!has_axis(|declared| declared.shape.x = Some("years".into())));
    assert!(!has_axis(|declared| declared.rows[0][1] = "old".into()));
    assert!(!has_axis(|declared| declared.fields[1].unit = None));
}

#[test]
fn values_switch_draws_the_expected_line() {
    let w = seed();
    let experiment = &w.view.experiments["seed-grid"];
    let e = &experiment.evaluation;
    let places = places(e).unwrap();

    let differences = lines(EN, experiment, &places, false);
    assert_eq!(differences.len(), 2);

    let values = lines(EN, experiment, &places, true);
    assert_eq!(values.len(), 3);
    assert_eq!(values[0].name, "exp(s), expected");
    let expected: Vec<f64> = places.iter().map(|(_, s)| s.exp()).collect();
    assert_eq!(values[0].values, expected);
    // The fine view holds every point: its line has what was measured, not the difference.
    for (i, (id, _)) in places.iter().enumerate() {
        let SampleInput::Exponential { observed, .. } = e.samples[*id].input else {
            panic!("{id} is not a point of a scan");
        };
        assert_eq!(values[1].values[i], observed);
        assert_eq!(differences[0].values[i], e.samples[*id].value);
    }
    let absent = values[2].values.iter().filter(|value| value.is_nan());
    assert_eq!(absent.count(), 17 - 9);
}
