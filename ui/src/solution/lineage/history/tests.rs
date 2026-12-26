use super::*;

fn seed() -> Experiment {
    let mut map: Mapping = serde_json::from_str(include_str!(
        "../../../../../docs/examples/experiments/local.json"
    ))
    .unwrap();
    for source in map.values_mut() {
        source.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&source.path);
    }
    Workspace::load(
        include_str!("../../../../../docs/examples/experiments/history.solution.json").into(),
        &map,
    )
    .unwrap()
    .view
    .experiments
    .remove("seed-grid")
    .unwrap()
}

#[test]
fn finding_relations_and_run_target_use_the_exact_claim_revision() {
    let mut experiment = seed();
    let relations: Vec<_> = claim_findings(&experiment)
        .map(|relation| (relation.source.as_str(), relation.role.as_str()))
        .collect();
    assert_eq!(relations, [("F-042", "supports"), ("F-057", "challenges")]);
    let record = declared_history(&experiment).unwrap();
    let target = HistoryTarget::new(&experiment, record, "RUN-041");
    assert!(target.matches(&experiment, record));
    assert_eq!(
        target.focus(&experiment).unwrap().visible_sample(),
        Some("S013")
    );
    assert_eq!(target.node, "seed");
    assert_eq!(target.experiment, "seed-grid");
    experiment.node = "other-project".into();
    assert!(!target.matches(&experiment, declared_history(&experiment).unwrap()));
    experiment.node = "seed".into();
    experiment.evaluation.claim.revision = 1;
    assert!(!target.matches(&experiment, declared_history(&experiment).unwrap()));
    assert!(claim_findings(&experiment).next().is_none());
    experiment.evaluation.claim.revision = 2;
    let Some(HistoryProjection::Available(record)) = &mut experiment.history else {
        panic!("missing history");
    };
    record.provenance.history.sha256 = "new source receipt".into();
    assert!(target.declared_run(&experiment).is_none());
    assert!(target.focus(&experiment).is_none());
}

#[test]
fn experiment_runs_keep_declared_findings_linked_to_an_earlier_claim_revision() {
    use egui_kittest::{kittest::Queryable, Harness};

    let mut experiment = seed();
    let Some(HistoryProjection::Available(record)) = &mut experiment.history else {
        panic!("missing history");
    };
    let challenge = record
        .relations
        .iter_mut()
        .find(|relation| relation.source == "F-057")
        .unwrap();
    challenge.target = "C-017@1".into();

    assert!(claim_findings(&experiment).all(|relation| relation.source != "F-057"));
    let (run, target) = experiment_runs(&experiment)
        .find(|(run, _)| run.finding == "F-057")
        .unwrap();
    let (_, resolved) = target.declared_run(&experiment).unwrap();
    assert_eq!(resolved.id, run.id);
    assert_eq!(
        target.focus(&experiment).unwrap().visible_sample(),
        Some("S013")
    );

    let mut window = Harness::builder()
        .with_context_setup(crate::theme::apply)
        .build_ui_state(
            |ui, (experiment, opened)| {
                if let Some(target) = finding_page(ui, Lang(false), experiment, "F-057", false) {
                    *opened = Some(target);
                }
            },
            (experiment, None),
        );
    window.get_by_label("disagrees with claim C-017, version 1");
    window.get_by_label("Open run · RUN-041").click();
    window.run();
    assert_eq!(window.state().1.as_ref(), Some(&target));
}

#[test]
fn declared_sample_target_refuses_a_missing_view_or_sample() {
    let mut experiment = seed();
    let run = declared_history(&experiment)
        .unwrap()
        .runs
        .iter()
        .find(|run| run.id == "RUN-041")
        .unwrap();
    let (_, focus) = run_focus(&experiment, run).expect("exact declared target");
    assert_eq!(focus.id, "seed-grid");
    assert_eq!(focus.view, "fine");
    assert_eq!(focus.visible_sample(), Some("S013"));
    let mut run: AuthoredRun = serde_json::from_value(serde_json::to_value(run).unwrap()).unwrap();

    run.view = "missing".into();
    assert!(run_focus(&experiment, &run).is_none());
    run.view = "coarse".into();
    assert!(experiment.evaluation.samples.contains_key("S013"));
    assert!(run_focus(&experiment, &run).is_none());
    run.view = "fine".into();
    experiment.evaluation.samples.remove("S013");
    assert!(run_focus(&experiment, &run).is_none());
}
