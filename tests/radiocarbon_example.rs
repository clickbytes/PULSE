//! The radiocarbon example lab: real published numbers, so PULSE must read them and never call them
//! made up. The expected values are the paper's and the curve's own (docs/examples/radiocarbon).
use pulse::solution::{
    experiment::{history::HistoryProjection, Experiment},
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
