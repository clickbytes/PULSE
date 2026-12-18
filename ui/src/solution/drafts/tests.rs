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

// ---- a draft that survives a restart

fn restarted(
    w: Workspace,
    commands: Vec<Navigate>,
    origin: OpenedFrom,
    saved: &serde_json::Value,
) -> Harness<'static, PulseApp> {
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.restore(saved);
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

/// What the window would write to its state file.
fn saved_state(h: &Harness<'_, PulseApp>) -> serde_json::Value {
    h.state().model.solution.saved_value()
}

fn file_origin(dir: &Path, w: &Workspace) -> OpenedFrom {
    let path = dir.join("research.solution.json");
    std::fs::write(&path, &w.receipt.manifest).unwrap();
    OpenedFrom::Manifest {
        path,
        mapping: None,
    }
}

#[test]
fn a_draft_comes_back_after_a_restart_with_its_study_and_exact_sample() {
    let tmp = tempfile::tempdir().unwrap();
    let w = workspace();
    let origin = file_origin(tmp.path(), &w);
    let nav = || {
        vec![
            Navigate::Document(DOC.into()),
            Navigate::Sample("A-02".into()),
        ]
    };
    let mut h = window_at(workspace(), nav(), origin.clone());
    press(&mut h, "Attach sample · A-02");
    fill(&mut h);
    h.run();
    let pinned = buffer(&h).sample.as_ref().unwrap().hash().to_owned();
    let state = saved_state(&h);
    assert_eq!(state["drafts"].as_array().unwrap().len(), 1, "{state}");
    assert_eq!(state["drafts"][0]["version"], 1);
    assert_eq!(state["drafts"][0]["claim"]["title"], "Latency bound");
    drop(h);

    // The restart: a new window reads the saved state and opens the same manifest. The draft
    // returns when Draft claim is opened, before anything is typed or attached.
    let h = restarted(workspace(), vec![], origin, &state);
    let b = buffer(&h);
    assert_eq!(b.claim.study, "latency");
    assert_eq!(b.claim.id, "C-0042");
    assert_eq!(b.claim.title, "Latency bound");
    assert_eq!(b.claim.criterion, "Check the maximum");
    assert_eq!(b.sample.as_ref().unwrap().hash(), pinned);
    assert!(b.notices.is_empty() && b.lost_pin.is_none());
    assert!(b.preview.is_none(), "a preview is never restored");
    assert_eq!(saved_state(&h)["drafts"], state["drafts"]);
}

#[test]
fn a_changed_source_after_a_restart_is_named_and_keeps_the_text_without_a_substitute() {
    let tmp = tempfile::tempdir().unwrap();
    let w = workspace();
    let origin = file_origin(tmp.path(), &w);
    let mut h = window_at(
        workspace(),
        vec![
            Navigate::Document(DOC.into()),
            Navigate::Sample("A-02".into()),
        ],
        origin.clone(),
    );
    press(&mut h, "Attach sample · A-02");
    fill(&mut h);
    h.run();
    let state = saved_state(&h);
    drop(h);

    // The papers source is now a folder that holds the claim but not the measurements it pinned.
    let mut remapped = w.mapping.clone();
    let local = remapped.get_mut("papers").unwrap();
    let changed = tmp.path().join("different-papers");
    let record = Path::new("claims/C-0013.md");
    std::fs::create_dir_all(changed.join("claims")).unwrap();
    std::fs::copy(local.path.join(record), changed.join(record)).unwrap();
    local.path = changed;
    let raw = w.receipt.manifest.clone();
    let moved = Workspace::load(raw, &remapped).unwrap();
    let h = restarted(moved, vec![Navigate::Document(DOC.into())], origin, &state);
    let b = buffer(&h);
    assert_eq!(b.claim.title, "Latency bound", "the text is kept");
    assert!(b.sample.is_none(), "no sample takes the pin's place");
    // The manifest bytes are the same, but the buffer key changed with the applied sources: that
    // is named, together with what happened to the pin.
    assert!(
        b.notices.contains(&DraftProblem::SourcesChanged),
        "{:?}",
        b.notices
    );
    assert!(
        b.notices.iter().any(|p| matches!(
            p,
            DraftProblem::SampleMissing { sample, .. } | DraftProblem::SampleChanged { sample, .. }
                if sample.sample() == "A-02"
        )),
        "{:?}",
        b.notices
    );
    assert!(h
        .query_by_label_contains("changed since the draft was saved")
        .is_some());
    let lost = b.lost_pin.as_ref().expect("the pin is kept");
    assert_eq!(lost.sample(), "A-02");
    assert!(h
        .query_by_label_contains("Saved sample, not attached")
        .is_some());
    // The saved copy still names the same pin, so a later start with the source back restores it.
    let again = saved_state(&h);
    assert_eq!(again["drafts"][0]["sample"], state["drafts"][0]["sample"]);
    assert_eq!(again["drafts"][0]["claim"], state["drafts"][0]["claim"]);
}

#[test]
fn a_missing_study_after_a_restart_is_named_and_the_text_is_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let w = workspace();
    let origin = file_origin(tmp.path(), &w);
    let mut h = window_at(workspace(), vec![], origin.clone());
    click(&mut h, "Opóźnienia · latency");
    fill(&mut h);
    h.run();
    let mut state = saved_state(&h);
    drop(h);
    // The same manifest file now has no study of that name (the saved study is renamed here).
    state["drafts"][0]["claim"]["study"] = "gone".into();
    let h = restarted(workspace(), vec![], origin, &state);
    let b = buffer(&h);
    assert_eq!(b.claim.study, "gone", "no other study is chosen for it");
    assert_eq!(b.claim.title, "Latency bound");
    assert!(b
        .notices
        .iter()
        .any(|p| matches!(p, DraftProblem::StudyMissing { study } if study == "gone")));
    assert!(h
        .query_by_label_contains("The draft's study is not in this manifest")
        .is_some());
}

#[test]
fn an_unreadable_saved_draft_is_kept_and_written_back_unchanged_never_overwritten() {
    let tmp = tempfile::tempdir().unwrap();
    let w = workspace();
    let origin = file_origin(tmp.path(), &w);
    let mut h = window_at(workspace(), vec![], origin.clone());
    click(&mut h, "Opóźnienia · latency");
    fill(&mut h);
    h.run();
    let mut state = saved_state(&h);
    drop(h);
    // An entry from a newer build sits next to this build's own entry; another has an unknown
    // version for this very manifest.
    let newer = serde_json::json!({"version": 2, "key": "later", "text": "from a newer build"});
    let mut same_key = state["drafts"][0].clone();
    same_key["version"] = 7.into();
    same_key["claim"]["title"] = "written by version 7".into();
    state["drafts"] = serde_json::json!([newer, same_key, state["drafts"][0].clone()]);

    let mut h = restarted(workspace(), vec![], origin, &state);
    assert_eq!(
        buffer(&h).claim.title,
        "Latency bound",
        "the readable entry is used"
    );
    edit(&mut h, 1, "Latency bound, edited");
    h.run();
    let after = saved_state(&h);
    let entries = after["drafts"].as_array().unwrap();
    assert_eq!(entries.len(), 3, "{after}");
    assert!(
        entries.contains(&state["drafts"][0]),
        "the newer entry is intact"
    );
    assert!(
        entries.contains(&state["drafts"][1]),
        "the version 7 entry is intact"
    );
    assert!(entries
        .iter()
        .any(|e| e["version"] == 1 && e["claim"]["title"] == "Latency boundLatency bound, edited"));
}

#[test]
fn discard_and_a_successful_export_clear_the_saved_draft() {
    let tmp = tempfile::tempdir().unwrap();
    let w = workspace();
    let origin = file_origin(tmp.path(), &w);
    let file = tmp.path().join("C-0042.md");
    let mut h = window_at(
        workspace(),
        vec![
            Navigate::Document(DOC.into()),
            Navigate::Sample("A-02".into()),
        ],
        origin,
    );
    press(&mut h, "Attach sample · A-02");
    fill(&mut h);
    h.run();
    assert_eq!(saved_state(&h)["drafts"].as_array().unwrap().len(), 1);

    // A successful export removes the saved copy; the text stays in the window.
    press(&mut h, "Preview claim");
    edit(&mut h, 7, file.to_str().unwrap());
    press(&mut h, "Confirm export");
    let started = std::time::Instant::now();
    while !(file.exists() && h.state().model.solution.pending.is_none()) {
        assert!(
            started.elapsed() < std::time::Duration::from_secs(60),
            "the exported file {} was not created and the export not finished within 60 s",
            file.display()
        );
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run();
    assert!(file.exists());
    assert_eq!(buffer(&h).claim.id, "C-0042");
    assert!(saved_state(&h)["drafts"].as_array().unwrap().is_empty());

    // The next edit saves it again; discarding it removes the entry.
    edit(&mut h, 2, "A narrower statement");
    h.run();
    assert_eq!(saved_state(&h)["drafts"].as_array().unwrap().len(), 1);
    press(&mut h, "Discard draft");
    press(&mut h, "Confirm discard");
    h.run();
    assert!(saved_state(&h)["drafts"].as_array().unwrap().is_empty());
}

// ---- state file round trips (what the window writes and reads at a restart)

fn window_on(
    state: &Path,
    w: Workspace,
    origin: OpenedFrom,
    commands: Vec<Navigate>,
    open_draft: bool,
) -> Harness<'static, PulseApp> {
    let mut app = PulseApp::with_state(None, Some(state.to_path_buf()));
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
    if open_draft {
        click(&mut h, "Draft claim");
    } else {
        h.run();
    }
    h
}

/// The `solutions` part of the window state file on disk.
fn solutions_on_disk(state: &Path) -> serde_json::Value {
    let doc: serde_json::Value = serde_json::from_slice(&std::fs::read(state).unwrap()).unwrap();
    doc["ui"]["layout"]["solutions"].clone()
}

fn doc_sample_nav() -> Vec<Navigate> {
    vec![
        Navigate::Document(DOC.into()),
        Navigate::Sample("A-02".into()),
    ]
}

#[test]
fn a_refused_draft_from_a_finding_does_not_lose_the_saved_draft() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join("state.json");
    let w = workspace();
    let origin = file_origin(tmp.path(), &w);
    let mut h = window_on(&state, workspace(), origin.clone(), doc_sample_nav(), true);
    press(&mut h, "Attach sample · A-02");
    fill(&mut h);
    h.run();
    h.state_mut().save_now();
    assert_eq!(
        solutions_on_disk(&state)["drafts"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    drop(h);

    // After the restart the window does not open Draft claim first: a finding asks for a draft
    // with another sample, which the saved draft's own pin refuses.
    let mut h = window_on(&state, workspace(), origin, vec![], false);
    let other = FrozenSample::from_workspace(&workspace(), DOC, "A-03").unwrap();
    let studio = &mut h.state_mut().model.solution;
    let refused = studio.draft_from_finding(&workspace(), &other);
    assert!(refused.is_err(), "the draft already has another sample");
    h.run();
    h.state_mut().save_now();
    let on_disk = solutions_on_disk(&state);
    let drafts = on_disk["drafts"].as_array().unwrap();
    assert_eq!(drafts.len(), 1, "{on_disk}");
    assert_eq!(drafts[0]["claim"]["title"], "Latency bound");
    assert_eq!(drafts[0]["sample"]["sample"], "A-02");
}

#[test]
fn an_unreadable_preference_is_written_back_and_does_not_erase_the_saved_drafts() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join("state.json");
    let w = workspace();
    let origin = file_origin(tmp.path(), &w);
    let mut h = window_on(&state, workspace(), origin.clone(), vec![], true);
    click(&mut h, "Opóźnienia · latency");
    fill(&mut h);
    h.run();
    h.state_mut().save_now();
    drop(h);

    // A newer build wrote a widget this build does not know, and a whole new setting.
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state).unwrap()).unwrap();
    doc["ui"]["layout"]["solutions"]["hidden"] = serde_json::json!(["a_widget_from_the_future"]);
    doc["ui"]["layout"]["solutions"]["future_setting"] = serde_json::json!({"a": [1, 2]});
    std::fs::write(&state, serde_json::to_vec(&doc).unwrap()).unwrap();
    let before = solutions_on_disk(&state);

    let mut h = window_on(&state, workspace(), origin, vec![], false);
    // The window says which saved setting it could not read, and keeps it.
    let studio = &mut h.state_mut().model.solution;
    assert!(
        studio.failed && studio.message.contains("hidden"),
        "{}",
        studio.message
    );
    studio.failed = false;
    click(&mut h, "Draft claim");
    // The draft is restored, in spite of the field that cannot be read.
    assert_eq!(buffer(&h).claim.title, "Latency bound");
    edit(&mut h, 1, "!");
    h.run();
    h.state_mut().save_now();
    let after = solutions_on_disk(&state);
    assert_eq!(after["hidden"], before["hidden"]);
    assert_eq!(after["future_setting"], before["future_setting"]);
    assert_eq!(after["drafts"].as_array().unwrap().len(), 1, "{after}");
    assert_eq!(after["drafts"][0]["claim"]["title"], "Latency bound!");
}

#[test]
fn a_saved_value_that_is_not_an_object_is_kept_whole() {
    let mut app = PulseApp::new(None);
    let raw = serde_json::json!(["from", "somewhere else"]);
    app.model.solution.restore(&raw);
    assert_eq!(app.model.solution.saved_value(), raw);
}

#[test]
fn drafts_with_a_buffer_in_this_window_are_never_dropped_past_the_limit() {
    let tmp = tempfile::tempdir().unwrap();
    let w = workspace();
    let origin = file_origin(tmp.path(), &w);
    let mut h = window_at(workspace(), vec![], origin);
    click(&mut h, "Opóźnienia · latency");
    fill(&mut h);
    h.run();
    let key = {
        let s = &h.state().model.solution;
        draft_key(&s.opened_from, s.workspace.as_ref().unwrap()).unwrap()
    };
    // The open draft's entry is the oldest of 31: 30 newer ones from other manifests sit before it.
    let s = &mut h.state_mut().model.solution;
    let own = s.prefs.drafts.remove(0);
    for i in 0..30 {
        let mut entry = serde_json::to_value(&own).unwrap();
        entry["key"] = format!("other-{i}").into();
        s.prefs.drafts.push(serde_json::from_value(entry).unwrap());
    }
    s.prefs.drafts.push(own);
    // Saving another buffer adds an entry at the front and trims the list.
    let workspace = s.workspace.clone().unwrap();
    s.drafts.buffers.insert(
        "probe".into(),
        Buffer {
            claim: ClaimDraft {
                title: "another draft".into(),
                ..Default::default()
            },
            ..Default::default()
        },
    );
    s.save_draft("probe", &workspace);
    let kept: Vec<_> = s
        .prefs
        .drafts
        .iter()
        .filter_map(SavedEntry::known)
        .map(|d| d.key().to_owned())
        .collect();
    assert!(kept.contains(&key), "the entry of an open draft stays");
    assert_eq!(kept[0], "probe");
    assert_eq!(kept.len(), 21, "the 20 newest and the open draft: {kept:?}");
}
