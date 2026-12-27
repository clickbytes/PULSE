use super::{view, *};
use pulse::{
    solution::{digest, experiment::history::HistoryProjection, Mapping, Workspace},
    verification::{Attempt, Observation, ProposedFinding},
};
use std::{fs, path::Path};

const S013: &str = "over:seed-grid:S013";

fn demo(change: impl FnOnce(&mut serde_json::Value, &mut Mapping)) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for source in mapping.values_mut() {
        source.path = root.join(&source.path);
    }
    let mut manifest =
        serde_json::from_slice(&fs::read(examples.join("history.solution.json")).unwrap()).unwrap();
    change(&mut manifest, &mut mapping);
    Workspace::load(manifest.to_string(), &mapping).unwrap()
}

/// The demo lab on a copy of SEED whose history says of the published revision what `covers` and,
/// if given, `scope` say. The lab file pins the changed bytes.
fn covering(covers: Option<&str>, scope: Option<&str>) -> Workspace {
    let seed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/seed");
    let copy = tempfile::tempdir().unwrap();
    for name in ["history.json", "manifest.json", "seed.csv"] {
        fs::write(copy.path().join(name), fs::read(seed.join(name)).unwrap()).unwrap();
    }
    let file = copy.path().join("history.json");
    let mut history: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let revision = &mut history["revision_history"][1];
    assert_eq!(revision["revision"], 2);
    if let Some(covers) = covers {
        revision["covers"] = covers.into();
    }
    if let Some(scope) = scope {
        revision["scope"] = scope.into();
    }
    let bytes = serde_json::to_vec(&history).unwrap();
    fs::write(&file, &bytes).unwrap();
    let w = demo(|manifest, mapping| {
        mapping.get_mut("seed-data").unwrap().path = copy.path().to_owned();
        assert_eq!(manifest["experiments"][0]["id"], "seed-grid");
        manifest["experiments"][0]["history"]["sha256"] = digest(&bytes).into();
    });
    // Without this a history that no longer loads would also give no row.
    assert!(matches!(
        w.view.experiments["seed-grid"].history,
        Some(HistoryProjection::Available(_))
    ));
    w
}

fn row<'a>(rows: &'a [Row], id: &str) -> &'a Row {
    rows.iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

fn act<'a>(row: &'a Row, id: &str) -> &'a std::result::Result<Act, String> {
    &row.actions
        .iter()
        .find(|offer| offer.id == id)
        .unwrap_or_else(|| panic!("no action {id} on {}", row.id))
        .act
}

#[test]
fn a_seed_point_over_the_limit_needs_a_decision_and_opens_that_point() {
    let w = demo(|_, _| {});
    let rows = collect(&w, None, None, Lang(false));
    let point = row(&rows, S013);
    assert_eq!(point.family, Family::Decision);
    assert_eq!(
        point.title,
        "Point S013 is over the limit: 0.34%, limit 0.2%"
    );
    assert!(point.detail.contains("F-057"), "{}", point.detail);
    let Ok(Page::Workspace(PageKind::Data, location)) = &point.page else {
        panic!("expected the measurements page, got {:?}", point.page);
    };
    let focus = location.experiment.as_ref().unwrap();
    assert_eq!(
        (
            focus.id.as_str(),
            focus.view.as_str(),
            focus.sample.as_deref()
        ),
        ("seed-grid", "fine", Some("S013"))
    );
    assert_eq!(focus.visible_sample(), Some("S013"));
    assert!(matches!(
        act(point, "claim"),
        Ok(Act::Open(Page::Claim(key))) if key.node == "seed"
    ));
    assert!(matches!(
        act(point, "source"),
        Ok(Act::Open(Page::Run(_, run))) if run.run == "RUN-041"
    ));
    assert!(matches!(act(point, "draft"), Ok(Act::Draft(_))));
    assert!(matches!(
        act(point, "narrow"),
        Ok(Act::Open(Page::ClaimImpact(_)))
    ));
    assert_eq!(
        act(point, "queue").as_ref().unwrap_err(),
        "No local check database is open"
    );
    // The challenging result is told with its point, and the supporting one is not a problem.
    assert!(rows.iter().all(|row| !row.id.starts_with("challenge:")));
    let ids = |family| {
        rows.iter()
            .filter(|row| row.family == family)
            .map(|row| row.id.split(':').next().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids(Family::Record),
        ["described", "hypothesis", "repeats", "second", "repeats"]
    );
    assert_eq!(
        ids(Family::Decision),
        ["over", "over", "shared", "older", "changed"]
    );
    assert_eq!(
        row(&rows, "over:synapse-budget:S002").title,
        "Point S002 is over the limit: 16 ms, limit 12 ms"
    );
    assert_eq!(counts(&w, None, None), (5, 5));
}

#[test]
fn a_check_can_be_queued_once_and_then_waits_for_a_judgement() {
    let w = demo(|_, _| {});
    let rows = collect(&w, Some(&[]), None, Lang(false));
    let Ok(Act::Queue(point)) = act(row(&rows, S013), "queue") else {
        panic!("an open database allows the check");
    };
    let target = point.freeze(&w).unwrap();
    let task = Task {
        id: "task:q".into(),
        attempts: vec![Attempt {
            id: "attempt:q".into(),
            requested_by: "Analyst".into(),
            observation: Some(Observation {
                input_hash: target.hash().into(),
                value: target.value(),
                unit: target.unit().into(),
                threshold: target.threshold(),
                result: CheckResult::AboveThreshold,
                method: target.method(),
            }),
            finding: Some(ProposedFinding {
                id: "finding:q".into(),
                author: "Analyst".into(),
            }),
            assessment: None,
        }],
        target,
    };
    let rows = collect(&w, Some(std::slice::from_ref(&task)), None, Lang(false));
    let waiting = row(&rows, "assess:task:q:attempt:q");
    assert_eq!(waiting.family, Family::Decision);
    assert!(waiting.page.is_ok());
    assert!(matches!(
        act(waiting, "review"),
        Ok(Act::Open(Page::Workspace(PageKind::Review, _)))
    ));
    assert!(act(row(&rows, S013), "queue").is_err());
}

#[test]
fn rows_are_made_again_only_for_another_language_or_read() {
    let w = demo(|_, _| {});
    let target = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
    let mut tasks = vec![Task {
        id: "task:q".into(),
        attempts: vec![Attempt {
            id: "attempt:q".into(),
            requested_by: "Analyst".into(),
            observation: None,
            finding: None,
            assessment: None,
        }],
        target,
    }];
    let made = |tasks: &[Task], polish| view::made(&w, Some(tasks), None, Lang(polish));
    let first = made(&tasks, false);
    assert_eq!(first, made(&tasks, false));
    assert_ne!(first, made(&tasks, true));
    tasks[0].attempts[0].finding = Some(ProposedFinding {
        id: "finding:q".into(),
        author: "Analyst".into(),
    });
    assert_ne!(first, made(&tasks, false));
}

#[test]
fn an_unmapped_source_is_a_record_issue_with_a_way_to_setup() {
    let w = demo(|_, mapping| {
        mapping.remove("synapse-data");
    });
    let rows = collect(&w, None, None, Lang(false));
    let source = row(&rows, "source:synapse-data");
    assert_eq!(source.family, Family::Record);
    assert_eq!(source.title, "No folder is set for SYNAPSE");
    assert_eq!(source.detail, "synapse-data · unmapped");
    // Both roles bind the same root, so the folder is linked once.
    assert_eq!(source.links.len(), 1);
    assert_eq!(source.links[0].0, "SYNAPSE · synapse-data/.");
    assert!(matches!(
        act(source, "setup"),
        Ok(Act::Setup(TreeTarget::Binding(project, repo, _)))
            if project == "synapse" && repo == "synapse-data"
    ));
    assert_eq!(
        row(&rows, "experiment:synapse-budget").family,
        Family::Record
    );
    assert!(rows.iter().all(|row| !row.id.starts_with("over:synapse")));
    assert_eq!(counts(&w, None, None), (6, 4));
}

#[test]
fn a_read_with_nothing_wrong_has_no_rows() {
    let w = demo(|manifest, _| {
        manifest["experiments"] = serde_json::json!([]);
    });
    assert!(collect(&w, Some(&[]), None, Lang(false)).is_empty());
    assert_eq!(counts(&w, None, None), (0, 0));
}

/// The same relation from the side of the hypothesis: the claim is what tests it.
#[test]
fn a_hypothesis_is_tested_by_the_claim_in_both_languages() {
    let w = demo(|_, _| {});
    for (polish, words) in [
        (false, "H-03 · tested by claim C-017, version 2 · "),
        (true, "H-03 · sprawdza ją teza C-017, wersja 2 · "),
    ] {
        let rows = collect(&w, None, None, Lang(polish));
        let missing = row(&rows, "hypothesis:seed-grid:H-03");
        assert!(missing.detail.starts_with(words), "{}", missing.detail);
    }
}

#[test]
fn a_range_row_needs_a_recorded_range() {
    for (covers, raised) in [
        (Some("range"), true),
        (Some("points"), false),
        (None, false),
    ] {
        let rows = collect(&covering(covers, None), None, None, Lang(false));
        let found = rows.iter().any(|row| row.id == "range:seed-grid");
        assert_eq!(found, raised, "{covers:?}");
    }
    let rows = collect(&covering(Some("range"), None), None, None, Lang(false));
    let range = row(&rows, "range:seed-grid");
    assert_eq!(range.family, Family::Decision);
    assert_eq!(
        range.title,
        "A claim about a range is checked only at 17 points"
    );
}

#[test]
fn the_wording_of_a_scope_does_not_decide() {
    let w = covering(Some("range"), Some("sampled points"));
    let rows = collect(&w, None, None, Lang(false));
    let range = row(&rows, "range:seed-grid");
    assert!(range.detail.contains("sampled points"), "{}", range.detail);
}

#[test]
fn the_radiocarbon_lab_raises_the_range_row_only_over_a_declared_grid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let example = root.join("docs/examples/radiocarbon");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(example.join("local.json")).unwrap()).unwrap();
    for source in mapping.values_mut() {
        source.path = root.join(&source.path);
    }
    let manifest = fs::read_to_string(example.join("radiocarbon.solution.json")).unwrap();
    let w = Workspace::load(manifest, &mapping).unwrap();
    let rows = collect(&w, None, None, Lang(false));
    let ranges: Vec<_> = rows
        .iter()
        .map(|row| row.id.as_str())
        .filter(|id| id.starts_with("range:"))
        .collect();
    assert_eq!(ranges, ["range:last-9000-years"]);
}
