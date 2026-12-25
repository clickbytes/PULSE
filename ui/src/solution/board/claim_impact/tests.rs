use super::narrow::{Choice, Verdict};
use super::*;
use pulse::{
    solution::{staleness::Sources, Mapping, Workspace},
    verification::{Attempt, CheckResult, FrozenSample},
};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The history example, with the SEED folder optionally replaced by a copy.
fn demo_with(seed: Option<&Path>) -> Workspace {
    let examples = root().join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for (repository, entry) in &mut mapping {
        entry.path = match seed {
            Some(seed) if repository == "seed-data" => seed.to_owned(),
            _ => root().join(&entry.path),
        };
    }
    Workspace::load(
        std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

fn impact(w: &Workspace, experiment: &str) -> Impact {
    let key = ClaimKey::new(&w.view.experiments[experiment]);
    collect(w, None, None, &key).unwrap()
}

#[test]
fn links_carry_the_points_each_result_used() {
    let w = demo_with(None);
    let i = impact(&w, "seed-grid");
    let rows: Vec<_> = i
        .links
        .iter()
        .map(|row| {
            let decisive: Vec<_> = row.decisive.iter().map(|p| p.id.as_str()).collect();
            (row.finding.as_str(), row.points.len(), decisive)
        })
        .collect();
    assert_eq!(rows, [("F-042", 9, vec![]), ("F-057", 17, vec!["S013"])]);
    assert_eq!(i.range, Some((-0.02, 0.02)));
    assert!(matches!(i.inputs, Inputs::NotRead));
    assert_eq!(
        i.neighbours,
        [Neighbour {
            project: "SYNAPSE".into(),
            statement: "Each workload stays within its latency budget.".into(),
        }]
    );
}

#[test]
fn a_narrower_range_says_which_points_fall_outside() {
    let w = demo_with(None);
    let i = impact(&w, "seed-grid");
    let [supports, challenges] = i.links.as_slice() else {
        panic!("two linked results");
    };
    let tight = (-0.01, 0.01);
    assert_eq!(
        narrow::verdict(supports, tight),
        Verdict::SomeOutside { outside: 4, of: 9 }
    );
    assert_eq!(
        narrow::verdict(challenges, tight),
        Verdict::SomeOutside { outside: 8, of: 17 }
    );
    assert_eq!(narrow::disagreement_stays(challenges, tight), Some(false));
    assert_eq!(
        narrow::disagreement_stays(challenges, (-0.02, 0.015)),
        Some(true)
    );
}

#[test]
fn points_without_a_position_are_never_guessed() {
    let w = demo_with(None);
    let i = impact(&w, "synapse-budget");
    assert_eq!(i.range, None);
    assert!(i.links.is_empty());
    let unplaced = [Point {
        id: "S001".into(),
        at: None,
    }];
    assert_eq!(narrow::outside(&unplaced, (0., 1.)), None);
    assert_eq!(narrow::outside(&[], (0., 1.)), None);
}

#[test]
fn typed_range_must_be_readable_and_narrower() {
    let present = (-0.02, 0.02);
    let choose = |from, to| narrow::choice(from, to, present);
    assert_eq!(choose("", " "), Choice::NotChosen);
    assert_eq!(choose("-0,01", "0.01"), Choice::Range(-0.01, 0.01));
    assert_eq!(choose("", "0.01"), Choice::Range(-0.02, 0.01));
    assert_eq!(choose("x", ""), Choice::Unreadable);
    assert_eq!(choose("0.01", "-0.01"), Choice::Empty);
    assert_eq!(choose("-0.02", "0.02"), Choice::NotNarrower);
    assert_eq!(choose("-0.03", ""), Choice::NotNarrower);
}

#[test]
fn a_chosen_range_becomes_the_scope_of_a_draft() {
    assert_eq!(narrow::scope_text((-0.01, 0.005)), "s ∈ [-0.01, 0.005]");
}

/// A check of S013 as it was run and answered on `w`.
fn answered(w: &Workspace) -> Task {
    let target = FrozenSample::from_experiment(w, "seed-grid", "fine", "S013").unwrap();
    let observation = Observation {
        input_hash: target.hash().into(),
        value: target.value(),
        unit: target.unit().into(),
        threshold: target.threshold(),
        result: CheckResult::AboveThreshold,
        method: target.method(),
    };
    Task {
        id: "check".into(),
        target,
        attempts: vec![Attempt {
            id: "attempt:check".into(),
            requested_by: "ann".into(),
            observation: Some(observation),
            finding: None,
            assessment: None,
        }],
    }
}

fn compared(current: &Workspace, tasks: &[Task]) -> (usize, Vec<Stale>) {
    let staleness = Staleness::project(&Sources {
        current,
        prior: None,
        tasks,
        journal: None,
    })
    .unwrap();
    let key = ClaimKey::new(&current.view.experiments["seed-grid"]);
    match collect(current, Some(tasks), Some(&staleness), &key)
        .unwrap()
        .inputs
    {
        Inputs::Compared { checks, stale } => (checks, stale),
        other => panic!("checks were not compared: {other:?}"),
    }
}

#[test]
fn a_check_on_unchanged_inputs_is_not_listed() {
    let w = demo_with(None);
    let (checks, stale) = compared(&w, &[answered(&w)]);
    assert_eq!(checks, 1);
    assert!(stale.is_empty());
}

#[test]
fn a_changed_limit_lists_the_check_with_its_saved_and_present_answer() {
    let before = demo_with(None);
    let tasks = [answered(&before)];
    let copy = tempfile::tempdir().unwrap();
    for name in ["history.json", "manifest.json", "seed.csv"] {
        std::fs::copy(
            root().join("fixtures/seed").join(name),
            copy.path().join(name),
        )
        .unwrap();
    }
    let manifest = copy.path().join("manifest.json");
    let text = std::fs::read_to_string(&manifest).unwrap();
    let raised = text.replace("\"threshold\": 0.2", "\"threshold\": 0.5");
    assert_ne!(text, raised);
    std::fs::write(&manifest, raised).unwrap();
    let after = demo_with(Some(copy.path()));
    let (_, stale) = compared(&after, &tasks);
    let [row] = stale.as_slice() else {
        panic!("one stale check, got {stale:?}");
    };
    assert_eq!(row.freshness, Freshness::Changed);
    assert_eq!(row.differs, Some(true));
    assert_eq!(row.recorded.as_ref().unwrap().threshold, 0.2);
    assert!(matches!(
        &row.recomputed,
        Recomputed::Computed { observation } if observation.threshold == 0.5
    ));
}

#[test]
fn a_grid_wider_than_the_points_is_told_apart_from_them() {
    let mut w = demo_with(None);
    let evaluation = &mut w.view.experiments.get_mut("seed-grid").unwrap().evaluation;
    evaluation.declared_grid = Some(pulse::rules::Grid {
        start: -1.0,
        step: 0.5,
        end: 1.0,
    });
    let i = impact(&w, "seed-grid");
    assert_eq!(i.grid, Some((-1.0, 1.0)));
    assert_eq!(i.sampled, Some((-0.02, 0.02)));
    let lines = range_lines(Lang(false), &i);
    assert!(lines[0].starts_with("The declared grid") && lines[0].contains("1"));
    assert!(lines[1].starts_with("The points") && lines[1].contains("0.02"));
}
