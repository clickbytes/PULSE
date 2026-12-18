//! Tests for the three core test gaps in docs/OPEN-ITEMS.md: an octopus merge (IT2-OCT-TG), a tag on
//! a merge commit (UI1-U-TG) and `dependants` on a graph with several paths (IT5-DEP-TG). Each test
//! names the finding it closes. Only public API is used.
mod support;
use pulse::command::{apply, Command};
use pulse::git::Git;
use pulse::view::{RevKind, RevSpec, Session, UiState};
use pulse::{evidence, retro, since, timeline};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use support::*;

/// IT2-OCT-TG (docs/REVIEW-IT2.md, section 3, "Octopus merge"): a merge with three parents whose
/// resolved status differs from all of them. REVIEW-IT2 checked this by hand with
/// `git commit-tree -p b1 -p b2 -p b3`; the expected values below are that result. The merge is
/// listed once in the status history (after the parent values), its statement edit stays with the
/// parent that changed the statement, and `since` counts it once.
#[test]
fn it2_oct_tg_octopus_merge_is_listed_once_by_the_history_walks_and_since() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    let a = r.commit(
        &[(p, &claim("C-0001", "assumed", "S0")), ("a.txt", "0")],
        "base",
    );
    git(r.path(), &["checkout", "--quiet", "-b", "b1"]);
    let b1 = r.commit(
        &[(p, &claim("C-0001", "reported", "S0")), ("b1.txt", "1")],
        "b1: status",
    );
    git(r.path(), &["checkout", "--quiet", "main"]);
    git(r.path(), &["checkout", "--quiet", "-b", "b2"]);
    let b2 = r.commit(
        &[(p, &claim("C-0001", "assumed", "S2")), ("b2.txt", "2")],
        "b2: statement",
    );
    git(r.path(), &["checkout", "--quiet", "main"]);
    git(r.path(), &["checkout", "--quiet", "-b", "b3"]);
    let b3 = r.commit(&[("b3.txt", "3")], "b3: unrelated");
    git(r.path(), &["checkout", "--quiet", "main"]);

    // The resolved tree: status withdrawn (differs from all three parents), statement as in b2.
    std::fs::write(r.path().join(p), claim("C-0001", "withdrawn", "S2")).unwrap();
    std::fs::write(r.path().join("a.txt"), "resolved").unwrap();
    std::fs::write(r.path().join("b2.txt"), "2").unwrap();
    std::fs::write(r.path().join("b3.txt"), "3").unwrap();
    git(r.path(), &["add", "-A"]);
    let tree = git(r.path(), &["write-tree"]);
    let m = git(
        r.path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            b1.as_str(),
            "-p",
            b2.as_str(),
            "-p",
            b3.as_str(),
            "-m",
            "octopus",
        ],
    );
    git(r.path(), &["update-ref", "refs/heads/main", m.as_str()]);

    let g = r.git();
    // Status history: the base, the b1 change, then the merge's resolved value, each once.
    let h = timeline::status_history(&g, "HEAD", p).unwrap();
    let got: Vec<(String, String)> = h
        .iter()
        .map(|e| {
            (
                e["commit"].as_str().unwrap().to_string(),
                e["status"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            (Git::short(&a), "assumed".to_string()),
            (Git::short(&b1), "reported".to_string()),
            (Git::short(&m), "withdrawn".to_string()),
        ],
        "{h:?}"
    );

    // Statement edits: b2 changed the statement; the merge keeps b2's text, so it is not an edit.
    let tags = g.tags().unwrap();
    let edits = timeline::statement_edits(&g, "HEAD", &tags, p).unwrap();
    assert_eq!(edits.len(), 1, "{edits:?}");
    assert_eq!(edits[0]["commit"], Git::short(&b2));
    assert_eq!(edits[0]["class"], "unreleased");

    let all = timeline::all_statement_edits(&g, "HEAD").unwrap();
    assert_eq!(all["unreleased"], 1, "{all}");
    assert_eq!(all["edits"].as_array().unwrap().len(), 1, "{all}");

    // since: one status change (assumed to withdrawn), one statement edit, and the merge is one of
    // the four commits after the base (b1, b2, b3, merge).
    let s = since::changes(&g, &a, &m).unwrap();
    assert_eq!(s["from_is_ancestor_of_to"], true, "{s}");
    assert_eq!(s["commits"], 4, "{s}");
    assert_eq!(
        s["status_changes"],
        serde_json::json!([{"record": "C-0001", "from": "assumed", "to": "withdrawn"}]),
        "{s}"
    );
    assert_eq!(
        s["statement_edits"],
        serde_json::json!([{"record": "C-0001", "class": "unreleased"}]),
        "{s}"
    );
}

/// UI1-U-TG (docs/REVIEW-UI1.md, "Tags"): a lightweight and an annotated tag on a merge commit are
/// listed by `Session::revisions` with the merge's full id, and `SetRevision` to either tag resolves
/// to that merge commit. HEAD moves on after the tags, so the tags must not depend on HEAD.
#[test]
fn ui1_u_tg_tags_on_a_merge_commit_are_listed_and_set_revision_resolves_to_it() {
    let r = Scratch::new();
    r.commit(
        &[
            ("claims/C-0001.md", &claim("C-0001", "reported", "S0")),
            ("IDS.txt", "C-0001\n"),
            ("a.txt", "0"),
        ],
        "base",
    );
    git(r.path(), &["checkout", "--quiet", "-b", "side"]);
    r.commit(&[("side.txt", "side")], "side");
    git(r.path(), &["checkout", "--quiet", "main"]);
    r.commit(&[("main.txt", "main")], "main");
    git(
        r.path(),
        &["merge", "--quiet", "--no-ff", "side", "-m", "merge side"],
    );
    let m = git(r.path(), &["rev-parse", "HEAD"]);
    git(r.path(), &["tag", "v1.0"]);
    git(r.path(), &["tag", "-a", "v1.1", "-m", "annotated"]);
    r.commit(&[("later.txt", "x")], "after the merge");

    let s = Session::open(r.path()).unwrap();
    let revs = s.revisions().unwrap();
    for name in ["v1.0", "v1.1"] {
        let rev = revs
            .iter()
            .find(|x| x.label == name)
            .unwrap_or_else(|| panic!("{name} is not listed: {revs:?}"));
        assert_eq!(rev.commit, m, "{name}");
        assert_eq!(rev.kind, RevKind::Tag, "{name}");
    }
    assert_eq!(
        s.resolve(&RevSpec::Commit("v1.0".into())).unwrap(),
        m,
        "lightweight tag"
    );

    let mut ui = UiState::default();
    apply(
        &mut ui,
        &s,
        None,
        Command::SetRevision(RevSpec::Commit("v1.1".into())),
    )
    .unwrap();
    assert_eq!(ui.revision, RevSpec::Commit(m.clone()));
    assert_eq!(ui.revision_label.as_deref(), Some("v1.1"));
    // The window reads the record from the merge's tree at that tag.
    let at = s.inspect(&ui.revision, "C-0001").unwrap();
    assert_eq!(at.status.as_deref(), Some("reported"));
}

/// IT5-DEP-TG (docs/REVIEW-IT5.md, "No test that compares the new `dependants` with the old
/// breadth-first walk on a graph with several paths"): `dependants` (src/retro.rs) is reached
/// through `evidence::evidence` (`rests_on_it`) and `retro::retrospect` (`affected`, with depth).
/// The graph has a diamond (C-0004 reached through C-0002 and C-0003) and a longer chain to the same
/// record (C-0010 to C-0004). Each dependant must be listed once, at its shortest distance, and the
/// set must equal the one a plain breadth-first walk over the same declared edges gives.
#[test]
fn it5_dep_tg_dependants_with_several_paths_match_a_plain_breadth_first_walk() {
    // (record, the records it declares that it assumes). Only `assumes` edges are used.
    let graph: &[(&str, &[&str])] = &[
        ("C-0002", &["C-0001"]),
        ("C-0003", &["C-0001"]),
        ("C-0004", &["C-0002", "C-0003", "C-0010"]),
        ("C-0005", &["C-0004"]),
        ("C-0008", &["C-0001"]),
        ("C-0009", &["C-0008"]),
        ("C-0010", &["C-0009"]),
        ("C-0011", &["C-0005", "C-0010"]),
        ("C-0012", &["C-0003"]),
        ("C-0013", &["C-0012", "C-0005"]),
    ];
    let r = Scratch::new();
    let mut files: Vec<(String, String)> = vec![(
        "claims/C-0001.md".to_string(),
        claim("C-0001", "reported", "root"),
    )];
    for (id, assumes) in graph {
        let list = assumes.join(", ");
        files.push((
            format!("claims/{id}.md"),
            format!(
                "---\nid: {id}\nkind: claim\nstatus: reported\ntitle: \"t {id}\"\nassumes: [{list}]\n---\n\n## Statement\n\nx\n"
            ),
        ));
    }
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_str()))
        .collect();
    r.commit(&refs, "graph");

    // The reference: a plain breadth-first walk over the declared edges, recording each dependant's
    // distance from the root the first time it is reached.
    let mut want: BTreeMap<String, usize> = BTreeMap::new();
    let mut seen = BTreeSet::from(["C-0001".to_string()]);
    let mut queue = VecDeque::from([("C-0001".to_string(), 0usize)]);
    while let Some((cur, depth)) = queue.pop_front() {
        for (from, to) in graph {
            if to.contains(&cur.as_str()) && seen.insert(from.to_string()) {
                want.insert(from.to_string(), depth + 1);
                queue.push_back((from.to_string(), depth + 1));
            }
        }
    }
    assert_eq!(want.len(), 10, "the reference walk reaches every dependant");

    let g = r.git();
    let ev = evidence::evidence(&g, "HEAD", "C-0001").unwrap();
    let rests: Vec<String> = serde_json::from_value(ev["rests_on_it"].clone()).unwrap();
    let as_set: BTreeSet<String> = rests.iter().cloned().collect();
    assert_eq!(
        as_set.len(),
        rests.len(),
        "a dependant is listed twice: {rests:?}"
    );
    assert_eq!(
        as_set,
        want.keys().cloned().collect::<BTreeSet<String>>(),
        "evidence rests_on_it"
    );

    let head = g.commit("HEAD").unwrap();
    let ret = retro::retrospect(&g, "C-0001", &head, &head).unwrap();
    let affected = ret["affected"].as_array().unwrap();
    let mut got: BTreeMap<String, usize> = BTreeMap::new();
    for e in affected {
        let id = e["record"].as_str().unwrap().to_string();
        assert_eq!(e["via"], "assumes", "{e}");
        let dup = got.insert(id.clone(), e["depth"].as_u64().unwrap() as usize);
        assert!(dup.is_none(), "{id} is listed twice in affected: {ret}");
    }
    assert_eq!(got, want, "affected records and their distances: {ret}");
    // The diamond's shared record sits at its shortest distance, not the chain's.
    assert_eq!(got["C-0004"], 2);
}

/// IT3-S8 (D30): a `Git` keeps one `git cat-file --batch` process on the repository folder. On
/// Windows that process keeps the folder in use, so a caller must drop every clone before it removes
/// the folder. Windows only: on Linux and macOS a folder with a live reader can be removed, so the
/// test would prove nothing there. The negative control shows the reader really started and holds
/// the folder while one clone is alive; then the last clone is dropped and the removal succeeds.
#[cfg(windows)]
#[test]
fn it3_s8_dropping_every_clone_lets_the_repository_folder_be_removed() {
    let r = Scratch::new();
    r.commit(
        &[("claims/C-0001.md", &claim("C-0001", "reported", "S0"))],
        "base",
    );
    let dir = r.path().to_path_buf();
    let g = r.git();
    let other = g.clone();
    // Both clones share the reader; reading through one starts it for both.
    let text = g.read_text("HEAD", "claims/C-0001.md").unwrap();
    assert!(text.is_some_and(|t| t.contains("S0")));
    assert!(other
        .read_text("HEAD", "claims/C-0001.md")
        .unwrap()
        .is_some());
    // Negative control: with one clone still alive the reader holds the folder, so the removal
    // fails. This is also the proof that the reader process started.
    drop(g);
    assert!(
        std::fs::remove_dir_all(&dir).is_err(),
        "the folder was removed while a clone's reader was alive; the test would prove nothing"
    );
    // The last clone goes: the reader stops, and the rest of the folder can be removed.
    drop(other);
    std::fs::remove_dir_all(&dir).expect("no clone is left, so the folder can be removed");
    assert!(!dir.exists());
}

/// A window `from..to` of one claim, for the `since` tests below: the class of the claim's edit.
fn edit_classes(s: &serde_json::Value) -> Vec<(String, String)> {
    s["statement_edits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["record"].as_str().unwrap().to_string(),
                e["class"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// IT4-N1 (D28): `since` gives one class per claim per window. A claim that is deleted and added
/// again inside the window, and one that is edited twice, each count as one edit; it is not listed
/// as added or removed, because `since` compares the two ends of the window only. A claim deleted
/// and added again with the same text is no edit.
#[test]
fn it4_n1_a_claim_deleted_and_added_again_counts_as_one_edit() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    let q = "claims/C-0002.md";
    let a = r.commit(
        &[
            (p, &claim("C-0001", "reported", "S0")),
            (q, &claim("C-0002", "reported", "T0")),
        ],
        "base",
    );
    r.remove(p, "delete C-0001");
    r.commit(
        &[(p, &claim("C-0001", "reported", "S1"))],
        "add C-0001 again, new text",
    );
    r.commit(
        &[(p, &claim("C-0001", "reported", "S2"))],
        "edit it once more",
    );
    r.remove(q, "delete C-0002");
    let head = r.commit(
        &[(q, &claim("C-0002", "reported", "T0"))],
        "add C-0002 back, same text",
    );

    let s = since::changes(&r.git(), &a, &head).unwrap();
    assert_eq!(s["from_is_ancestor_of_to"], true, "{s}");
    assert_eq!(
        edit_classes(&s),
        vec![("C-0001".to_string(), "unreleased".to_string())],
        "one edit for C-0001, none for C-0002: {s}"
    );
    assert_eq!(s["records_added"], serde_json::json!([]), "{s}");
    assert_eq!(s["records_removed"], serde_json::json!([]), "{s}");
}

/// IT4-N2 (D28): an edit after a tag that lies inside the window reads `across first tag`: the
/// window holds the claim's first tag, so its edits before and after the release are one class.
/// The same window ending at the tag reads `draft`, and one starting at the tag reads
/// `post-release`.
#[test]
fn it4_n2_an_edit_after_a_tag_inside_the_window_reads_across_first_tag() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    let a = r.commit(&[(p, &claim("C-0001", "reported", "S0"))], "base");
    let tagged = r.commit(
        &[(p, &claim("C-0001", "reported", "S1"))],
        "edit before the tag",
    );
    git(r.path(), &["tag", "v1.0"]);
    let head = r.commit(
        &[(p, &claim("C-0001", "reported", "S2"))],
        "edit after the tag",
    );

    let g = r.git();
    let s = since::changes(&g, &a, &head).unwrap();
    assert_eq!(
        edit_classes(&s),
        vec![("C-0001".to_string(), "across first tag".to_string())],
        "{s}"
    );
    assert_eq!(s["tags_after"], serde_json::json!(["v1.0"]), "{s}");
    // The window ends at the tag: every edit in it is before the release.
    let s = since::changes(&g, &a, &tagged).unwrap();
    assert_eq!(edit_classes(&s)[0].1, "draft", "{s}");
    // The window starts at the tag: the edit is after the release.
    let s = since::changes(&g, &tagged, &head).unwrap();
    assert_eq!(edit_classes(&s)[0].1, "post-release", "{s}");
}

/// IT4-N3 (D28): a window between two branches (`from` is not an ancestor of `to`) compares the
/// two tips. `since` says so (`from_is_ancestor_of_to` is false) but still lists the claim that
/// only the `from` branch edited, as an edit; the commit count is the commits only `to` has. The
/// reviewer rated this a bug; D28 keeps it as a summary, and this test pins today's output.
#[test]
fn it4_n3_a_window_between_two_branches_compares_the_two_tips() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    r.commit(&[(p, &claim("C-0001", "reported", "S0"))], "base");
    git(r.path(), &["checkout", "--quiet", "-b", "x"]);
    let x = r.commit(
        &[(p, &claim("C-0001", "reported", "edited on x"))],
        "x edits C-0001",
    );
    git(r.path(), &["checkout", "--quiet", "main"]);
    git(r.path(), &["checkout", "--quiet", "-b", "y"]);
    r.commit(&[("y1.txt", "1")], "y one");
    let y = r.commit(&[("y2.txt", "2")], "y two");

    let s = since::changes(&r.git(), &x, &y).unwrap();
    assert_eq!(s["from_is_ancestor_of_to"], false, "{s}");
    assert_eq!(s["commits"], 2, "the commits only y has: {s}");
    assert_eq!(
        edit_classes(&s),
        vec![("C-0001".to_string(), "unreleased".to_string())],
        "y never touched C-0001, but its text differs from x's: {s}"
    );
}

/// IT2-N4 (D25): a cursor belongs to a history, not to a checkout. Two clones that share a root
/// commit share one cursor in the state file: a visit advanced in one is the starting point of the
/// next visit in the other, and the other clone's own head is compared with it.
#[test]
fn it2_n4_two_clones_with_one_root_commit_share_one_cursor() {
    use pulse::state::State;
    let a = Scratch::new();
    let p = "claims/C-0001.md";
    let root = a.commit(&[(p, &claim("C-0001", "assumed", "S0"))], "root");
    let tmp = tempfile::tempdir().unwrap();
    let b_dir = tmp.path().join("clone");
    git(
        tmp.path(),
        &[
            "clone",
            "--quiet",
            a.path().to_str().unwrap(),
            b_dir.to_str().unwrap(),
        ],
    );
    let state_path = tmp.path().join("state.json");
    let mut state = State::open(&state_path).unwrap();

    // The first visit, in clone A, sets the one cursor.
    let ga = a.git();
    let first = state.visit(&ga, "HEAD", true).unwrap();
    assert_eq!(first["first_visit"], true, "{first}");

    // Clone B has its own commit on top of the shared root. It is not a first visit: the cursor
    // A set is B's starting point, and B's report is the change since that root.
    git(&b_dir, &["checkout", "--quiet", "-b", "work"]);
    std::fs::write(b_dir.join(p), claim("C-0001", "reported", "S0")).unwrap();
    git(&b_dir, &["add", "-A"]);
    git(&b_dir, &["commit", "--quiet", "-m", "B: status"]);
    let gb = Git::open(&b_dir).unwrap();
    let in_b = state.visit(&gb, "HEAD", false).unwrap();
    assert!(in_b.get("first_visit").is_none(), "{in_b}");
    assert_eq!(in_b["from"], Git::short(&root), "{in_b}");
    assert_eq!(
        in_b["status_changes"],
        serde_json::json!([{"record": "C-0001", "from": "assumed", "to": "reported"}]),
        "{in_b}"
    );

    // Advancing in B moves the cursor for A too. B's head is not in A's history, so A is told
    // that the cursor is not an ancestor of its head, and nothing is compared.
    state.visit(&gb, "HEAD", true).unwrap();
    let in_a = state.visit(&ga, "HEAD", false).unwrap();
    assert_eq!(in_a["history_rewritten"], true, "{in_a}");
    drop((ga, gb));
}
