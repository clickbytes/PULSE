//! The radiocarbon example lab: real published numbers, so PULSE must read them and never call them
//! made up. The expected values are the paper's and the curve's own (docs/examples/radiocarbon).
use pulse::solution::{
    digest,
    experiment::{
        history::{HistoryProjection, ScopeCover},
        Experiment,
    },
    Mapping, Workspace,
};
use std::path::Path;

const SOLUTION: &str = include_str!("../docs/examples/radiocarbon/radiocarbon.solution.json");
const LOCAL: &str = include_str!("../docs/examples/radiocarbon/local.json");

fn lab() -> Workspace {
    let mut map: Mapping = serde_json::from_str(LOCAL).unwrap();
    for local in map.values_mut() {
        local.path = Path::new(env!("CARGO_MANIFEST_DIR")).join(&local.path);
    }
    Workspace::load(SOLUTION.into(), &map).unwrap()
}

fn over(experiment: &Experiment, view: &str) -> Vec<String> {
    let view = &experiment.evaluation.views[view];
    let ids = view
        .exceedances
        .iter()
        .map(|index| view.ids[*index].clone());
    ids.collect()
}

#[test]
fn every_experiment_loads_and_real_history_is_not_called_made_up() {
    let lab = lab();
    assert!(lab.view.experiment_problems.is_empty());
    assert_eq!(lab.view.experiments.len(), 4);
    for id in ["curve-of-knowns", "last-9000-years"] {
        let history = lab.view.experiments[id].history.as_ref().unwrap();
        assert!(
            matches!(history, HistoryProjection::Available(_)),
            "{id}: {history:?}"
        );
        assert!(!history.says_synthetic(), "{id}");
    }
}

#[test]
fn averages_of_1949_are_within_ten_percent_and_single_counts_are_not() {
    let lab = lab();
    // 7.88 cpm/g is 10.1% over with a half-life of 5720 years and 9.97% with 5730.
    let both = &["ZoserSneferu-1", "ZoserSneferu-5"][..];
    for (id, expected) in [("curve-of-knowns", both), ("modern-half-life", &both[1..])] {
        let experiment = &lab.view.experiments[id];
        assert_eq!(experiment.evaluation.views["averages"].ids.len(), 6);
        assert_eq!(experiment.evaluation.views["counts"].ids.len(), 18);
        assert!(over(experiment, "averages").is_empty());
        let mut counts = over(experiment, "counts");
        counts.sort();
        assert_eq!(counts, expected, "{id}");
    }
}

#[test]
fn small_steps_find_the_peak_that_big_steps_miss() {
    let lab = lab();
    let recent = &lab.view.experiments["last-9000-years"];
    assert!(over(recent, "every-500").is_empty());
    assert!(over(recent, "every-50").contains(&"BP07150".to_owned()));
    // Delta 14C printed in the curve file for 20,000 years ago, in percent.
    let early = &lab.view.experiments["last-20000-years"];
    let oldest = early.evaluation.samples["BP20000"].value;
    assert!((oldest - 42.9).abs() < 0.1, "{oldest}");
}

/// The values the four experiments gave before the column of ages was added to their data.
#[test]
fn the_column_of_ages_changes_no_evaluation() {
    let lab = lab();
    let early = [
        "BP20000", "BP19000", "BP18000", "BP17000", "BP16000", "BP15000", "BP14000", "BP13000",
        "BP12000", "BP11000", "BP10000",
    ];
    let knowns = &["ZoserSneferu-1", "ZoserSneferu-5"][..];
    let expected: [(&str, &str, usize, &[&str]); 7] = [
        ("curve-of-knowns", "averages", 6, &[]),
        ("curve-of-knowns", "counts", 18, knowns),
        ("modern-half-life", "averages", 6, &[]),
        ("modern-half-life", "counts", 18, &knowns[1..]),
        ("last-9000-years", "every-500", 19, &[]),
        ("last-9000-years", "every-50", 181, &["BP07400", "BP07150"]),
        ("last-20000-years", "every-1000", 21, &early),
    ];
    for (id, view, rows, exceeding) in expected {
        let experiment = &lab.view.experiments[id];
        assert_eq!(experiment.evaluation.views[view].ids.len(), rows, "{id}");
        assert_eq!(over(experiment, view), exceeding, "{id} {view}");
    }
    let peak = lab.view.experiments["last-9000-years"].evaluation.samples["BP07150"].value;
    assert!((peak - 10.48).abs() < 0.01, "{peak}");
}

#[test]
fn every_data_set_is_described_with_its_age_and_the_digest_of_its_csv() {
    let lab = lab();
    let map: Mapping = serde_json::from_str(LOCAL).unwrap();
    assert_eq!(lab.view.declared_data.len(), 4);
    for (id, experiment) in &lab.view.experiments {
        let key = format!("{}/{}", experiment.repo, experiment.dataset.path);
        let data = &lab.view.declared_data[&key];
        assert!(data.usable, "{id}: {:?}", data.diagnostics);
        assert_eq!(data.shape.x.as_deref(), Some("age"), "{id}");
        let age = data
            .fields
            .iter()
            .find(|field| field.name == "age")
            .unwrap();
        assert_eq!(age.unit.as_deref(), Some("years"), "{id}");
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(&map[&experiment.repo].path);
        let csv = std::fs::read(folder.join(&experiment.dataset.path)).unwrap();
        let description = std::fs::read(folder.join(&data.descriptor_path)).unwrap();
        let description: serde_json::Value = serde_json::from_slice(&description).unwrap();
        assert_eq!(
            description["hash"],
            format!("sha256:{}", digest(&csv)),
            "{id}"
        );
    }
}

#[test]
fn both_histories_record_that_their_claims_cover_a_range() {
    let lab = lab();
    for (id, revisions) in [("curve-of-knowns", 1), ("last-9000-years", 2)] {
        let history = lab.view.experiments[id].history.as_ref();
        let Some(HistoryProjection::Available(record)) = history else {
            panic!("{id}: {history:?}");
        };
        assert_eq!(record.revision_history.len(), revisions, "{id}");
        for revision in &record.revision_history {
            assert_eq!(revision.covers, Some(ScopeCover::Range), "{id}");
        }
    }
}
