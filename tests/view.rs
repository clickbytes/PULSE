//! The view layer (src/view.rs) against the numbers of docs/PLAN-IT2.md section 1.4, which come
//! from independent oracles, and against its own rules (order, filters, absent state, navigation).
mod support;
use pulse::state::State;
use pulse::view::*;
use serde_json::{json, Value};
use support::*;

fn hl3() -> (tempfile::TempDir, Session) {
    let (t, _git) = bundle("half-life-3");
    // The bundle clone has `main` checked out; a session reads its HEAD.
    let s = Session::open(&t.path().join("half-life-3")).unwrap();
    (t, s)
}

fn ids(v: &QueueView) -> Vec<&str> {
    v.rows.iter().map(|r| r.id.as_str()).collect()
}

#[test]
fn queue_of_half_life_3_has_the_eleven_records_of_ra13_in_the_documented_order() {
    let (_t, s) = hl3();
    let q = s.queue(&RevSpec::Head, &QueueFilter::default()).unwrap();
    assert_eq!(q.total, 11);
    assert_eq!(q.hidden_by_filter, 0);
    let mut sorted = ids(&q);
    sorted.sort();
    assert_eq!(
        sorted,
        [
            "Q-0001", "Q-0002", "Q-0004", "Q-0006", "Q-0009", "T-0001", "T-0004", "T-0005",
            "T-0006", "T-0007", "T-0008"
        ]
    );
    // the order rule: needs author first, then kind, then open before proposed, then id
    for w in q.rows.windows(2) {
        assert_ne!(
            queue_order(&w[0], &w[1]),
            std::cmp::Ordering::Greater,
            "{} before {}",
            w[0].id,
            w[1].id
        );
    }
    assert!(q.rows[0].needs.iter().any(|n| n == "author"));
}

#[test]
fn filters_hide_rows_and_say_how_many() {
    let (_t, s) = hl3();
    let author = s
        .queue(
            &RevSpec::Head,
            &QueueFilter {
                only_author: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!((author.rows.len(), author.hidden_by_filter), (2, 9));
    let text = s
        .queue(
            &RevSpec::Head,
            &QueueFilter {
                text: "q-000".into(),
                ..Default::default()
            },
        )
        .unwrap();
    assert!(text.rows.iter().all(|r| r.id.starts_with("Q-")));
    let none = s
        .queue(
            &RevSpec::Head,
            &QueueFilter {
                kinds: vec!["decisions".into()],
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        (none.rows.len(), none.total),
        (0, 11),
        "a filter that hides everything still reports the total"
    );
}

#[test]
fn inspector_of_c_0013_shows_the_support_of_ra16() {
    let (_t, s) = hl3();
    let i = s.inspect(&RevSpec::Head, "C-0013").unwrap();
    assert_eq!(i.presence, Presence::Present);
    let sup: Vec<&str> = i.support.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(sup, ["S-0001", "S-0003", "S-0006", "S-0007"]);
    let s1 = i.support.iter().find(|r| r.id == "S-0001").unwrap();
    assert_eq!(s1.also_supports, ["C-0006", "C-0014", "C-0016"]);
    assert_eq!(i.cited_in_prose_by, ["I-0002"]);
    assert_eq!(i.kind.as_deref(), Some("claims"));
    assert!(i.statement.is_some());
    assert!(!i.history.is_empty());
}

#[test]
fn retro_of_c_0012_shows_the_withdrawal_as_a_correction_not_a_replacement() {
    let (_t, s) = hl3();
    let at = RevSpec::Commit("9444f6d^".into());
    let r = s.retro("C-0012", &at, &RevSpec::Head).unwrap();
    assert_eq!(r.then.status.as_deref(), Some("reported"));
    assert_eq!(r.now.status.as_deref(), Some("withdrawn"));
    assert!(r.withdrawn && r.status_changed && !r.absent_at_now);
    // the historical answer is the same when asked on its own
    assert_eq!(s.inspect(&at, "C-0012").unwrap(), r.then);
    assert!(
        s.retro("C-0012", &RevSpec::Head, &at).is_err(),
        "backwards is refused"
    );
}

#[test]
fn an_absent_record_is_explicit_and_never_filled_from_head() {
    let (_t, s) = hl3();
    // C-0033 exists only in later upstream history; Q-9999 never exists.
    let i = s.inspect(&RevSpec::Head, "Q-9999").unwrap();
    assert!(
        matches!(i.presence, Presence::Absent { ref at } if at.len() == 7),
        "{i:?}"
    );
    assert!(i.status.is_none() && i.support.is_empty() && i.history.is_empty());
    // a record present at HEAD but asked about at the first commit
    let first = s
        .git()
        .lines_pub(&["rev-list", "--max-parents=0", "HEAD"])
        .unwrap()
        .remove(0);
    let old = s.inspect(&RevSpec::Commit(first), "C-0013").unwrap();
    assert!(matches!(old.presence, Presence::Absent { .. }), "{old:?}");
    assert!(
        s.inspect(&RevSpec::Commit("no-such-revision".into()), "C-0013")
            .is_err(),
        "a bad revision is an error, not HEAD"
    );
}

#[test]
fn revisions_list_head_then_tags_newest_first() {
    let (_t, s) = hl3();
    let r = s.revisions().unwrap();
    assert_eq!(r[0].label, "HEAD");
    assert_eq!(r[0].kind, RevKind::Head);
    assert!(r.len() > 1, "half-life-3 has tags");
    assert!(r[1..].iter().all(|x| x.kind == RevKind::Tag));
}

#[test]
fn keyboard_navigation_stays_inside_the_list() {
    let row = |id: &str| QueueRow {
        id: id.into(),
        kind: "tasks".into(),
        status: "open".into(),
        title: String::new(),
        needs: vec![],
        waiting_on: vec![],
        ready: true,
        source: "records".into(),
    };
    let rows = vec![row("T-0001"), row("T-0002"), row("T-0003")];
    assert_eq!(next_row(&rows, None).as_deref(), Some("T-0001"));
    assert_eq!(next_row(&rows, Some("T-0001")).as_deref(), Some("T-0002"));
    assert_eq!(next_row(&rows, Some("T-0003")).as_deref(), Some("T-0003"));
    assert_eq!(next_row(&rows, Some("X-0000")).as_deref(), Some("T-0001"));
    assert_eq!(prev_row(&rows, Some("T-0001")).as_deref(), Some("T-0001"));
    assert_eq!(prev_row(&rows, Some("T-0003")).as_deref(), Some("T-0002"));
    assert_eq!(prev_row(&rows, None).as_deref(), Some("T-0003"));
    assert_eq!(next_row(&[], None), None);
    assert_eq!(prev_row(&[], Some("T-0001")), None);
}

#[test]
fn window_state_round_trips_through_the_state_file_and_keeps_other_sections() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("state.json");
    let ui = UiState {
        selected: Some("C-0013".into()),
        revision: RevSpec::Commit("v0.1.0".into()),
        filter: QueueFilter {
            only_author: true,
            ..Default::default()
        },
        layout: Some(json!({"opaque": [1, 2, 3]})),
        ..Default::default()
    };
    let mut st = State::open(&path).unwrap();
    st.set_ui(ui.to_value()).unwrap();
    let back = UiState::from_value(State::open(&path).unwrap().ui()).unwrap();
    assert_eq!(back, ui);
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(
        doc["cursors"].is_object() && doc["snapshots"].is_object(),
        "other sections kept"
    );
    // nothing saved yet gives the default; another version is refused with a reason
    assert_eq!(UiState::from_value(None).unwrap(), UiState::default());
    let err = UiState::from_value(Some(&json!({"version": 2}))).unwrap_err();
    assert!(err.to_string().contains("version 2"), "{err}");
    assert!(UiState::from_value(Some(&json!("not an object"))).is_err());
    // a field added by a later build is ignored, the known ones still read
    let newer = json!({"version": 1, "selected": "Q-0001", "future_field": true});
    assert_eq!(
        UiState::from_value(Some(&newer))
            .unwrap()
            .selected
            .as_deref(),
        Some("Q-0001")
    );
}

#[test]
fn a_registry_claim_can_be_inspected() {
    let r = Scratch::new();
    r.commit(
        &[("registry/d1.toml", "[[claim]]\nid = \"D1-001\"\nstatus = \"open\"\nkind = \"question\"\nstatement = \"Is it exact?\"\n")],
        "registry",
    );
    let s = Session::open(r.path()).unwrap();
    let q = s.queue(&RevSpec::Head, &QueueFilter::default()).unwrap();
    assert_eq!(ids(&q), ["D1-001"]);
    assert_eq!(q.rows[0].source, "registry");
    let i = s.inspect(&RevSpec::Head, "D1-001").unwrap();
    assert_eq!(i.presence, Presence::Present);
    assert_eq!(i.kind.as_deref(), Some("registry claim"));
    assert_eq!(i.statement.as_deref(), Some("Is it exact?"));
}

mod commands {
    use super::*;
    use pulse::command::{apply, Command, CATALOG};

    #[test]
    fn every_command_changes_state_only_through_apply_and_refusals_change_nothing() {
        let (_t, s) = hl3();
        let mut ui = UiState::default();
        apply(&mut ui, &s, None, Command::SelectNext).unwrap();
        let first = s
            .queue(&RevSpec::Head, &QueueFilter::default())
            .unwrap()
            .rows[0]
            .id
            .clone();
        assert_eq!(ui.selected.as_deref(), Some(first.as_str()));
        apply(&mut ui, &s, None, Command::SelectPrev).unwrap();
        assert_eq!(
            ui.selected.as_deref(),
            Some(first.as_str()),
            "stays at the top"
        );
        apply(&mut ui, &s, None, Command::ToggleAuthorFilter).unwrap();
        assert!(ui.filter.only_author);
        apply(&mut ui, &s, None, Command::SetFilterText("T-".into())).unwrap();
        assert_eq!(ui.filter.text, "T-");

        let before = ui.clone();
        assert!(apply(
            &mut ui,
            &s,
            None,
            Command::SetRevision(RevSpec::Commit("nope".into()))
        )
        .is_err());
        assert!(apply(&mut ui, &s, None, Command::Select("two words".into())).is_err());
        assert!(
            apply(&mut ui, &s, None, Command::Capture).is_err(),
            "no state file"
        );
        assert_eq!(ui, before, "refused commands leave the state as it was");

        apply(
            &mut ui,
            &s,
            None,
            Command::SetRevision(RevSpec::Commit("9444f6d^".into())),
        )
        .unwrap();
        // pinned to the commit it named, with the typed name kept for display (REVIEW-UI1 U7)
        assert_eq!(
            ui.revision,
            RevSpec::Commit("3c1912f2641e3e1aa8339c4ab6390d7b5b5ff355".into())
        );
        assert_eq!(ui.revision_label.as_deref(), Some("9444f6d^"));
        apply(
            &mut ui,
            &s,
            None,
            Command::SetRevision(RevSpec::Commit("HEAD".into())),
        )
        .unwrap();
        assert_eq!(
            (ui.revision.clone(), ui.revision_label.clone()),
            (RevSpec::Head, None)
        );
        ui.layout = Some(json!({"x": 1}));
        apply(&mut ui, &s, None, Command::ResetLayout).unwrap();
        assert_eq!(ui.layout, None);
    }

    #[test]
    fn capture_freezes_the_selected_record_at_the_viewed_revision() {
        let (t, s) = hl3();
        let mut st = State::open(t.path().join("state.json")).unwrap();
        let mut ui = UiState {
            selected: Some("C-0012".into()),
            ..Default::default()
        };
        apply(
            &mut ui,
            &s,
            None,
            Command::SetRevision(RevSpec::Commit("9444f6d^".into())),
        )
        .unwrap();
        let e = apply(&mut ui, &s, Some(&mut st), Command::Capture).unwrap();
        let snap = e.captured.unwrap();
        let again = st.reopen(s.git(), snap["id"].as_str().unwrap()).unwrap();
        assert_eq!(again["status"], "reported", "{again}");
    }

    #[test]
    fn commands_serialise_for_replay_and_the_catalog_names_each_once() {
        let c = Command::SetRevision(RevSpec::Commit("v1".into()));
        let back: Command = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        let mut names: Vec<&str> = CATALOG.iter().map(|c| c.name).collect();
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n);
        let mut keys: Vec<&str> = CATALOG.iter().map(|c| c.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), n, "no key bound twice");
    }
}

/// G2 of docs/PLAN-IT2.md: the view equals the independent oracle (tools/oracle_view.py).
#[test]
fn view_equals_the_independent_oracle() {
    let exp: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("fixtures/real/expected_view.json")).unwrap(),
    )
    .unwrap();
    let h = &exp["half-life-3"];
    let (_t, s) = hl3();
    assert_eq!(s.head(), h["commit"].as_str().unwrap());
    let filters = [
        ("no_filter", QueueFilter::default()),
        (
            "only_author",
            QueueFilter {
                only_author: true,
                ..Default::default()
            },
        ),
        (
            "only_ready",
            QueueFilter {
                only_ready: true,
                ..Default::default()
            },
        ),
    ];
    for (name, f) in filters {
        let got: Vec<String> = s
            .queue(&RevSpec::Head, &f)
            .unwrap()
            .rows
            .into_iter()
            .map(|r| r.id)
            .collect();
        let want: Vec<String> = serde_json::from_value(h["queue"][name].clone()).unwrap();
        assert_eq!(got, want, "queue {name}");
    }
    for (id, e) in h["inspect"].as_object().unwrap() {
        let i = s.inspect(&RevSpec::Head, id).unwrap();
        assert_eq!(
            i.presence == Presence::Present,
            e["present"] == true,
            "{id}"
        );
        assert_eq!(i.kind.as_deref(), e["kind"].as_str(), "{id} kind");
        assert_eq!(i.status.as_deref(), e["status"].as_str(), "{id} status");
        assert_eq!(i.title.as_deref(), e["title"].as_str(), "{id} title");
        let sup: Vec<&str> = i.support.iter().map(|r| r.id.as_str()).collect();
        let want: Vec<&str> = e["support"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap())
            .collect();
        assert_eq!(sup, want, "{id} support");
        for r in &i.support {
            let want: Vec<String> =
                serde_json::from_value(e["also_supports"][&r.id].clone()).unwrap();
            assert_eq!(r.also_supports, want, "{id} {} also supports", r.id);
        }
        let mut deps = i.rests_on_it.clone();
        deps.sort();
        let want: Vec<String> = serde_json::from_value(e["dependants"].clone()).unwrap();
        assert_eq!(deps, want, "{id} dependants");
    }
    let at = &h["at_parent_of_9444f6d"];
    let then = s
        .inspect(
            &RevSpec::Commit(at["commit"].as_str().unwrap().into()),
            "C-0012",
        )
        .unwrap();
    assert_eq!(then.status.as_deref(), at["status"].as_str());
    let labels: Vec<String> = s
        .revisions()
        .unwrap()
        .into_iter()
        .map(|r| r.label)
        .collect();
    let want: Vec<String> = serde_json::from_value(h["revisions"].clone()).unwrap();
    assert_eq!(labels, want);
}

/// Found in iteration 2: the status history of a question or task was always empty.
#[test]
fn status_history_covers_every_kind_not_only_claims() {
    let r = Scratch::new();
    let q = |status: &str| {
        format!("---\nid: Q-0001\nkind: question\nstatus: {status}\ntitle: \"q\"\n---\n\n## Statement\n\nWhy?\n")
    };
    r.commit(
        &[("IDS.txt", "Q-0001\n"), ("questions/Q-0001.md", &q("open"))],
        "open",
    );
    r.commit(&[("questions/Q-0001.md", &q("answered"))], "answer");
    let s = Session::open(r.path()).unwrap();
    let i = s.inspect(&RevSpec::Head, "Q-0001").unwrap();
    let statuses: Vec<&str> = i.history.iter().map(|(_, st)| st.as_str()).collect();
    assert_eq!(statuses, ["open", "answered"]);
}

/// REVIEW-UI1 U1, U2, U3, U4, U5.
#[test]
fn review_ui1_duplicates_case_and_problems() {
    let r = Scratch::new();
    let rec = |id: &str, kind: &str, needs: &str| {
        format!("---\nid: {id}\nkind: {kind}\nstatus: open\ntitle: \"x\"\nneeds: [{needs}]\n---\n\n## Statement\n\nx\n")
    };
    r.commit(
        &[
            ("IDS.txt", "Q-0001\nT-0001\nT-0002\n"),
            ("questions/Q-0001.md", &rec("Q-0001", "question", "Author")),
            ("tasks/Q-0001.md", &rec("Q-0001", "task", "")),
            ("tasks/T-0001.md", &rec("T-0001", "task", "")),
            ("tasks/T-0002.md", "no front matter\n"),
        ],
        "dups",
    );
    let s = Session::open(r.path()).unwrap();
    let q = s.queue(&RevSpec::Head, &QueueFilter::default()).unwrap();
    // U5: `Author` counts as the author
    let author = s
        .queue(
            &RevSpec::Head,
            &QueueFilter {
                only_author: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(ids(&author), ["Q-0001"]);
    // U1: J passes over both copies of Q-0001
    let mut sel = None;
    let mut seen = vec![];
    for _ in 0..4 {
        sel = next_row(&q.rows, sel.as_deref());
        seen.push(sel.clone().unwrap());
    }
    assert!(seen.contains(&"T-0001".to_string()), "{seen:?}");
    assert_eq!(prev_row(&q.rows, Some("T-0001")).as_deref(), Some("Q-0001"));
    // U4: the unreadable record is listed as a problem, not silently missing
    assert!(
        q.problems.iter().any(|(p, _)| p == "tasks/T-0002.md"),
        "{:?}",
        q.problems
    );
    // U2: the duplicate is named in the inspector
    let i = s.inspect(&RevSpec::Head, "Q-0001").unwrap();
    assert!(
        i.warnings.iter().any(|w| w.contains("also exists in")),
        "{:?}",
        i.warnings
    );
    // U3: a lower-case id selects the record
    let mut ui = UiState::default();
    pulse::command::apply(
        &mut ui,
        &s,
        None,
        pulse::command::Command::Select("t-0001".into()),
    )
    .unwrap();
    assert_eq!(ui.selected.as_deref(), Some("T-0001"));
}

/// Opt-in: the live fate-of-carbon checkout against `fixtures/real/expected_view_live.json`
/// (written by `tools/oracle_view.py --live`). Set `PULSE_FATE_OF_CARBON` to the checkout.
#[test]
fn live_fate_of_carbon_equals_the_oracle() {
    let Ok(dir) = std::env::var("PULSE_FATE_OF_CARBON") else {
        eprintln!("skipped: PULSE_FATE_OF_CARBON is not set");
        return;
    };
    let exp: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("fixtures/real/expected_view_live.json")).unwrap(),
    )
    .unwrap();
    let e = &exp["fate-of-carbon"];
    let s = Session::open(std::path::Path::new(&dir)).unwrap();
    let at = RevSpec::Commit(e["commit"].as_str().unwrap().into());
    let queue = |f: QueueFilter| -> Vec<String> {
        s.queue(&at, &f)
            .unwrap()
            .rows
            .into_iter()
            .map(|r| r.id)
            .collect()
    };
    let want = |k: &str| -> Vec<String> { serde_json::from_value(e["queue"][k].clone()).unwrap() };
    assert_eq!(queue(QueueFilter::default()), want("no_filter"));
    assert_eq!(
        queue(QueueFilter {
            only_author: true,
            ..Default::default()
        }),
        want("only_author")
    );
    for (id, h) in e["status_history"].as_object().unwrap() {
        let got = s.inspect(&at, id).unwrap().history;
        let want: Vec<(String, String)> = serde_json::from_value(h.clone()).unwrap();
        assert_eq!(got, want, "{id}");
    }
}

/// C1: the CLI replays window commands and reports the views the window would draw.
#[test]
fn replay_applies_commands_like_the_window_and_records_refusals() {
    let (_t, s) = hl3();
    let commands: Vec<pulse::command::Command> = serde_json::from_value(json!([
        {"command": "set_revision", "arg": {"Commit": "9444f6d^"}},
        {"command": "select", "arg": "c-0012"},
        {"command": "set_revision", "arg": {"Commit": "no-such"}}
    ]))
    .unwrap();
    let out = pulse::command::replay(&s, UiState::default(), None, commands).unwrap();
    let oks: Vec<bool> = out["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["ok"] == true)
        .collect();
    assert_eq!(oks, [true, true, false]);
    assert_eq!(
        out["ui"]["revision_label"], "9444f6d^",
        "the refused command changed nothing"
    );
    assert_eq!(out["inspector"]["status"], "reported");
    assert_eq!(out["retro"]["now"]["status"], "withdrawn");
    assert_eq!(out["queue"]["total"], 8);
}

/// C2: the window runs view calls on a worker thread, so a session must cross threads.
#[test]
fn a_session_can_be_shared_with_a_worker_thread() {
    fn send_sync<T: Send + Sync + Clone + 'static>() {}
    send_sync::<Session>();
    let (_t, s) = hl3();
    let s2 = s.clone();
    let n = std::thread::spawn(move || {
        s2.queue(&RevSpec::Head, &QueueFilter::default())
            .unwrap()
            .total
    })
    .join()
    .unwrap();
    assert_eq!(n, 11);
}

/// A revision from JSON (replay, window, control channel) never reaches git as an option.
#[test]
fn a_revision_that_looks_like_an_option_is_refused() {
    let (_t, s) = hl3();
    for bad in ["--short=4", "-h", "", "HEAD\n--all", "--output=x"] {
        let e = s.resolve(&RevSpec::Commit(bad.into())).unwrap_err();
        assert!(e.to_string().contains("not a revision"), "{bad:?}: {e}");
    }
    assert!(s.resolve(&RevSpec::Commit("HEAD~1".into())).is_ok());
}

mod review_ui1_nits {
    use super::*;
    use pulse::command::{apply, Command};

    fn rec(id: &str, dir_kind: &str, status: &str, title: &str) -> String {
        format!("---\nid: {id}\nkind: {dir_kind}\nstatus: {status}\ntitle: \"{title}\"\n---\n\n## Statement\n\nx\n")
    }

    #[test]
    fn u10_a_saved_state_without_version_is_refused() {
        for bad in [json!({}), json!({"revision": "Head"})] {
            let e = UiState::from_value(Some(&bad)).unwrap_err();
            assert!(e.to_string().contains("version"), "{bad}: {e}");
        }
        let ok = json!({"version": 1});
        assert!(UiState::from_value(Some(&ok)).is_ok());
        assert!(UiState::from_value(None).is_ok());
    }

    #[test]
    fn u11_format_characters_in_a_typed_id_are_refused() {
        let (_t, s) = hl3();
        let bidi = ('\u{202A}'..='\u{202E}').chain('\u{2066}'..='\u{2069}');
        let marks = [
            '\u{00AD}', '\u{2061}', '\u{2062}', '\u{2063}', '\u{2064}', '\u{200B}', '\u{200C}',
            '\u{200D}', '\u{200E}', '\u{200F}', '\u{2060}', '\u{FEFF}',
        ];
        for c in marks.into_iter().chain(bidi) {
            let mut ui = UiState::default();
            let e = apply(&mut ui, &s, None, Command::Select(format!("Q-0001{c}"))).unwrap_err();
            assert!(e.to_string().contains("not an identifier"), "{c:?}: {e}");
            assert_eq!(ui.selected, None);
        }
    }

    #[test]
    fn u12_filter_text_is_trimmed_and_kind_names_fold_case() {
        let (_t, s) = hl3();
        let all = s.queue(&RevSpec::Head, &QueueFilter::default()).unwrap();
        let mut ui = UiState::default();
        apply(
            &mut ui,
            &s,
            None,
            Command::SetFilterText("  q-0001 ".into()),
        )
        .unwrap();
        let q = s.queue(&RevSpec::Head, &ui.filter).unwrap();
        assert_eq!(ids(&q), ["Q-0001"]);
        let f = QueueFilter {
            kinds: vec![" Questions ".into()],
            ..Default::default()
        };
        let q = s.queue(&RevSpec::Head, &f).unwrap();
        assert_eq!(q.rows.len(), 5);
        assert_eq!(q.total, all.total);
    }

    #[test]
    fn u13_u16_status_and_title_agree_between_queue_and_inspector() {
        let r = Scratch::new();
        r.commit(
            &[
                ("questions/Q-0001.md", &rec("Q-0001", "question", "Open", "T")),
                (
                    "registry/d1.toml",
                    "[[claim]]\nid = \"D1-001\"\nstatus = \"Open\"\nkind = \"question\"\nstatement = \"First line\\nSecond\"\n",
                ),
            ],
            "mixed",
        );
        let s = Session::open(r.path()).unwrap();
        let q = s.queue(&RevSpec::Head, &QueueFilter::default()).unwrap();
        assert_eq!(q.rows.len(), 2);
        for row in &q.rows {
            let i = s.inspect(&RevSpec::Head, &row.id).unwrap();
            assert_eq!(i.status.as_deref(), Some(row.status.as_str()), "{}", row.id);
            assert_eq!(i.status.as_deref(), Some("open"));
            assert_eq!(i.title.as_deref(), Some(row.title.as_str()), "{}", row.id);
        }
        let c = s.inspect(&RevSpec::Head, "D1-001").unwrap();
        assert_eq!(c.title.as_deref(), Some("First line"));
    }

    #[test]
    fn u14_next_and_prev_jump_to_the_ends_when_the_filter_hides_the_selection() {
        let (_t, s) = hl3();
        let mut ui = UiState::default();
        ui.filter.only_author = true;
        let rows = s.queue(&ui.revision, &ui.filter).unwrap().rows;
        let hidden = s
            .queue(&RevSpec::Head, &QueueFilter::default())
            .unwrap()
            .rows
            .into_iter()
            .find(|r| !rows.iter().any(|x| x.id == r.id))
            .unwrap()
            .id;
        ui.selected = Some(hidden.clone());
        apply(&mut ui, &s, None, Command::SelectNext).unwrap();
        assert_eq!(ui.selected.as_deref(), Some(rows[0].id.as_str()));
        ui.selected = Some(hidden);
        apply(&mut ui, &s, None, Command::SelectPrev).unwrap();
        assert_eq!(
            ui.selected.as_deref(),
            Some(rows.last().unwrap().id.as_str())
        );
    }

    #[test]
    fn u15_capture_at_a_tag_keeps_the_typed_label() {
        let r = Scratch::new();
        r.commit(
            &[(
                "questions/Q-0001.md",
                &rec("Q-0001", "question", "open", "T"),
            )],
            "one",
        );
        git(r.path(), &["tag", "v1"]);
        r.commit(&[("IDS.txt", "Q-0001\n")], "two");
        let s = Session::open(r.path()).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let mut store = State::open(dir.path().join("state.json")).unwrap();
        let mut ui = UiState::default();
        apply(
            &mut ui,
            &s,
            None,
            Command::SetRevision(RevSpec::Commit("v1".into())),
        )
        .unwrap();
        apply(&mut ui, &s, None, Command::Select("Q-0001".into())).unwrap();
        let eff = apply(&mut ui, &s, Some(&mut store), Command::Capture).unwrap();
        let snap = eff.captured.unwrap();
        assert_eq!(snap["requested_label"], "v1");
        assert_eq!(snap["commit"].as_str().unwrap().len(), 40);
        // saved in the file, and an old file without the field still reads
        let again = State::open(dir.path().join("state.json")).unwrap();
        let id = snap["id"].as_str().unwrap();
        assert_eq!(
            again.reopen(s.git(), id).unwrap()["selection"]["requested_label"],
            "v1"
        );
        // HEAD has no label
        let mut ui2 = UiState::default();
        apply(&mut ui2, &s, None, Command::Select("Q-0001".into())).unwrap();
        let snap2 = apply(&mut ui2, &s, Some(&mut store), Command::Capture)
            .unwrap()
            .captured
            .unwrap();
        assert!(snap2.get("requested_label").is_none_or(|v| v.is_null()));
    }
}

/// REVIEW-UI1 U9: a repository with no commit says so, not "unknown revision HEAD".
#[test]
fn u9_an_empty_repository_says_it_has_no_commits() {
    let d = tempfile::tempdir().unwrap();
    let out = std::process::Command::new("git")
        .args(["init", "--quiet"])
        .arg(d.path())
        .output()
        .unwrap();
    assert!(out.status.success());
    let e = pulse::view::Session::open(d.path())
        .err()
        .unwrap()
        .to_string();
    assert_eq!(e, "repository has no commits");
}

/// REVIEW-IT3 S9: F5 (`Session::refresh`) sees an object changed by `git replace`. The old reader
/// and the analysis cache keyed by commit id kept showing the replaced content until a restart.
#[test]
fn s9_refresh_sees_a_replaced_commit() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    let a = r.commit(&[(p, &claim("C-0001", "assumed", "S0"))], "a");
    // A commit with other content, then back to `a` so HEAD stays at `a`.
    let b = r.commit(&[(p, &claim("C-0001", "withdrawn", "S1"))], "b");
    git(r.path(), &["reset", "--quiet", "--hard", &a]);
    let mut s = Session::open(r.path()).unwrap();
    let before = s.inspect(&RevSpec::Head, "C-0001").unwrap();
    assert_eq!(before.status.as_deref(), Some("assumed"));
    git(r.path(), &["replace", &a, &b]);
    s.refresh().unwrap();
    let after = s.inspect(&RevSpec::Head, "C-0001").unwrap();
    assert_eq!(
        after.status.as_deref(),
        Some("withdrawn"),
        "refresh reads the replacement"
    );
}

/// The Explorer tree (`Session::outline`, docs/SHELL.md S3). The half-life-3 counts were taken
/// outside the core, from its git objects at HEAD: the files directly under each kind directory
/// named `<ID>.md` with a front matter `id` equal to the name (the README files are not records),
/// and the `[[claim]]` tables of `registry/*.toml`, of which the bundle has no file. The 98 equal
/// the 98 identifiers of its `IDS.txt`.
mod outline {
    use super::*;

    const HL3: [(&str, usize); 6] = [
        ("questions", 10),
        ("tasks", 8),
        ("decisions", 10),
        ("claims", 33),
        ("sources", 30),
        ("iterations", 7),
    ];

    fn rec(id: &str, status: &str, title: &str) -> String {
        format!("---\nid: {id}\nstatus: {status}\ntitle: \"{title}\"\n---\n\n## Statement\n\nx\n")
    }

    #[test]
    fn half_life_3_lists_every_record_in_its_kind_group() {
        let (_t, s) = hl3();
        let o = s.outline(&RevSpec::Head).unwrap();
        assert_eq!(o.total, 98);
        let got: Vec<(&str, usize)> = o
            .groups
            .iter()
            .map(|g| (g.kind.as_str(), g.items.len()))
            .collect();
        assert_eq!(got, HL3);
        assert_eq!(o.commit, &s.head()[..7]);
    }

    #[test]
    fn items_are_sorted_by_id_inside_each_group() {
        let (_t, s) = hl3();
        let o = s.outline(&RevSpec::Head).unwrap();
        for g in &o.groups {
            assert!(
                g.items.windows(2).all(|w| w[0].id <= w[1].id),
                "{} is not sorted",
                g.kind
            );
        }
    }

    #[test]
    fn every_item_has_the_kind_status_and_title_the_inspector_gives() {
        let (_t, s) = hl3();
        let o = s.outline(&RevSpec::Head).unwrap();
        for g in &o.groups {
            for item in &g.items {
                let i = s.inspect(&RevSpec::Head, &item.id).unwrap();
                assert_eq!(i.kind.as_deref(), Some(g.kind.as_str()), "{}", item.id);
                assert_eq!(i.status, item.status, "{}", item.id);
                assert_eq!(i.title.as_deref(), Some(item.title.as_str()), "{}", item.id);
            }
        }
        let c = o
            .groups
            .iter()
            .find(|g| g.kind == "claims")
            .unwrap()
            .items
            .iter()
            .find(|i| i.id == "C-0013")
            .unwrap();
        assert!(!c.title.is_empty());
    }

    #[test]
    fn groups_follow_the_documented_order_with_registry_claims_after_claims() {
        let r = Scratch::new();
        r.commit(
            &[
                ("sources/S-0001.md", "---\nid: S-0001\n---\n\n## Statement\n\nA source line\n"),
                ("iterations/I-0001.md", &rec("I-0001", "done", "Iteration")),
                ("claims/C-0002.md", &rec("C-0002", "assumed", "Second claim")),
                ("claims/C-0001.md", &rec("C-0001", "Assumed", "First claim")),
                ("decisions/X-0001.md", &rec("X-0001", "accepted", "Decision")),
                ("tasks/T-0001.md", &rec("T-0001", "open", "Task")),
                ("questions/Q-0002.md", &rec("Q-0002", "open", "Second question")),
                ("questions/Q-0001.md", &rec("Q-0001", "open", "First question")),
                (
                    "registry/d1.toml",
                    "[[claim]]\nid = \"D1-002\"\nstatus = \"Open\"\nkind = \"question\"\nstatement = \"Second\"\n\n[[claim]]\nid = \"D1-001\"\nstatus = \"answered\"\nkind = \"question\"\nstatement = \"First line\\nMore\"\n",
                ),
            ],
            "all kinds",
        );
        let s = Session::open(r.path()).unwrap();
        let o = s.outline(&RevSpec::Head).unwrap();
        let got: Vec<(&str, Vec<&str>)> = o
            .groups
            .iter()
            .map(|g| {
                (
                    g.kind.as_str(),
                    g.items.iter().map(|i| i.id.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![
                ("questions", vec!["Q-0001", "Q-0002"]),
                ("tasks", vec!["T-0001"]),
                ("decisions", vec!["X-0001"]),
                ("claims", vec!["C-0001", "C-0002"]),
                ("registry claim", vec!["D1-001", "D1-002"]),
                ("sources", vec!["S-0001"]),
                ("iterations", vec!["I-0001"]),
            ]
        );
        assert_eq!(o.total, 10);
        // a record without a title field is titled by the first line of its statement; without a
        // status field it has none
        let src = &o.groups[5].items[0];
        assert_eq!(src.title, "A source line");
        assert_eq!(src.status, None);
        // statuses are lower-case in every group
        assert_eq!(o.groups[3].items[0].status.as_deref(), Some("assumed"));
        assert_eq!(o.groups[4].items[0].status.as_deref(), Some("answered"));
        assert_eq!(o.groups[4].items[1].status.as_deref(), Some("open"));
    }

    #[test]
    fn a_registry_claim_is_titled_as_the_inspector_titles_it() {
        let r = Scratch::new();
        r.commit(
            &[(
                "registry/d1.toml",
                "[[claim]]\nid = \"D1-001\"\nstatus = \"Open\"\nkind = \"question\"\nstatement = \"  First line  \\nSecond\"\n",
            )],
            "claim",
        );
        let s = Session::open(r.path()).unwrap();
        let o = s.outline(&RevSpec::Head).unwrap();
        let item = &o.groups[0].items[0];
        assert_eq!(o.groups[0].kind, "registry claim");
        assert_eq!(item.title, "First line");
        assert_eq!(item.status.as_deref(), Some("open"));
        let i = s.inspect(&RevSpec::Head, "D1-001").unwrap();
        assert_eq!(i.title.as_deref(), Some(item.title.as_str()));
        assert_eq!(i.status, item.status);
    }

    #[test]
    fn an_absent_revision_is_an_error_not_an_empty_outline() {
        let (_t, s) = hl3();
        assert!(s
            .outline(&RevSpec::Commit("no-such-revision".into()))
            .is_err());
        // the first commit exists and holds 8 records (counted from its git objects, as the note
        // above says): an outline, not an error
        let first = s
            .git()
            .lines_pub(&["rev-list", "--max-parents=0", "HEAD"])
            .unwrap()
            .remove(0);
        let old = s.outline(&RevSpec::Commit(first)).unwrap();
        assert_eq!(old.total, 8);
        let got: Vec<(&str, usize)> = old
            .groups
            .iter()
            .map(|g| (g.kind.as_str(), g.items.len()))
            .collect();
        assert_eq!(
            got,
            [
                ("questions", 2),
                ("tasks", 1),
                ("decisions", 1),
                ("claims", 2),
                ("sources", 1),
                ("iterations", 1),
            ]
        );
    }
}

/// The relation graph of a centre record (`Session::graph`, the "Relation graph" document).
/// The expected neighbours of C-0013 are written here and were derived outside pulse: a Python
/// script (`-I`, no pulse code) read the front matter of the six record directories of a clone of
/// `fixtures/real/half-life-3.bundle` at HEAD, kept the ten declared fields and bounded ids, and
/// searched breadth first in both directions from C-0013 to two hops.
mod graph_view {
    use super::*;
    use pulse::record;
    use pulse::relations;

    /// C-0013 names these in its `sources` field, and no record names C-0013 in a declared field.
    const C0013_ONE_HOP: [&str; 4] = ["S-0001", "S-0003", "S-0006", "S-0007"];
    /// Reached through those sources: C-0006 names S-0001 and S-0003, C-0014 and C-0016 name S-0001.
    /// I-0002 names C-0013 in its prose only, so it is no neighbour at any hop.
    const C0013_TWO_HOPS: [&str; 3] = ["C-0006", "C-0014", "C-0016"];

    fn ids_at(g: &GraphView, depth: usize) -> Vec<String> {
        let mut v: Vec<String> = g
            .nodes
            .iter()
            .filter(|n| n.depth == depth)
            .map(|n| n.id.clone())
            .collect();
        v.sort();
        v
    }

    fn edge_triples(g: &GraphView) -> Vec<(&str, &str, &str)> {
        g.edges
            .iter()
            .map(|e| (e.from.as_str(), e.field.as_str(), e.to.as_str()))
            .collect()
    }

    #[test]
    fn one_hop_of_c_0013_is_the_declared_neighbour_set() {
        let (_t, s) = hl3();
        let g = s.graph(&RevSpec::Head, "C-0013", 1).unwrap();
        assert_eq!(
            (g.center.as_str(), g.hops, g.truncated),
            ("C-0013", 1, false)
        );
        assert_eq!(g.commit, &s.head()[..7]);
        assert_eq!(ids_at(&g, 1), C0013_ONE_HOP);
        assert_eq!(g.nodes.len(), 5);
        assert_eq!(
            edge_triples(&g),
            [
                ("C-0013", "sources", "S-0001"),
                ("C-0013", "sources", "S-0003"),
                ("C-0013", "sources", "S-0006"),
                ("C-0013", "sources", "S-0007"),
            ]
        );
        // every node says what the Inspector says of the same id
        for n in &g.nodes {
            let i = s.inspect(&RevSpec::Head, &n.id).unwrap();
            assert_eq!(
                n.present,
                i.presence == Presence::Present,
                "{} presence",
                n.id
            );
            if n.present {
                assert_eq!(Some(&n.kind), i.kind.as_ref(), "{} kind", n.id);
                assert_eq!(n.status, i.status, "{} status", n.id);
                assert_eq!(n.title, i.title.unwrap_or_default(), "{} title", n.id);
            } else {
                assert_eq!(n.kind, "absent", "{}", n.id);
            }
        }
    }

    #[test]
    fn two_hops_is_a_superset_of_one_hop_and_adds_the_second_ring() {
        let (_t, s) = hl3();
        let one = s.graph(&RevSpec::Head, "C-0013", 1).unwrap();
        let two = s.graph(&RevSpec::Head, "C-0013", 2).unwrap();
        assert_eq!(two.hops, 2);
        assert_eq!(ids_at(&two, 1), C0013_ONE_HOP);
        assert_eq!(ids_at(&two, 2), C0013_TWO_HOPS);
        assert_eq!(two.nodes.len(), 8);
        assert_eq!(two.edges.len(), 8);
        for n in &one.nodes {
            assert!(
                two.nodes.contains(n),
                "{} is in one hop but not in two",
                n.id
            );
        }
        for e in &one.edges {
            assert!(two.edges.contains(e), "{} {} {}", e.from, e.field, e.to);
        }
        // the radius is clamped to 1..=3
        assert_eq!(s.graph(&RevSpec::Head, "C-0013", 0).unwrap().hops, 1);
        let three = s.graph(&RevSpec::Head, "C-0013", 9).unwrap();
        assert_eq!(three.hops, 3);
        for n in &two.nodes {
            assert!(
                three.nodes.contains(n),
                "{} is in two hops but not in three",
                n.id
            );
        }
    }

    #[test]
    fn the_centre_is_first_at_depth_zero_and_the_rest_follow_by_depth_then_id() {
        let (_t, s) = hl3();
        let g = s.graph(&RevSpec::Head, "C-0013", 2).unwrap();
        assert_eq!((g.nodes[0].id.as_str(), g.nodes[0].depth), ("C-0013", 0));
        assert_eq!(g.nodes.iter().filter(|n| n.depth == 0).count(), 1);
        for w in g.nodes.windows(2) {
            assert!(
                (w[0].depth, &w[0].id) <= (w[1].depth, &w[1].id),
                "{} before {}",
                w[0].id,
                w[1].id
            );
        }
    }

    #[test]
    fn only_declared_edges_are_drawn_and_a_prose_citer_is_no_neighbour() {
        let (_t, s) = hl3();
        let snap = record::load(s.git(), s.head()).unwrap();
        // I-0002 names C-0013 in its prose: a citation, not a declared field
        let cited = relations::cites(&snap);
        assert!(cited["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e[0] == "I-0002" && e[2] == "C-0013"));
        let g = s.graph(&RevSpec::Head, "C-0013", 3).unwrap();
        assert!(g.nodes.iter().all(|n| n.id != "I-0002"));
        assert!(g.edges.iter().all(
            |e| e.field != "mentions" && relations::DECLARED_FIELDS.contains(&e.field.as_str())
        ));
    }

    #[test]
    fn an_unknown_centre_or_a_missing_revision_is_an_error() {
        let (_t, s) = hl3();
        let e = s.graph(&RevSpec::Head, "C-9999", 1).unwrap_err();
        assert!(
            e.0.contains("C-9999") && e.0.contains(&s.head()[..7]),
            "{}",
            e.0
        );
        assert!(s
            .graph(&RevSpec::Commit("no-such-revision".into()), "C-0013", 1)
            .is_err());
    }

    #[test]
    fn a_claim_cited_by_seventy_sources_is_cut_to_the_sixty_nearest() {
        let r = Scratch::new();
        let mut files: Vec<(String, String)> = vec![(
            "claims/C-0001.md".into(),
            claim("C-0001", "reported", "One claim."),
        )];
        for i in 1..=70 {
            files.push((
                format!("sources/S-{i:04}.md"),
                format!("---\nid: S-{i:04}\nstatus: read\nneeds: C-0001\n---\n\n## Statement\n\nA source.\n"),
            ));
        }
        // a question two hops out: its id sorts before the sources, but its depth is 2
        files.push((
            "questions/Q-0001.md".into(),
            "---\nid: Q-0001\nstatus: open\nneeds: S-0070\n---\n\n## Statement\n\nA question.\n"
                .into(),
        ));
        let refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_str()))
            .collect();
        r.commit(&refs, "one claim, seventy sources");
        let s = Session::open(r.path()).unwrap();
        let kept: Vec<String> = (1..=59).map(|i| format!("S-{i:04}")).collect();
        for hops in [1, 2] {
            let g = s.graph(&RevSpec::Head, "C-0001", hops).unwrap();
            assert!(g.truncated, "{hops} hops");
            assert_eq!(g.nodes.len(), 60, "{hops} hops");
            assert_eq!(g.nodes[0].kind, "claims");
            assert_eq!((g.nodes[0].id.as_str(), g.nodes[0].depth), ("C-0001", 0));
            assert_eq!(ids_at(&g, 1), kept, "{hops} hops");
            assert!(
                ids_at(&g, 2).is_empty(),
                "{hops} hops: Q-0001 is farther than the cap"
            );
            assert_eq!(g.edges.len(), 59, "{hops} hops");
            assert!(g
                .edges
                .iter()
                .all(|e| e.field == "needs" && e.to == "C-0001"));
        }
    }

    #[test]
    fn a_dangling_id_is_an_absent_node_and_a_registry_claim_is_titled_as_the_inspector_titles_it() {
        let r = Scratch::new();
        r.commit(
            &[
                (
                    "claims/C-0001.md",
                    "---\nid: C-0001\nstatus: reported\nsources: [S-0001, Z-9999]\n---\n\n## Statement\n\nOne.\n",
                ),
                (
                    "sources/S-0001.md",
                    "---\nid: S-0001\nstatus: read\nneeds: C-0001\n---\n\n## Statement\n\nA source.\n",
                ),
                (
                    "registry/d1.toml",
                    "[[claim]]\nid = \"D1-001\"\nstatus = \"Open\"\nkind = \"question\"\nstatement = \"  First line  \\nSecond\"\n",
                ),
            ],
            "a dangling id and a registry claim",
        );
        let s = Session::open(r.path()).unwrap();
        let g = s.graph(&RevSpec::Head, "C-0001", 1).unwrap();
        let z = g.nodes.iter().find(|n| n.id == "Z-9999").unwrap();
        assert_eq!(
            (
                z.kind.as_str(),
                z.present,
                z.depth,
                z.title.as_str(),
                z.status.clone()
            ),
            ("absent", false, 1, "", None)
        );
        assert_eq!(
            edge_triples(&g),
            [
                ("C-0001", "sources", "S-0001"),
                ("C-0001", "sources", "Z-9999"),
                ("S-0001", "needs", "C-0001"),
            ]
        );
        // a registry claim as the centre: the first line of its statement, a lower-case status
        let d = s.graph(&RevSpec::Head, "D1-001", 2).unwrap();
        assert_eq!(d.nodes.len(), 1);
        let n = &d.nodes[0];
        assert_eq!(
            (n.id.as_str(), n.kind.as_str(), n.present, n.depth),
            ("D1-001", "registry claim", true, 0)
        );
        assert_eq!(
            (n.title.as_str(), n.status.as_deref()),
            ("First line", Some("open"))
        );
        let i = s.inspect(&RevSpec::Head, "D1-001").unwrap();
        assert_eq!(Some(n.title.clone()), i.title);
    }

    #[test]
    fn a_markdown_link_is_a_mention_and_draws_no_edge() {
        let r = Scratch::new();
        r.commit(
            &[
                (
                    "claims/C-0001.md",
                    claim(
                        "C-0001",
                        "reported",
                        "The claim reads [the source](S-0001.md).",
                    )
                    .as_str(),
                ),
                (
                    "sources/S-0001.md",
                    "---\nid: S-0001\nstatus: read\n---\n\n## Statement\n\nA source.\n",
                ),
            ],
            "a link, no declared field",
        );
        let s = Session::open(r.path()).unwrap();
        // the link is a mention in the relation graph, so the filter is what keeps it out
        let snap = record::load(s.git(), s.head()).unwrap();
        assert_eq!(relations::graph(&snap)["mentions_only_count"], 1);
        let g = s.graph(&RevSpec::Head, "C-0001", 2).unwrap();
        assert_eq!(g.nodes.len(), 1);
        assert!(g.edges.is_empty());
    }
}

/// SH3-5, SH3-7 and SH3-10: the per-commit cache, the numbers of the graph header, one predicate.
mod graph_cache {
    use super::*;

    const SRC: &str =
        "---\nid: S-0001\nstatus: read\nneeds: C-0001\n---\n\n## Statement\n\nA source.\n";
    const REG: &str = "[[claim]]\nid = \"D1-001\"\nstatus = \"Open\"\nkind = \"question\"\nstatement = \"First\"\n";

    /// One claim naming an absent id and a source, plus a registry file.
    fn with_registry() -> (Scratch, Session) {
        let r = Scratch::new();
        r.commit(
            &[
                (
                    "claims/C-0001.md",
                    "---\nid: C-0001\nstatus: reported\nsources: [S-0001, Z-9999]\n---\n\n## Statement\n\nOne.\n",
                ),
                ("sources/S-0001.md", SRC),
                ("registry/d1.toml", REG),
            ],
            "a dangling id and a registry claim",
        );
        let s = Session::open(r.path()).unwrap();
        (r, s)
    }

    fn row(needs: &[&str]) -> QueueRow {
        QueueRow {
            id: "Q-1".into(),
            kind: "questions".into(),
            status: "open".into(),
            title: String::new(),
            needs: needs.iter().map(|n| n.to_string()).collect(),
            waiting_on: vec![],
            ready: false,
            source: "records".into(),
        }
    }

    #[test]
    fn needs_author_ignores_letter_case_and_other_needs() {
        assert!(row(&["author"]).needs_author());
        assert!(row(&["AUTHOR"]).needs_author());
        assert!(row(&["agent", "Author"]).needs_author());
        assert!(!row(&[]).needs_author());
        assert!(!row(&["agent", "authors"]).needs_author());
    }

    /// SH3-10, the third copy: the inbox's `needs_author` count (the CLI's `pulse inbox` and
    /// `pulse workspace --inbox`) follows the same rule as the queue, so `Author` counts too.
    #[test]
    fn the_inbox_author_count_ignores_letter_case_like_the_queue() {
        let q = |id: &str, needs: &str| {
            format!("---\nid: {id}\nstatus: open\nneeds: [{needs}]\n---\n\n## Statement\n\nA question.\n")
        };
        let r = Scratch::new();
        r.commit(
            &[
                ("questions/Q-0001.md", &q("Q-0001", "author")),
                ("questions/Q-0002.md", &q("Q-0002", "Author")),
                ("questions/Q-0003.md", &q("Q-0003", "agent")),
            ],
            "three needs",
        );
        let got = pulse::inbox::inbox(&pulse::git::Git::open(r.path()).unwrap(), "HEAD").unwrap();
        assert_eq!(got["needs_author"], 2);
        let s = Session::open(r.path()).unwrap();
        let f = QueueFilter {
            only_author: true,
            ..QueueFilter::default()
        };
        assert_eq!(s.queue(&RevSpec::Head, &f).unwrap().rows.len(), 2);
    }

    #[test]
    fn the_queue_filter_and_order_use_the_same_predicate() {
        let (_t, s) = hl3();
        let f = QueueFilter {
            only_author: true,
            ..QueueFilter::default()
        };
        let q = s.queue(&RevSpec::Head, &f).unwrap();
        assert!(!q.rows.is_empty());
        assert!(q.rows.iter().all(QueueRow::needs_author));
        let all = s.queue(&RevSpec::Head, &QueueFilter::default()).unwrap();
        let first_not = all.rows.iter().position(|r| !r.needs_author());
        assert!(
            all.rows[first_not.unwrap_or(all.rows.len())..]
                .iter()
                .all(|r| !r.needs_author()),
            "the rows that need the author come first"
        );
    }

    #[test]
    fn a_cold_and_a_warm_cache_give_the_same_answers() {
        let (_r, s) = with_registry();
        let cold_graph = s.graph(&RevSpec::Head, "C-0001", 2).unwrap();
        let cold_claim = s.inspect(&RevSpec::Head, "D1-001").unwrap();
        let cold_outline = s.outline(&RevSpec::Head).unwrap();
        assert_eq!(s.graph(&RevSpec::Head, "C-0001", 2).unwrap(), cold_graph);
        assert_eq!(s.inspect(&RevSpec::Head, "D1-001").unwrap(), cold_claim);
        assert_eq!(s.outline(&RevSpec::Head).unwrap(), cold_outline);
        // a session that never saw the commit agrees
        let other = Session::open(s.path()).unwrap();
        assert_eq!(
            other.graph(&RevSpec::Head, "C-0001", 2).unwrap(),
            cold_graph
        );
        assert_eq!(other.inspect(&RevSpec::Head, "D1-001").unwrap(), cold_claim);
        let (_t, h) = hl3();
        let first = h.graph(&RevSpec::Head, "C-0013", 3).unwrap();
        assert_eq!(h.graph(&RevSpec::Head, "C-0013", 3).unwrap(), first);
    }

    #[test]
    fn the_registry_is_read_once_per_commit_however_many_requests_need_it() {
        let (_r, s) = with_registry();
        assert_eq!(s.registry_reads(), 0);
        for _ in 0..3 {
            s.graph(&RevSpec::Head, "C-0001", 2).unwrap();
        }
        assert_eq!(
            s.registry_reads(),
            1,
            "the graph of an absent id read it once"
        );
        s.inspect(&RevSpec::Head, "D1-001").unwrap();
        s.inspect(&RevSpec::Head, "D1-001").unwrap();
        s.outline(&RevSpec::Head).unwrap();
        assert_eq!(s.registry_reads(), 1, "inspect and outline share the read");
        // a clone, as the window's worker holds, shares the cache
        let c = s.clone();
        c.graph(&RevSpec::Head, "C-0001", 1).unwrap();
        assert_eq!(c.registry_reads(), 1);
    }

    #[test]
    fn a_graph_without_a_registry_node_does_not_read_the_registry() {
        let (_t, s) = hl3();
        s.graph(&RevSpec::Head, "C-0013", 2).unwrap();
        assert_eq!(s.registry_reads(), 0);
    }

    #[test]
    fn the_cache_keeps_the_most_recently_used_commits_only() {
        let r = Scratch::new();
        let mut commits = vec![];
        for i in 0..ANALYSIS_CACHE_MAX + 3 {
            commits.push(r.commit(
                &[(
                    "claims/C-0001.md",
                    &claim("C-0001", "assumed", &format!("S{i}")),
                )],
                &format!("c{i}"),
            ));
        }
        let s = Session::open(r.path()).unwrap();
        for c in &commits {
            s.inspect(&RevSpec::Commit(c.clone()), "C-0001").unwrap();
            assert!(s.cached_commits() <= ANALYSIS_CACHE_MAX);
        }
        assert_eq!(s.cached_commits(), ANALYSIS_CACHE_MAX);
        // an evicted commit still answers (it is read again), and the answer is the same
        let old = s
            .inspect(&RevSpec::Commit(commits[0].clone()), "C-0001")
            .unwrap();
        assert_eq!(old.status.as_deref(), Some("assumed"));
        assert_eq!(s.cached_commits(), ANALYSIS_CACHE_MAX);
    }

    /// REVIEW-DEBT1 finding 1: the order of eviction is pinned. A commit asked again moves to the
    /// back, so the next commit pushes out the least recently used one, not the oldest; a FIFO
    /// cache reads c0's registry again and fails here.
    #[test]
    fn eviction_takes_the_least_recently_used_commit_not_the_oldest() {
        let r = Scratch::new();
        let mut c = vec![];
        for i in 0..=ANALYSIS_CACHE_MAX {
            c.push(r.commit(
                &[
                    (
                        "claims/C-0001.md",
                        &format!("---\nid: C-0001\nstatus: reported\nsources: [Z-9999]\n---\n\n## Statement\n\nVersion {i}.\n"),
                    ),
                    ("registry/d1.toml", REG),
                ],
                &format!("c{i}"),
            ));
        }
        let s = Session::open(r.path()).unwrap();
        // The graph of C-0001 names an absent id, so each new commit reads its registry once.
        let graph = |i: usize| {
            s.graph(&RevSpec::Commit(c[i].clone()), "C-0001", 1)
                .unwrap()
        };
        for i in 0..ANALYSIS_CACHE_MAX {
            graph(i);
        }
        assert_eq!(s.registry_reads(), ANALYSIS_CACHE_MAX);
        graph(0); // c0 is used again: a hit, and now the most recently used
        assert_eq!(s.registry_reads(), ANALYSIS_CACHE_MAX);
        graph(ANALYSIS_CACHE_MAX); // one commit too many: c1 leaves, not c0
        assert_eq!(s.registry_reads(), ANALYSIS_CACHE_MAX + 1);
        graph(0);
        assert_eq!(s.registry_reads(), ANALYSIS_CACHE_MAX + 1, "c0 stayed");
        graph(1);
        assert_eq!(s.registry_reads(), ANALYSIS_CACHE_MAX + 2, "c1 had left");
        assert_eq!(s.cached_commits(), ANALYSIS_CACHE_MAX);
    }

    /// REVIEW-DEBT1 finding 3: a registry that lists one id twice. The Inspector and the graph
    /// take the first claim, as `inspect` did with `find` before the cache, cold and warm.
    #[test]
    fn a_duplicated_registry_id_shows_its_first_claim_cold_and_warm() {
        let r = Scratch::new();
        let reg = "[[claim]]\nid = \"R-0001\"\nstatus = \"Open\"\nkind = \"question\"\nstatement = \"First\"\n\n[[claim]]\nid = \"R-0001\"\nstatus = \"Closed\"\nkind = \"question\"\nstatement = \"Second\"\n";
        r.commit(
            &[
                (
                    "claims/C-0001.md",
                    "---\nid: C-0001\nstatus: reported\nsources: [R-0001]\n---\n\n## Statement\n\nOne.\n",
                ),
                ("registry/d1.toml", reg),
            ],
            "one registry id twice",
        );
        for warm in [false, true] {
            let s = Session::open(r.path()).unwrap();
            if warm {
                s.outline(&RevSpec::Head).unwrap();
            }
            let i = s.inspect(&RevSpec::Head, "R-0001").unwrap();
            assert_eq!(i.statement.as_deref(), Some("First"), "warm: {warm}");
            let g = s.graph(&RevSpec::Head, "C-0001", 1).unwrap();
            let n = g.nodes.iter().find(|n| n.id == "R-0001").unwrap();
            assert!(n.present, "warm: {warm}");
            assert_eq!(n.status.as_deref(), Some("open"), "warm: {warm}");
        }
    }

    #[test]
    fn a_commit_asked_again_stays_while_older_ones_leave() {
        let (_r, s) = with_registry();
        let head = RevSpec::Head;
        s.graph(&head, "C-0001", 1).unwrap();
        let reads = s.registry_reads();
        // fill the cache with other commits of a second repository is not possible, so reuse HEAD
        // many times: the one entry stays and the registry is not read again
        for _ in 0..(ANALYSIS_CACHE_MAX * 2) {
            s.graph(&head, "C-0001", 1).unwrap();
        }
        assert_eq!((s.cached_commits(), s.registry_reads()), (1, reads));
    }

    #[test]
    fn refresh_drops_the_cache() {
        let (_r, mut s) = with_registry();
        s.graph(&RevSpec::Head, "C-0001", 2).unwrap();
        assert_eq!(s.cached_commits(), 1);
        s.refresh().unwrap();
        assert_eq!(s.cached_commits(), 0);
        s.graph(&RevSpec::Head, "C-0001", 2).unwrap();
        assert_eq!(
            s.registry_reads(),
            2,
            "the registry is read again after a refresh"
        );
    }

    #[test]
    fn the_graph_carries_its_limit_and_counts_present_records_only() {
        let (_r, s) = with_registry();
        let g = s.graph(&RevSpec::Head, "C-0001", 1).unwrap();
        // C-0001, S-0001 and the absent Z-9999
        assert_eq!(g.nodes.len(), 3);
        assert_eq!((g.limit, g.records), (60, 2));
        assert!(!g.truncated);
        // a registry claim is a record
        let d = s.graph(&RevSpec::Head, "D1-001", 1).unwrap();
        assert_eq!((d.nodes.len(), d.records), (1, 1));
    }

    #[test]
    fn a_truncated_graph_reports_the_limit_and_the_records_it_shows() {
        let r = Scratch::new();
        let mut files: Vec<(String, String)> = vec![(
            "claims/C-0001.md".into(),
            claim("C-0001", "reported", "One claim."),
        )];
        for i in 1..=70 {
            files.push((
                format!("sources/S-{i:04}.md"),
                format!("---\nid: S-{i:04}\nstatus: read\nneeds: C-0001\n---\n\n## Statement\n\nA source.\n"),
            ));
        }
        let refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_str()))
            .collect();
        r.commit(&refs, "seventy sources");
        let s = Session::open(r.path()).unwrap();
        let g = s.graph(&RevSpec::Head, "C-0001", 1).unwrap();
        assert!(g.truncated);
        assert_eq!((g.nodes.len(), g.limit, g.records), (60, 60, 60));
    }

    #[test]
    fn an_older_graph_answer_without_the_new_fields_still_reads() {
        let (_r, s) = with_registry();
        let g = s.graph(&RevSpec::Head, "C-0001", 1).unwrap();
        let mut v = serde_json::to_value(&g).unwrap();
        v.as_object_mut().unwrap().remove("limit");
        v.as_object_mut().unwrap().remove("records");
        let old: GraphView = serde_json::from_value(v).unwrap();
        assert_eq!((old.limit, old.records, old.nodes), (0, 0, g.nodes));
    }
}
