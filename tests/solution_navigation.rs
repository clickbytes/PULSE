use pulse::{
    command::{Navigate, Navigation},
    solution::{Mapping, Workspace},
};

fn workspace() -> Workspace {
    let map: Mapping = serde_json::from_str(include_str!("../docs/examples/solution/local.json"))
        .expect("fixture mappings");
    Workspace::load(
        include_str!("../docs/examples/solution/research.solution.json").into(),
        &map,
    )
    .expect("fixture solution")
}

fn claim(w: &Workspace, node: &str) -> String {
    w.view
        .documents
        .iter()
        .find(|(_, d)| d.node == node && d.id == "C-0013")
        .unwrap()
        .0
        .clone()
}

#[test]
fn history_preserves_repository_specific_document_and_sample_across_refresh() {
    let w = workspace();
    let mut nav = Navigation::default();
    let paper = claim(&w, "latency");
    let model = claim(&w, "replication");
    nav.apply(&w, Navigate::Document(paper.clone())).unwrap();
    nav.apply(&w, Navigate::Sample("A-02".into())).unwrap();
    nav.apply(&w, Navigate::Document(model.clone())).unwrap();
    nav.apply(&w, Navigate::Back).unwrap();
    assert_eq!(nav.current.document.as_deref(), Some(paper.as_str()));
    assert_eq!(nav.current.sample.as_deref(), Some("A-02"));

    let loaded = workspace();
    assert!(nav.reconcile(&w, &loaded).is_empty());
    assert_eq!(nav.tabs, [paper.clone(), model.clone()]);
    nav.apply(&loaded, Navigate::Forward).unwrap();
    assert_eq!(nav.current.document.as_deref(), Some(model.as_str()));
    assert_eq!(nav.current.sample, None);
    nav.apply(&loaded, Navigate::Back).unwrap();
    assert_eq!(nav.current.document.as_deref(), Some(paper.as_str()));
    assert_eq!(nav.current.sample.as_deref(), Some("A-02"));
    nav.apply(&loaded, Navigate::Sample("A-01".into())).unwrap();
    assert!(nav.forward.is_empty());
}

#[test]
fn refresh_reports_removed_documents_and_samples_without_substituting() {
    let w = workspace();
    let paper = claim(&w, "latency");
    let model = claim(&w, "replication");
    let mut nav = Navigation::default();
    nav.apply(&w, Navigate::Document(paper.clone())).unwrap();
    nav.apply(&w, Navigate::Sample("A-02".into())).unwrap();
    nav.apply(&w, Navigate::Document(model.clone())).unwrap();
    nav.apply(&w, Navigate::Back).unwrap();

    let mut changed = workspace();
    changed.view.documents.remove(&model);
    let series = w.view.documents[&paper].measurement.as_ref().unwrap();
    changed
        .view
        .series
        .get_mut(series)
        .unwrap()
        .samples
        .remove("A-02");
    assert_eq!(
        nav.reconcile(&w, &changed),
        [
            format!("Document unavailable: {model}"),
            format!("Sample unavailable: A-02 ({paper})"),
        ]
    );
    assert_eq!(nav.tabs.as_slice(), std::slice::from_ref(&paper));
    assert_eq!(nav.current.document.as_deref(), Some(paper.as_str()));
    assert_eq!(nav.current.sample, None);
    assert!(nav.forward.is_empty());
    assert!(nav.history.is_empty());
}

#[test]
fn opening_a_specific_sample_is_atomic_and_uses_one_history_step() {
    let w = workspace();
    let mut nav = Navigation::default();
    nav.apply(&w, Navigate::Node("replication".into())).unwrap();
    let origin = nav.current.clone();
    let select = |s: &str| Navigate::DocumentSample {
        document: "lab-01/latency/papers/claims/C-0013.md".into(),
        sample: s.into(),
    };
    assert!(nav.apply(&w, select("unknown")).is_err());
    assert_eq!(nav.current, origin);
    assert!(nav.history.is_empty() && nav.tabs.is_empty());
    nav.apply(&w, select("A-02")).unwrap();
    assert_eq!(nav.current.sample.as_deref(), Some("A-02"));
    assert_eq!(nav.history.len(), 1);
    nav.apply(&w, Navigate::Back).unwrap();
    assert_eq!(nav.current, origin);
    nav.apply(&w, Navigate::Forward).unwrap();
    assert_eq!(nav.current.sample.as_deref(), Some("A-02"));
}
