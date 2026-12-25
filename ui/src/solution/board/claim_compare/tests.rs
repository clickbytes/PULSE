use super::*;
use pulse::{
    solution::{Mapping, Workspace},
    verification::FrozenSample,
};
use std::path::Path;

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

fn key(w: &Workspace, experiment: &str) -> ClaimKey {
    ClaimKey::new(&w.view.experiments[experiment])
}

fn findings(rows: &[Relation]) -> Vec<(&str, &str)> {
    rows.iter()
        .map(|row| (row.finding.as_str(), row.role.as_str()))
        .collect()
}

#[test]
fn revision_two_is_compared_with_what_is_written_down_for_revision_one() {
    let w = demo();
    let c = compare(&w, None, &key(&w, "seed-grid")).unwrap();
    let previous = c.previous.as_ref().unwrap();
    assert_eq!((previous.revision, c.current.revision), (1, 2));
    assert!(previous.statements.is_empty());
    assert!(previous.criteria.is_empty());
    assert_eq!(previous.scope.as_deref(), Some("sampled points"));
    assert_eq!(previous.step.as_ref().unwrap().id, "R-014");
    assert_eq!(previous.results.as_deref(), Some(&[][..]));
    assert_eq!(c.current.statements.len(), 1);
    assert_eq!(
        c.current.scope.as_deref(),
        Some("entire restricted interval")
    );
    assert_eq!(c.current.step.as_ref().unwrap().id, "R-023");
    assert_eq!(c.changed_after.as_deref(), Some("R-019"));
    assert_eq!(
        findings(&c.added),
        [("F-042", "supports"), ("F-057", "challenges")]
    );
    assert!(c.lost.is_empty());
}

#[test]
fn claim_without_a_predecessor_has_no_other_side() {
    let mut w = demo();
    w.view
        .experiments
        .get_mut("synapse-budget")
        .unwrap()
        .evaluation
        .claim
        .revision = 1;
    let c = compare(&w, None, &key(&w, "synapse-budget")).unwrap();
    assert!(c.previous.is_none());
    assert!(c.added.is_empty() && c.lost.is_empty());
}

#[test]
fn unrecorded_earlier_revision_stays_empty() {
    let w = demo();
    let c = compare(&w, Some(&[]), &key(&w, "synapse-budget")).unwrap();
    let previous = c.previous.unwrap();
    assert_eq!(previous.revision, 1);
    assert!(previous.statements.is_empty() && previous.criteria.is_empty());
    assert!(previous.scope.is_none() && previous.step.is_none());
    assert!(previous.results.is_none() && c.current.results.is_none());
    assert!(c.added.is_empty() && c.lost.is_empty());
    assert!(c.history_problem.is_none());
}

#[test]
fn a_local_check_of_the_earlier_revision_supplies_its_wording_and_limit() {
    let w = demo();
    let mut earlier = demo();
    let evaluation = &mut earlier
        .view
        .experiments
        .get_mut("seed-grid")
        .unwrap()
        .evaluation;
    evaluation.claim.revision = 1;
    evaluation.claim.text = "Sampled points stay close to exp(s).".into();
    evaluation.threshold = 0.5;
    let tasks = [Task {
        id: "earlier".into(),
        target: FrozenSample::from_experiment(&earlier, "seed-grid", "fine", "S013").unwrap(),
        attempts: Vec::new(),
    }];
    let c = compare(&w, Some(&tasks), &key(&w, "seed-grid")).unwrap();
    let previous = c.previous.unwrap();
    assert_eq!(
        previous.statements,
        ["Sampled points stay close to exp(s)."]
    );
    assert_eq!(previous.criteria, [(Method::ExpV1, 0.5)]);
    assert_eq!(previous.checked_points, 1);
    assert_eq!(c.current.checked_points, 0);
    assert_eq!(c.current.criteria, [(Method::ExpV1, 0.2)]);
}

#[test]
fn words_keeps_common_text_and_names_what_changed() {
    assert_eq!(
        words("sampled points", "entire restricted interval"),
        [
            Part::Removed("sampled points".into()),
            Part::Added("entire restricted interval".into()),
        ]
    );
    assert_eq!(
        words("at most 0.5% over all s", "at most 0.2% over s"),
        [
            Part::Same("at most".into()),
            Part::Removed("0.5%".into()),
            Part::Added("0.2%".into()),
            Part::Same("over".into()),
            Part::Removed("all".into()),
            Part::Same("s".into()),
        ]
    );
    assert!(words("", "").is_empty());
}

#[test]
fn a_version_carries_the_last_status_recorded_while_it_was_current() {
    let w = demo();
    let c = compare(&w, None, &key(&w, "seed-grid")).unwrap();
    let previous = c.previous.unwrap();
    let last = previous.last.unwrap();
    assert_eq!(
        (last.id.as_str(), last.status.as_str()),
        ("R-019", "Contested")
    );
    assert_eq!(previous.step.unwrap().id, "R-014");
    assert_eq!(c.current.last.unwrap().id, "R-041");
}

#[test]
fn a_kept_value_is_made_once_for_a_read() {
    let ctx = egui::Context::default();
    let made = std::cell::Cell::new(0);
    let get = |read: &str| {
        *kept(&ctx, (0, read.into()), "key", || {
            made.set(made.get() + 1);
            made.get()
        })
    };
    assert_eq!((get("a"), get("a")), (1, 1));
    assert_eq!(get("b"), 2);
}

#[test]
fn numbers_keep_their_digits_without_padding() {
    assert_eq!(number(0.2), "0.2");
    assert_eq!(number(-0.02), "-0.02");
    assert_eq!(number(0.0), "0");
    assert_eq!(amount(Method::BudgetV1, 12.0), "12 ms");
}

#[test]
fn what_rests_on_records_is_made_again_after_they_are_read_again() {
    let read = (1, "digest".to_string());
    let first = with_records(read.clone(), (1, 0), true);
    assert_eq!(first, with_records(read.clone(), (1, 0), true));
    for (reads, open) in [((2, 0), true), ((1, 1), true), ((1, 0), false)] {
        assert_ne!(first, with_records(read.clone(), reads, open));
    }
}
