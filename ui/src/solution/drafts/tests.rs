use super::*;
use crate::{solution::testkit::*, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};

const DOC: &str = "lab-01/latency/papers/claims/C-0013.md";

fn window(w: Workspace, commands: Vec<Navigate>) -> Harness<'static, PulseApp> {
    window_at(w, commands, OpenedFrom::Memory)
}

fn window_at(
    w: Workspace,
    commands: Vec<Navigate>,
    origin: OpenedFrom,
) -> Harness<'static, PulseApp> {
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install_prepared(Box::new(w), origin, Comparison::Previous(None));
    for cmd in commands {
        s.nav.apply(s.workspace.as_ref().unwrap(), cmd).unwrap();
    }
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_max_steps(60)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    click(&mut h, "Draft claim");
    h
}

#[test]
fn file_origin_and_applied_local_sources_isolate_draft_buffers() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a.json");
    let b = tmp.path().join("b.json");
    let origin = |path: &Path| OpenedFrom::Manifest {
        path: path.into(),
        mapping: None,
    };
    let w = workspace();
    let raw = w.receipt.manifest.clone();
    let map = w.mapping.clone();
    std::fs::write(&a, &raw).unwrap();
    std::fs::write(&b, &raw).unwrap();
    let mut h = window_at(
        w,
        vec![
            Navigate::Document(DOC.into()),
            Navigate::Sample("A-02".into()),
        ],
        origin(&a),
    );
    press(&mut h, "Attach sample · A-02");
    fill(&mut h);
    press(&mut h, "Preview claim");
    edit(&mut h, 7, tmp.path().join("private.md").to_str().unwrap());
    let assert_private = |h: &Harness<'_, PulseApp>| {
        assert_eq!(buffer(h).claim.title, "Latency bound");
        assert_eq!(buffer(h).sample.as_ref().unwrap().sample(), "A-02");
        assert!(buffer(h).output.ends_with("private.md"));
        assert!(buffer(h).preview.is_none());
    };
    let switch = |h: &mut Harness<'_, PulseApp>, path: &Path, map: &Mapping| {
        let w = Workspace::load(raw.clone(), map).unwrap();
        h.state_mut().model.solution.install_prepared(
            Box::new(w),
            origin(path),
            Comparison::Previous(None),
        );
        h.run();
        click(h, "Draft claim");
    };
    h.key_press(egui::Key::F5);
    settle(&mut h);
    click(&mut h, "Draft claim");
    assert_private(&h);
    switch(&mut h, &b, &map);
    assert!(buffer(&h).claim.title.is_empty());
    assert!(buffer(&h).output.is_empty());
    assert!(buffer(&h).sample.is_none());
    switch(&mut h, &a, &map);
    assert_private(&h);

    let mut remapped = map.clone();
    let local = remapped.get_mut("papers").unwrap();
    let changed = tmp.path().join("different-papers");
    let record = Path::new("claims/C-0013.md");
    std::fs::create_dir_all(changed.join("claims")).unwrap();
    std::fs::copy(local.path.join(record), changed.join(record)).unwrap();
    local.path = changed;
    switch(&mut h, &a, &remapped);
    assert!(buffer(&h).claim.title.is_empty());
    assert!(buffer(&h).output.is_empty());
    assert!(buffer(&h).sample.is_none());
    switch(&mut h, &a, &map);
    assert_private(&h);
}

fn edit(h: &mut Harness<'_, PulseApp>, index: usize, value: &str) {
    match index {
        0 | 1 => type_in(h, index, value),
        3 => type_in(h, 2, value),
        7 => type_in(h, 3, value),
        _ => {
            let row = if index == 2 { 0 } else { index - 3 };
            h.query_all_by_role(egui::accesskit::Role::MultilineTextInput)
                .nth(row)
                .unwrap()
                .focus();
            h.run();
            h.event(egui::Event::Text(value.into()));
            h.run();
        }
    }
}

fn fill(h: &mut Harness<'_, PulseApp>) {
    for (index, value) in [
        "C-0042",
        "Latency bound",
        "A bound exists",
        "For every sample",
        "Selected grid",
        "Check the maximum",
    ]
    .into_iter()
    .enumerate()
    {
        edit(h, index, value);
    }
}

fn buffer<'a>(h: &'a Harness<'_, PulseApp>) -> &'a Buffer {
    let s = &h.state().model.solution;
    &s.drafts.buffers[&draft_key(&s.opened_from, s.workspace.as_ref().unwrap()).unwrap()]
}

#[test]
fn keyboard_preview_invalidation_and_external_create_new() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("C-0042.md");
    let mut h = window(
        workspace(),
        vec![
            Navigate::Document(DOC.into()),
            Navigate::Sample("A-02".into()),
        ],
    );
    assert_eq!(buffer(&h).claim.study, "latency");
    assert!(buffer(&h).sample.is_none());
    press(&mut h, "Attach sample · A-02");
    fill(&mut h);
    press(&mut h, "Preview claim");
    assert!(buffer(&h).preview.as_ref().unwrap().context().is_some());
    edit(&mut h, 6, "One cycle");
    assert!(h.query_by_label("Confirm export").is_none());
    press(&mut h, "Preview claim");
    edit(&mut h, 7, file.to_str().unwrap());
    assert!(!file.exists());
    press(&mut h, "Confirm export");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        buffer(&h).preview.as_ref().unwrap().markdown()
    );
    std::fs::write(&file, "different").unwrap();
    h.get_by_label("Confirm export").click_accesskit();
    for _ in 0..200 {
        h.step();
        if h.state().model.solution.failed {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(h.state().model.solution.failed);
    assert_eq!(std::fs::read_to_string(file).unwrap(), "different");
}

#[test]
fn study_is_explicit_and_hidden_draft_survives_navigation_and_refresh() {
    let mut h = window(workspace(), vec![]);
    assert_eq!(buffer(&h).claim.study, "");
    click(&mut h, "Opóźnienia · latency");
    fill(&mut h);
    press(&mut h, "Preview claim");
    assert!(buffer(&h).preview.is_some());
    click(&mut h, "Research");
    h.state_mut().model.solution.nav.current.node = "replication".into();
    click(&mut h, "Draft claim");
    assert_eq!(buffer(&h).claim.study, "latency");
    h.key_press(egui::Key::F5);
    settle(&mut h);
    click(&mut h, "Draft claim");
    assert_eq!(buffer(&h).claim.id, "C-0042");
    assert!(buffer(&h).preview.is_none());
    press(&mut h, "Discard draft");
    press(&mut h, "Keep editing");
    assert_eq!(buffer(&h).claim.id, "C-0042");
    press(&mut h, "Discard draft");
    press(&mut h, "Confirm discard");
    assert_eq!(buffer(&h).claim, ClaimDraft::default());
}

#[test]
fn experiment_pin_cannot_follow_a_study_change() {
    let mut map: Mapping = serde_json::from_str(include_str!(
        "../../../../docs/examples/experiments/local.json"
    ))
    .unwrap();
    for entry in map.values_mut() {
        entry.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&entry.path);
    }
    let w = Workspace::load(
        include_str!("../../../../docs/examples/experiments/annotated.solution.json").into(),
        &map,
    )
    .unwrap();
    let mut h = window(
        w,
        vec![Navigate::Experiment {
            node: "seed".into(),
            focus: pulse::command::ExperimentFocus {
                id: "seed-grid".into(),
                view: "fine".into(),
                sample: Some("S013".into()),
                rank: None,
            },
        }],
    );
    assert_eq!(buffer(&h).claim.study, "seed");
    press(&mut h, "Attach sample · S013");
    fill(&mut h);
    press(&mut h, "Preview claim");
    assert!(buffer(&h)
        .preview
        .as_ref()
        .unwrap()
        .markdown()
        .contains("S013"));
    click(&mut h, "SYNAPSE · synapse");
    press(&mut h, "Preview claim");
    assert!(buffer(&h).preview.is_none());
    assert!(buffer(&h).error.is_some());
    press(&mut h, "Detach sample");
    press(&mut h, "Preview claim");
    assert_eq!(
        buffer(&h).preview.as_ref().unwrap().target().repository,
        "synapse-data"
    );
}
