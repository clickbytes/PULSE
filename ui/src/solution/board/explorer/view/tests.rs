use super::*;
use std::path::Path;

fn research(raw: &str) -> Workspace {
    let mut map: Mapping = serde_json::from_str(include_str!(
        "../../../../../../docs/examples/solution/local.json"
    ))
    .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for source in map.values_mut() {
        source.path = root.join(&source.path);
    }
    Workspace::load(raw.into(), &map).unwrap()
}

fn peers() -> Workspace {
    research(include_str!(
        "../../../../../../docs/examples/peers/research.solution.json"
    ))
}

fn record() -> TreeTarget {
    TreeTarget::Document("lab-01/latency/papers/claims/C-0013.md".into())
}

fn file() -> TreeTarget {
    TreeTarget::File("latency".into(), "papers".into(), "claims/C-0013.md".into())
}

const SERIES_REPO: &str = "measurements";
const SERIES_PATH: &str = "series/a/latency.samples.json";
const TWO_PROJECTS: &str =
    include_str!("../../../../../../docs/examples/solution/research.solution.json");

fn series() -> TreeTarget {
    TreeTarget::Dataset(format!("{SERIES_REPO}/{SERIES_PATH}"))
}

fn series_file(project: &str) -> TreeTarget {
    TreeTarget::File(project.into(), SERIES_REPO.into(), SERIES_PATH.into())
}

#[test]
fn reveal_opens_the_exact_source_mode_and_only_clears_the_blocking_filter() {
    let w = peers();
    let mut state = State::default();
    state.views[Mode::Topic.index()].filter = "c-0013".into();
    state.views[Mode::Files.index()].filter = "no matching file".into();
    let lang = Lang(false);

    assert_eq!(state.reveal(&w, &record(), lang), Some(record()));
    assert!(state.mode == Mode::Topic);
    assert!(!state.filter_cleared);
    assert_eq!(state.views[Mode::Topic.index()].filter, "c-0013");
    assert_eq!(state.reveal(&w, &file(), lang), Some(file()));
    assert!(state.mode == Mode::Files);
    assert!(state.filter_cleared);
    assert!(state.views[Mode::Files.index()].filter.is_empty());
    assert_eq!(state.views[Mode::Topic.index()].filter, "c-0013");
    let row = state.views[Mode::Files.index()].row.clone().unwrap();
    assert_eq!(row.0.last(), Some(&file()));
    assert!(state.visible_rows(Mode::Files, lang).rank(&row).is_some());

    assert_eq!(
        state.reveal(&w, &TreeTarget::Lab, lang),
        Some(TreeTarget::Lab)
    );
    assert!(state.focus_lab);
    assert!(!state.restore_focus);
}

#[test]
fn mode_switch_opens_a_unique_record_and_keeps_its_collapsed_destination() {
    let w = peers();
    let mut state = State::default();
    let lang = Lang(false);
    assert_eq!(state.reveal(&w, &record(), lang), Some(record()));
    let (translated, context) = state.switch_mode(&w, Mode::Files, Some(&record()));
    assert_eq!(translated, Some(file()));
    assert!(context.is_none());
    let row = state.views[Mode::Files.index()].row.clone().unwrap();
    let parent = RowKey(row.0[..row.0.len() - 1].to_vec());
    assert!(state.visible_rows(Mode::Files, lang).rank(&row).is_some());

    state.views[Mode::Files.index()].set_open(parent, false);
    assert_eq!(
        state.switch_mode(&w, Mode::Topic, Some(&file())).0,
        Some(record())
    );
    assert_eq!(
        state.switch_mode(&w, Mode::Files, Some(&record())).0,
        Some(file())
    );
    assert!(state.visible_rows(Mode::Files, lang).rank(&row).is_none());
}

#[test]
fn measurement_used_by_two_documents_translates_through_its_only_bound_project() {
    let w = peers();
    let data = series();
    let TreeTarget::Dataset(key) = &data else {
        unreachable!()
    };
    assert_eq!(w.view.consumers[key].len(), 2);
    let mut state = State::default();
    let lang = Lang(false);
    assert_eq!(state.reveal(&w, &data, lang), Some(data.clone()));
    let (translated, context) = state.switch_mode(&w, Mode::Files, Some(&data));
    let file = series_file("latency");
    assert_eq!(translated, Some(file.clone()));
    assert!(context.is_none());
    let row = state.views[Mode::Files.index()].row.clone().unwrap();
    assert_eq!(row.0.last(), Some(&file));
    assert!(state.visible_rows(Mode::Files, lang).rank(&row).is_some());
    assert_eq!(
        state.switch_mode(&w, Mode::Topic, Some(&file)).0,
        Some(data)
    );
}

#[test]
fn measurement_bound_to_two_projects_keeps_its_selection_when_switching_to_files() {
    let w = research(TWO_PROJECTS);
    let data = series();
    let lang = Lang(false);
    let mut state = State::default();
    assert_eq!(state.reveal(&w, &data, lang), Some(data.clone()));
    let (translated, context) = state.switch_mode(&w, Mode::Files, Some(&data));
    assert!(translated.is_none());
    assert_eq!(
        context.and_then(|row| row.0.last().cloned()),
        Some(TreeTarget::Study("latency".into()))
    );
    assert!(state.views[Mode::Files.index()].row.is_none());
}

#[test]
fn a_reference_only_file_does_not_translate_to_another_projects_measurement() {
    let mut manifest = Manifest::parse(TWO_PROJECTS).unwrap();
    let replication = manifest
        .nodes
        .iter_mut()
        .find(|node| node.id == "replication")
        .unwrap();
    let binding = replication
        .bindings
        .iter_mut()
        .find(|binding| binding.repo == SERIES_REPO && binding.role == Role::Data)
        .unwrap();
    binding.role = Role::Reference;
    let w = research(&serde_json::to_string(&manifest).unwrap());
    let mut state = State::default();
    let file = series_file("replication");
    assert_eq!(state.reveal(&w, &file, Lang(false)), Some(file.clone()));
    let (translated, context) = state.switch_mode(&w, Mode::Topic, Some(&file));
    assert_eq!(translated, None);
    assert_eq!(
        context.and_then(|row| row.0.last().cloned()),
        Some(TreeTarget::Study("replication".into()))
    );
    assert!(state.views[Mode::Topic.index()].row.is_none());
}

#[test]
fn context_restore_recovers_both_modes_without_requesting_keyboard_focus() {
    let mut state = State::default();
    state.views[Mode::Topic.index()].filter = "C-017".into();
    state.views[Mode::Files.index()].filter = "seed.csv".into();
    let remembered = Some(RowKey(vec![file()]));
    state.views[Mode::Files.index()].row = remembered.clone();
    state.focus_lab = true;
    let origin = state.origin();

    state.mode = Mode::Files;
    state.views[Mode::Topic.index()].filter.clear();
    state.views[Mode::Files.index()].filter.clear();
    state.views[Mode::Files.index()].row = None;
    state.restore_context(origin.clone());
    assert!(state.mode == Mode::Topic);
    assert_eq!(state.views[Mode::Topic.index()].filter, "C-017");
    assert_eq!(state.views[Mode::Files.index()].filter, "seed.csv");
    assert_eq!(state.views[Mode::Files.index()].row, remembered);
    assert!(!state.restore_focus);
    assert!(!state.focus_lab);

    state.restore(origin);
    assert!(state.focus_lab);
    assert!(!state.restore_focus);
}

#[test]
fn pinned_source_and_threshold_signals_are_exposed_without_changing_row_names() {
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    let lang = Lang(false);
    let mut manifest = Manifest::parse(include_str!(
        "../../../../../../docs/examples/experiments/history.solution.json"
    ))
    .unwrap();
    let seed = manifest
        .nodes
        .iter_mut()
        .find(|node| node.id == "seed")
        .unwrap();
    seed.bindings.push(Binding {
        repo: "seed-data".into(),
        role: Role::Reference,
        root: "unknown-subroot".into(),
    });
    let mut map: Mapping = serde_json::from_str(include_str!(
        "../../../../../../docs/examples/experiments/local.json"
    ))
    .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for source in map.values_mut() {
        source.path = root.join(&source.path);
    }
    map.remove("synapse-data");
    let w = Workspace::load(serde_json::to_string(&manifest).unwrap(), &map).unwrap();
    let mut group = Node::new(TreeTarget::Group("demo".into(), "test".into()), "Combined");
    group.children = vec![
        Arc::new(Node::new(
            TreeTarget::View("seed-grid".into(), "fine".into()),
            "fine",
        )),
        Arc::new(Node::new(
            TreeTarget::Binding("synapse".into(), "synapse-data".into(), ".".into()),
            "binding",
        )),
    ];
    let group = Arc::new(group);
    let indexed = signals::Signals::new(&w, std::slice::from_ref(&group));
    assert_eq!(
        indexed.get(&group, false),
        Some(signals::Signal::Unavailable)
    );
    assert_eq!(indexed.get(&group, true), None);

    let mut state = State::default();
    state.reveal(&w, &TreeTarget::Study("synapse".into()), lang);
    // Tall enough for both projects unfolded: only the rows in view are built.
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 1600.0))
        .with_context_setup(crate::theme::apply)
        .build_ui_state(
            |ui, (w, state)| {
                state.draw(ui, lang, w, None, &TreeTarget::Lab, None);
            },
            (w, state),
        );
    assert_eq!(
        h.get_by_label("SYNAPSE")
            .accesskit_node()
            .description()
            .as_deref(),
        Some("Source unavailable")
    );
    assert_eq!(
        h.get_by_label("D-031@1")
            .accesskit_node()
            .description()
            .as_deref(),
        Some("Recomputed threshold exceedance")
    );
    // The second project starts folded.
    h.get_by_label("Expand SYNAPSE").click();
    h.run();
    for label in ["Q-budget", "seed-data/unknown-subroot"] {
        let description = h
            .get_by_label(label)
            .accesskit_node()
            .description()
            .unwrap_or_default();
        assert!(!description.contains("Source unavailable"));
        assert!(!description.contains("Recomputed threshold exceedance"));
    }
    assert!(h
        .get_by_label("Q-budget")
        .accesskit_node()
        .description()
        .unwrap_or_default()
        .contains("Which recorded workloads exceed their individual latency budgets?"));
}

#[test]
fn the_tree_says_how_many_projects_and_folders_it_holds() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    mapping.remove("synapse-data");
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let w = pulse::solution::Workspace::load(
        std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap();
    let h = egui_kittest::Harness::builder()
        .with_context_setup(crate::theme::apply)
        .with_size(egui::vec2(320., 700.))
        .build_ui_state(
            move |ui, state: &mut State| {
                state.draw(ui, Lang(false), &w, None, &TreeTarget::Lab, None);
            },
            State::default(),
        );
    use egui_kittest::kittest::Queryable;
    h.get_by_label("2 projects · 1 of 2 folders found");
}

fn study_of(id: &str) -> TreeTarget {
    TreeTarget::Study(id.into())
}

fn project_open(state: &mut State, id: &str) -> bool {
    let rows = state.visible_rows(Mode::Topic, Lang(false));
    let rank = rows.rank(&RowKey(vec![study_of(id)])).unwrap();
    let open = rows.get(rank).unwrap().open;
    open
}

#[test]
fn a_project_that_was_read_stays_unfolded_when_another_page_opens() {
    let w = research(TWO_PROJECTS);
    let mut state = State::default();
    state.follow_active(&w, &study_of("latency"));
    assert!(project_open(&mut state, "latency"));
    assert!(!project_open(&mut state, "replication"));

    state.follow_active(&w, &study_of("replication"));
    assert!(project_open(&mut state, "latency"));
    assert!(project_open(&mut state, "replication"));
}

#[test]
fn a_page_change_does_not_reopen_projects_after_collapse_all() {
    let w = research(TWO_PROJECTS);
    let mut state = State::default();
    state.follow_active(&w, &study_of("latency"));
    let view = &mut state.views[Mode::Topic.index()];
    view.branches = Arc::default();
    view.collapse_all = true;

    state.follow_active(&w, &study_of("replication"));
    assert!(state.views[Mode::Topic.index()].branches.is_empty());
    assert!(!project_open(&mut state, "latency"));
    assert!(!project_open(&mut state, "replication"));
}

#[test]
fn the_offered_project_stays_unfolded_when_a_page_of_another_opens() {
    let w = research(TWO_PROJECTS);
    let mut state = State::default();
    let projects: Vec<_> = state
        .roots(Mode::Topic, &w)
        .iter()
        .map(|node| node.target.clone())
        .collect();
    let open = |state: &mut State, project: &TreeTarget| {
        let rows = state.visible_rows(Mode::Topic, Lang(false));
        let rank = rows.rank(&RowKey(vec![project.clone()])).unwrap();
        let open = rows.get(rank).unwrap().open;
        open
    };

    state.follow_active(&w, &TreeTarget::Lab);
    assert!(open(&mut state, &projects[0]));
    assert!(!open(&mut state, &projects[1]));

    state.follow_active(&w, &projects[1]);
    assert!(open(&mut state, &projects[0]));
    assert!(open(&mut state, &projects[1]));
}

#[test]
fn a_claim_page_unfolds_its_own_project_among_the_files() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut map: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for source in map.values_mut() {
        source.path = root.join(&source.path);
    }
    let raw = std::fs::read_to_string(examples.join("history.solution.json")).unwrap();
    let w = Workspace::load(raw, &map).unwrap();
    for (own, other) in [
        ("seed-grid", "synapse-budget"),
        ("synapse-budget", "seed-grid"),
    ] {
        let mut state = State {
            mode: Mode::Files,
            ..State::default()
        };
        let claim = TreeTarget::Claim(ClaimKey::new(&w.view.experiments[own]));
        state.follow_active(&w, &claim);
        let rows = state.visible_rows(Mode::Files, Lang(false));
        let open = |experiment: &str| {
            let project = study_of(&w.view.experiments[experiment].node);
            let rank = rows.rank(&RowKey(vec![project])).unwrap();
            let open = rows.get(rank).unwrap().open;
            open
        };
        assert!(open(own), "{own}");
        assert!(!open(other), "{other}");
    }
}

#[test]
fn projects_on_a_row_come_outermost_first_and_include_the_row_itself() {
    let outer = study_of("outer");
    let inner = study_of("inner");
    let group = TreeTarget::Group("inner".into(), "claims".into());
    let row = RowKey(vec![outer.clone(), inner.clone(), group, record()]);
    let both = [
        RowKey(vec![outer.clone()]),
        RowKey(vec![outer.clone(), inner.clone()]),
    ];
    assert_eq!(projects_on(&row), both);
    assert_eq!(projects_on(&RowKey(vec![outer, inner])), both);
}

#[test]
fn the_row_of_the_open_page_is_marked_until_another_row_is_picked() {
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut map: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for source in map.values_mut() {
        source.path = root.join(&source.path);
    }
    let raw = std::fs::read_to_string(examples.join("history.solution.json")).unwrap();
    let w = Workspace::load(raw, &map).unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(320.0, 900.0))
        .with_context_setup(crate::theme::apply)
        .build_ui_state(
            move |ui, (state, selected): &mut (State, Option<TreeTarget>)| {
                let active = study_of("synapse");
                state.draw(ui, Lang(false), &w, selected.as_ref(), &active, None);
            },
            (State::default(), None),
        );
    h.run();
    let marked = |h: &Harness<'_, (State, Option<TreeTarget>)>, label: &str| {
        h.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
    };
    h.get_by_label("Collapse SYNAPSE");
    h.get_by_label("Expand SEED");
    assert!(marked(&h, "SYNAPSE"));
    assert!(!marked(&h, "SEED"));

    h.state_mut().1 = Some(study_of("seed"));
    h.run();
    assert!(marked(&h, "SEED"));
    assert!(!marked(&h, "SYNAPSE"));
}

#[test]
fn a_result_that_disagrees_with_its_claim_has_the_warning_sign() {
    use crate::icons::Icon;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut map: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for source in map.values_mut() {
        source.path = root.join(&source.path);
    }
    let raw = std::fs::read_to_string(examples.join("history.solution.json")).unwrap();
    let w = Workspace::load(raw, &map).unwrap();
    let key = ClaimKey::new(&w.view.experiments["seed-grid"]);
    let sign = |id: &str| kinds::icon_in(&w, &TreeTarget::Finding(key.clone(), id.into()));
    assert_eq!(sign("F-057"), Icon::Conflicts);
    assert_eq!(sign("F-042"), Icon::Check);
}

#[test]
fn a_row_whose_experiment_cannot_be_read_says_so() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut map: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    map.remove("synapse-data");
    for source in map.values_mut() {
        source.path = root.join(&source.path);
    }
    let raw = std::fs::read_to_string(examples.join("history.solution.json")).unwrap();
    let w = Workspace::load(raw, &map).unwrap();
    let mut said = std::collections::BTreeMap::new();
    let mut rows: Vec<_> = topic::build(&w).into_iter().map(Arc::new).collect();
    while let Some(row) = rows.pop() {
        let words = describe::words(Lang(false), &w, &row);
        said.insert(format!("{:?}", row.target), words);
        rows.extend(row.children.iter().cloned());
    }
    let of = |target: TreeTarget| said[&format!("{target:?}")].as_deref();
    for target in [
        TreeTarget::Experiment("synapse-budget".into()),
        TreeTarget::Dataset("synapse-budget".into()),
    ] {
        assert_eq!(of(target), Some("cannot be read"));
    }
    assert_ne!(
        of(TreeTarget::Experiment("seed-grid".into())),
        Some("cannot be read")
    );
}
