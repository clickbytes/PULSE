use super::*;
use crate::{solution::testkit::*, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};
use std::fs;

const SINGLE: &str = include_str!("../../../../docs/examples/solution/single.solution.json");
type Window = Harness<'static, PulseApp>;

struct Source {
    file: PathBuf,
    receipt: PathBuf,
    note: PathBuf,
    map: PathBuf,
}

fn source(parent: &Path, name: &str) -> Source {
    let dir = parent.join(name);
    let root = dir.join("notebook");
    fs::create_dir_all(&root).unwrap();
    let note = root.join("note.md");
    let file = dir.join("solution.json");
    let map = dir.join("local.json");
    let receipt = dir.join("snapshot.json");
    fs::write(&file, SINGLE).unwrap();
    fs::write(&note, format!("Original {name}")).unwrap();
    fs::write(
        &map,
        serde_json::to_vec(&serde_json::json!({"notebook":{"provider":"folder","path":root}}))
            .unwrap(),
    )
    .unwrap();
    Source {
        file,
        receipt,
        note,
        map,
    }
}

fn window(app: PulseApp) -> Window {
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_max_steps(80)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    settle(&mut h);
    h
}

fn register(h: &mut Window, src: &Source) {
    h.state_mut()
        .model
        .solution
        .open_mapped(&src.file, &src.map);
    settle(h);
    click(h, "Setup");
    press(h, "Check this solution at startup");
    press(h, "Include in startup review");
    let s = &mut h.state_mut().model.solution;
    assert!(s.startup.active.as_ref().unwrap().baseline_path().is_none());
    s.save_path = src.receipt.display().to_string();
    h.run();
    click(h, "Confirm visit on save");
    press(h, "Save new snapshot");
    let s = &h.state().model.solution;
    assert!(s.startup.active.as_ref().unwrap().baseline_path().is_some());
    assert!(s.prefs.visits.is_empty());
}

fn checked(h: &mut Window) {
    for _ in 0..500 {
        h.step();
        if !h.state().model.solution.startup.scan.running() {
            h.run();
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("startup worker did not finish")
}

#[test]
fn same_identity_two_locations_preserve_baselines_on_disk_and_open_only_the_selected_root() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join("state.json");
    let a = source(tmp.path(), "a");
    let b = source(tmp.path(), "b");
    let mut app = PulseApp::with_state(None, Some(state.clone()));
    app.model.solution.active = true;
    let mut h = window(app);
    register(&mut h, &a);
    register(&mut h, &b);
    h.state_mut()
        .model
        .solution
        .prefs
        .recent
        .push(tmp.path().join("recent-only.json").display().to_string());
    h.state_mut().save_now();
    drop(h);
    fs::write(&a.note, "Revised").unwrap();
    let mut h = window(PulseApp::with_state(None, Some(state.clone())));
    checked(&mut h);
    h.get_by_label("Inventory changed");
    h.get_by_label("Inventory unchanged");
    let s = &h.state().model.solution;
    assert!(s.active && s.startup.shown);
    assert_eq!(s.startup.scan.results.len(), 2);
    let result = s.startup.scan.results[&a.file.canonicalize().unwrap()]
        .as_ref()
        .unwrap();
    assert_eq!(result.changes.as_ref().unwrap().affected, ["notes"]);
    let snapshot_hash = result.baseline_hash.clone();
    press(&mut h, "Open solution · #1");
    let s = &h.state().model.solution;
    assert_eq!(
        s.workspace.as_ref().unwrap().view.documents["lab-01/notes/notebook/note.md"].raw,
        "Revised"
    );
    assert_eq!(s.changes.as_ref().unwrap().affected, ["notes"]);
    h.key_press(egui::Key::F5);
    settle(&mut h);
    click(&mut h, "Startup review");
    press(&mut h, "Recheck sources");
    checked(&mut h);
    let s = &h.state().model.solution;
    assert_eq!(
        s.startup.scan.results[&a.file.canonicalize().unwrap()]
            .as_ref()
            .unwrap()
            .baseline_hash,
        snapshot_hash
    );
    press(&mut h, "Open solution · #2");
    let s = &h.state().model.solution;
    assert_eq!(
        s.workspace.as_ref().unwrap().view.documents["lab-01/notes/notebook/note.md"].raw,
        "Original b"
    );
    assert!(s.changes.as_ref().unwrap().affected.is_empty());
    click(&mut h, "Startup review");
    press(&mut h, "Open confirmed snapshot · #2");
    h.get_by_label("Historical snapshot");
    click(&mut h, "Startup review");
    press(&mut h, "Stop checking · #2");
    assert_eq!(h.state().model.solution.prefs.startup.len(), 2);
    press(&mut h, "Confirm removal · #2");
    checked(&mut h);
    assert_eq!(h.state().model.solution.prefs.startup.len(), 1);
    assert!(b.file.is_file() && b.note.is_file() && b.receipt.is_file());
    h.state_mut().save_now();
    drop(h);
    let app = PulseApp::with_state(Some(&a.file), Some(state));
    let mut h = window(app);
    settle(&mut h);
    let s = &h.state().model.solution;
    assert!(!s.startup.shown);
    assert_eq!(s.prefs.startup.len(), 1);
    assert!(s.startup.active.is_some());
}

#[test]
fn first_visit_missing_confirmation_and_partial_inventory_are_distinct() {
    let tmp = tempfile::tempdir().unwrap();
    let a = source(tmp.path(), "a");
    let b = source(tmp.path(), "b");
    let c = source(tmp.path(), "c");
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    for src in [&a, &b, &c] {
        let map = serde_json::from_slice(&fs::read(&src.map).unwrap()).unwrap();
        let w = Workspace::load(SINGLE.to_owned(), &map).unwrap();
        let baseline = if src.file != a.file {
            w.save(&src.receipt, false).unwrap();
            Some(src.receipt.as_path())
        } else {
            None
        };
        let reg = Registration::approve(&src.file, &w, baseline).unwrap();
        s.prefs.startup.push(Entry::Known(Box::new(reg)));
    }
    fs::remove_file(&b.receipt).unwrap();
    fs::rename(c.note.parent().unwrap(), tmp.path().join("missing-root")).unwrap();
    s.start_if_registered();
    let mut h = window(app);
    checked(&mut h);
    h.get_by_label("First visit");
    h.get_by_label("Sources unavailable");
    let results = &h.state().model.solution.startup.scan.results;
    assert!(results[&b.file.canonicalize().unwrap()].is_err());
    let missing = results[&c.file.canonicalize().unwrap()].as_ref().unwrap();
    assert_eq!(missing.status, StartupStatus::Unavailable);
    assert!(missing
        .changes
        .as_ref()
        .unwrap()
        .files
        .values()
        .all(Vec::is_empty));
}

use crate::solution::testkit::startup_alias;

#[test]
fn refresh_of_registered_alias_rechecks_the_approved_origin_before_loading() {
    use startup_alias::Alias;
    let tmp = tempfile::tempdir().unwrap();
    let a = source(tmp.path(), "a");
    let b = source(tmp.path(), "b");
    let alias = Alias::new(tmp.path().join("mapped"), a.note.parent().unwrap());
    fs::write(
        &a.map,
        serde_json::to_vec(&serde_json::json!({"notebook":{"provider":"folder","path":alias.0}}))
            .unwrap(),
    )
    .unwrap();
    let mut app = PulseApp::new(None);
    app.model.solution.active = true;
    let mut h = window(app);
    register(&mut h, &a);
    let shown = h.state().model.solution.workspace.clone().unwrap();
    alias.retarget(b.note.parent().unwrap());
    h.key_press(egui::Key::F5);
    for _ in 0..400 {
        h.step();
        if h.state().model.solution.failed {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let s = &h.state().model.solution;
    assert!(s.failed, "{}", s.message);
    assert!(Arc::ptr_eq(&shown, s.workspace.as_ref().unwrap()));
    assert_eq!(
        s.workspace.as_ref().unwrap().view.documents["lab-01/notes/notebook/note.md"].raw,
        "Original a"
    );
}

#[test]
fn live_open_does_not_inherit_the_map_or_visit_of_an_identical_file_elsewhere() {
    let tmp = tempfile::tempdir().unwrap();
    let a = source(tmp.path(), "a");
    let b = source(tmp.path(), "b");
    let mut app = PulseApp::new(None);
    app.model.solution.open_mapped(&a.file, &a.map);
    let mut h = window(app);
    click(&mut h, "Setup");
    h.state_mut().model.solution.save_path = a.receipt.display().to_string();
    h.run();
    click(&mut h, "Confirm visit on save");
    press(&mut h, "Save new snapshot");
    h.state_mut().model.solution.open(&b.file);
    settle(&mut h);
    let s = &h.state().model.solution;
    assert!(s.workspace.as_ref().unwrap().mapping.is_empty());
    assert!(s.workspace.as_ref().unwrap().view.documents.is_empty());
    assert!(s.basis == Basis::Previous && s.changes.is_none());
    h.state_mut().model.solution.open(&a.file);
    settle(&mut h);
    let s = &h.state().model.solution;
    assert!(s.basis == Basis::Confirmed);
    assert_eq!(s.workspace.as_ref().unwrap().view.documents.len(), 1);
}

#[test]
fn loaded_inbox_counts_belong_only_to_the_open_location_and_never_serialize() {
    let tmp = tempfile::tempdir().unwrap();
    let a = source(tmp.path(), "a");
    let b = source(tmp.path(), "b");
    // Both origins deliberately share a manifest and database scope.
    let demo = workspace();
    for src in [&a, &b] {
        fs::write(&src.file, &demo.receipt.manifest).unwrap();
        fs::write(&src.map, serde_json::to_vec(&demo.mapping).unwrap()).unwrap();
    }
    let db = tmp.path().join("personal-checks.sqlite");
    let mut app = PulseApp::new(None);
    app.model.solution.active = true;
    let mut h = window(app);
    register(&mut h, &a);
    register(&mut h, &b);
    let mut store = pulse::verification::VerificationStore::open(&db).unwrap();
    use pulse::verification::{Action, FrozenSample, Outcome as CheckOutcome};
    let target =
        FrozenSample::from_workspace(&demo, "lab-01/latency/papers/claims/C-0013.md", "A-02")
            .unwrap();
    let CheckOutcome::Queued { task, attempt } = store
        .execute(
            "queue",
            &Action::Queue {
                target: Box::new(target),
                requested_by: "First reviewer".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected queued task")
    };
    store
        .execute(
            "run",
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    store
        .execute(
            "proposal",
            &Action::Propose {
                task,
                attempt,
                author: "Local analyst".into(),
            },
        )
        .unwrap();
    drop(store);
    let s = &mut h.state_mut().model.solution;
    s.checks.path = db.display().to_string();
    let w = s.workspace.clone().unwrap();
    s.load_inbox(&w, None);
    settle(&mut h);
    click(&mut h, "Startup review");
    checked(&mut h);
    h.get_by_label("Loaded inbox · Decisions 1 · Work 0 · Blocked 0");
    h.get_by_label("Local work not loaded");
    assert!(h.query_by_label("Show inbox · #1").is_none());
    h.get_by_label("Show inbox · #2");
    let prefs = serde_json::to_value(&h.state().model.solution.prefs).unwrap();
    assert!(!prefs.to_string().contains("personal-checks"));
    assert!(!prefs.to_string().contains("Local analyst"));
    let mut app = PulseApp::new(None);
    app.model.solution.restore(&prefs);
    app.model.solution.start_if_registered();
    let mut h = window(app);
    checked(&mut h);
    assert_eq!(h.query_all_by_label("Local work not loaded").count(), 2);
}

#[test]
fn startup_challenges_use_only_the_active_explicit_inbox_cut() {
    use pulse::{
        solution::relations::EvidenceRole,
        verification::{
            editorial::{EditorialAction, EditorialScope},
            VerificationStore,
        },
    };

    let tmp = tempfile::tempdir().unwrap();
    let a = source(tmp.path(), "a");
    let b = source(tmp.path(), "b");
    let demo = workspace();
    for src in [&a, &b] {
        fs::write(&src.file, &demo.receipt.manifest).unwrap();
        fs::write(&src.map, serde_json::to_vec(&demo.mapping).unwrap()).unwrap();
    }
    let db = tmp.path().join("private-research-review.sqlite");
    let mut store = VerificationStore::open(&db).unwrap();
    seed_accepted_sample(&mut store, &demo);
    let scope = EditorialScope::from_workspace(&demo);
    let mut app = PulseApp::new(None);
    app.model.solution.active = true;
    let mut h = window(app);
    register(&mut h, &a);
    register(&mut h, &b);
    {
        let s = &mut h.state_mut().model.solution;
        s.checks.path = db.display().to_string();
        let w = s.workspace.clone().unwrap();
        s.load_inbox(&w, None);
    }
    settle(&mut h);
    click(&mut h, "Startup review");
    checked(&mut h);
    h.get_by_label("Loaded challenges · #0");
    h.get_by_label("No challenge review point");
    assert!(h.query_by_label("Show challenge review · #1").is_none());
    press(&mut h, "Show challenge review · #2");
    h.get_by_label("Local editorial history");
    press(&mut h, "Set review point");
    press(&mut h, "Confirm review point · #0");

    let new = store
        .editorial_candidate(&scope, "task:q", "attempt:q")
        .unwrap();
    let first = store
        .execute_editorial(
            "link",
            &scope,
            Some(&demo),
            &EditorialAction::Link {
                finding: new,
                role: EvidenceRole::Challenges,
                editor: "Local reviewer".into(),
                reason: "Exact recorded interpretation.".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    store
        .execute_editorial(
            "withdraw",
            &scope,
            None,
            &EditorialAction::Withdraw {
                head: first.id,
                editor: "Local reviewer".into(),
                reason: "Withdrawn before the next review.".into(),
                occurred_at: None,
            },
        )
        .unwrap();

    click(&mut h, "Startup review");
    checked(&mut h);
    h.get_by_label("Loaded challenges · #0 · Since review #0");
    h.get_by_label("No challenge changes");
    assert!(h.query_by_label("Transient · 1").is_none());
    press(&mut h, "Show challenge review · #2");
    press(&mut h, "Reload inbox");
    click(&mut h, "Startup review");
    checked(&mut h);
    h.get_by_label("Loaded challenges · #2 · Since review #0");
    h.get_by_label("Transient · 1");
    h.get_by_label("Loaded inbox · Decisions 0 · Work 0 · Blocked 0");
    press(&mut h, "Show challenge review · #2");
    h.get_by_label("Local editorial history");
    h.get_by_label("#2 · Raised and removed between reviews · A-02");

    let prefs = serde_json::to_value(&h.state().model.solution.prefs).unwrap();
    assert!(!prefs.to_string().contains("private-research-review"));
    assert!(!prefs.to_string().contains("Local reviewer"));
    assert_eq!(
        h.state().model.solution.prefs.editorial_points[0]
            .known()
            .unwrap()
            .through(),
        0
    );

    click(&mut h, "Startup review");
    checked(&mut h);
    press(&mut h, "Open solution · #1");
    click(&mut h, "Startup review");
    checked(&mut h);
    assert!(h
        .query_by_label("Loaded challenges · #2 · Since review #0")
        .is_none());
    assert_eq!(h.query_all_by_label("Local work not loaded").count(), 2);

    let mut app = PulseApp::new(None);
    app.model.solution.restore(&prefs);
    app.model.solution.start_if_registered();
    let mut h = window(app);
    checked(&mut h);
    assert_eq!(h.query_all_by_label("Local work not loaded").count(), 2);
    assert!(h.query_by_label("Show challenge review · #2").is_none());
}
