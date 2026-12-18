use super::*;
use pulse::{
    solution::{Local, Mapping, Provider, Workspace},
    verification::{Action, FrozenSample, Outcome, VerificationStore},
};
use std::{fs, path::Path};

#[test]
fn signed_series_status_matches_verification_at_negative_threshold_and_missing_slot() {
    let temp = tempfile::tempdir().unwrap();
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/examples/solution");
    let paper = "papers/claims/C-0013.md";
    let measurement = "measurements/series/a/latency.samples.json";
    for file in [paper, measurement] {
        fs::create_dir_all(temp.path().join(file).parent().unwrap()).unwrap();
    }
    fs::copy(demo.join(paper), temp.path().join(paper)).unwrap();
    fs::write(
        temp.path().join(measurement),
        r#"{"unit":"ms","threshold":-2,"samples":{"A-01":-5,"A-02":-2,"A-03":null,"A-04":-1}}"#,
    )
    .unwrap();
    let map: Mapping = ["papers", "measurements"]
        .into_iter()
        .map(|repo| {
            (
                repo.into(),
                Local {
                    provider: Provider::Folder,
                    path: temp.path().join(repo),
                },
            )
        })
        .collect();
    let workspace = Workspace::load(
        fs::read_to_string(demo.join("research.solution.json")).unwrap(),
        &map,
    )
    .unwrap();
    let series = &workspace.view.series[measurement];
    let mut store = VerificationStore::open(&temp.path().join("checks.sqlite")).unwrap();
    for (sample, expected) in [
        ("A-01", CheckResult::AtOrBelowThreshold),
        ("A-02", CheckResult::AtOrBelowThreshold),
        ("A-03", CheckResult::Unavailable),
        ("A-04", CheckResult::AboveThreshold),
    ] {
        let target = FrozenSample::from_workspace(
            &workspace,
            "lab-01/latency/papers/claims/C-0013.md",
            sample,
        )
        .unwrap();
        let Outcome::Queued { task, attempt } = store
            .execute(
                sample,
                &Action::Queue {
                    target: Box::new(target),
                    requested_by: "researcher".into(),
                },
            )
            .unwrap()
        else {
            panic!("expected queued sample")
        };
        let Outcome::Finished { observation } = store
            .execute(&format!("run-{sample}"), &Action::Run { task, attempt })
            .unwrap()
        else {
            panic!("expected observation")
        };
        assert_eq!(observation.result, expected);
        assert_eq!(
            signed_check(series.samples[sample], series.threshold),
            observation.result
        );
    }
}

#[test]
fn invalid_values_cannot_pass_a_signed_check() {
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            CheckResult::signed_upper(Some(number), 1.),
            CheckResult::Unavailable
        );
        assert_eq!(
            CheckResult::signed_upper(Some(1.), number),
            CheckResult::Unavailable
        );
    }
}

#[test]
fn short_bars_stay_at_their_exact_height_including_zero() {
    for end in [39.75, 40., 40.25] {
        let (points, _) = bar(50., 40., end, 6.);
        assert_eq!(points, [egui::pos2(47., end), egui::pos2(53., end)]);
    }
    for end in [39., 41.] {
        let (points, _) = bar(50., 40., end, 6.);
        assert_eq!(points, [egui::pos2(50., 40.), egui::pos2(50., end)]);
    }
}
