mod menu_line;
use eframe::egui;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::solution::{
    relations::{Category, Direction, EntityKind, EvidenceRole, RelationKind},
    timeline::{ReviewChange, ReviewEvent, ReviewJournal},
    Local, Mapping, Provider, Workspace,
};
use pulse_ui::PulseApp;
use serde_json::json;
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

const ANCHOR: &str = "scale/adversarial/main/claims/C-0001.md";
const FROM_ANCHOR: &str = "C-0001 · Adversarial study · main";
const REASON: &str = "Single explicitly assessed challenge";
const EVENT: &str = "rare-challenge";

struct Corpus {
    _directory: tempfile::TempDir,
    manifest: PathBuf,
    map: PathBuf,
    journal: PathBuf,
    challenge_label: String,
    revisions: Vec<String>,
    targets: usize,
    sources: usize,
}

impl Corpus {
    fn new(sources: usize, targets: usize) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let mut mapping = Mapping::new();
        let mut repositories = Vec::new();
        let mut bindings = Vec::new();
        for index in 0..targets {
            let id = if index == 0 {
                "main".into()
            } else {
                format!("copy-{index:03}")
            };
            let path = root.join(&id);
            fs::create_dir_all(path.join("claims")).unwrap();
            fs::write(path.join("claims/C-0000.md"),
                format!("---\nid: C-0000\ntitle: Candidate {index}\n---\n\n## Statement\n\nCandidate basis {index}.\n")
            ).unwrap();
            repositories.push(json!({"id": id, "name": id}));
            bindings.push(json!({
                "repo": id, "role": if index == 0 { "main" } else { "records" }, "root": "."
            }));
            mapping.insert(
                id,
                Local {
                    provider: Provider::Folder,
                    path,
                },
            );
        }
        for index in 1..=sources {
            let id = format!("C-{index:04}");
            fs::write(mapping["main"].path.join(format!("claims/{id}.md")),
                format!("---\nid: {id}\ntitle: Source {index}\n---\n\n## Statement\n\nConsider C-0000.\n")
            ).unwrap();
        }
        let manifest = root.join("solution.json");
        let raw = json!({
            "formatVersion": 1, "framework": "research-boilerplate", "labId": "scale",
            "solutionId": "graph", "entry": "group", "repositories": repositories,
            "nodes": [
                {"id": "group", "name": "Scale", "kind": "group", "children": ["adversarial", "isolated"]},
                {"id": "adversarial", "name": "Adversarial study", "kind": "research", "bindings": bindings},
                {"id": "isolated", "name": "Isolated study", "kind": "research",
                    "bindings": [{"repo":"main","role":"main","root":"unused"}]},
            ]
        }).to_string();
        fs::write(&manifest, &raw).unwrap();
        let map = root.join("map.json");
        fs::write(&map, serde_json::to_vec(&mapping).unwrap()).unwrap();

        let workspace = Workspace::load(raw, &mapping).unwrap();
        let anchor = workspace
            .relationships
            .endpoints(EntityKind::Document, ANCHOR)
            .next()
            .unwrap();
        let last_copy = format!("copy-{:03}", targets - 1);
        let challenge_key = format!("scale/adversarial/{last_copy}/claims/C-0000.md");
        let candidate = workspace
            .relationships
            .endpoints(EntityKind::Document, &challenge_key)
            .next()
            .unwrap();
        let journal = ReviewJournal {
            lab_id: "scale".into(),
            solution_id: "graph".into(),
            events: vec![ReviewEvent {
                id: EVENT.into(),
                sequence: 1,
                occurred_at: 1700000000,
                author: "scale author".into(),
                reviewer: "scale reviewer".into(),
                claim: anchor.clone(),
                change: ReviewChange::Record {
                    role: EvidenceRole::Challenges,
                    basis: vec![candidate.clone()],
                    reason: REASON.into(),
                },
            }],
        };
        let path = root.join("review.json");
        fs::write(&path, serde_json::to_vec(&journal).unwrap()).unwrap();
        let graph = journal.graph(&workspace, u64::MAX).unwrap().index;
        let outgoing = Category {
            direction: Direction::Outgoing,
            kind: RelationKind::AmbiguousMention,
        };
        let incoming = Category {
            direction: Direction::Incoming,
            kind: RelationKind::AmbiguousMention,
        };
        assert_eq!(graph.ambiguous_entries(), sources + targets);
        assert_eq!(
            graph
                .neighbors(anchor, Some(outgoing), 0, 0)
                .unwrap()
                .matching,
            targets
        );
        assert_eq!(
            graph
                .neighbors(candidate, Some(incoming), 0, 0)
                .unwrap()
                .matching,
            sources
        );
        let pairs = graph
            .nodes()
            .map(|end| graph.neighbors(end, Some(outgoing), 0, 0).unwrap().matching)
            .sum::<usize>();
        assert_eq!(pairs, sources * targets);
        let revisions = vec![
            anchor.revision[..18].into(),
            candidate.revision[..18].into(),
        ];
        Self {
            _directory: directory,
            manifest,
            map,
            journal: path,
            challenge_label: format!("C-0000 · Adversarial study · {last_copy}"),
            revisions,
            targets,
            sources,
        }
    }

    fn open(&self, width: f32) -> Harness<'static, PulseApp> {
        let start = Instant::now();
        let mut app = PulseApp::new(None);
        app.open_solution(&self.manifest, &self.map);
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 950.))
            .with_accessibility_check(true)
            .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
        settle(
            &mut h,
            &format!("{} of {} folders found", self.targets, self.targets),
        );
        println!(
            "width={width:.0} open_ms={:.2}",
            start.elapsed().as_secs_f64() * 1000.
        );
        h
    }
}

fn settle(h: &mut Harness<'_, PulseApp>, caption: &str) {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        h.step();
        if h.query_by_label(caption).is_some() {
            h.run();
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {caption}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn press(h: &mut Harness<'_, PulseApp>, caption: &str) {
    submit(h, caption);
    h.run();
}

/// "Next" of the pager under `range`; other lists on screen have a pager of their own. The next
/// range is then read back, so turning the wrong one fails the test.
fn next_of(h: &mut Harness<'_, PulseApp>, range: &str) {
    let at = h.get_by_label(range).rect().center();
    fn nearest<'a>(h: &'a Harness<'_, PulseApp>, at: egui::Pos2) -> egui_kittest::Node<'a> {
        h.query_all_by_label("Next")
            .min_by(|a, b| {
                let far = |node: &egui_kittest::Node<'_>| (node.rect().center().y - at.y).abs();
                far(a).total_cmp(&far(b))
            })
            .expect("a pager")
    }
    nearest(h, at).focus();
    h.run();
    assert!(nearest(h, at).is_focused(), "Next under {range}");
    h.key_press(egui::Key::Enter);
    h.run();
}

fn submit(h: &mut Harness<'_, PulseApp>, caption: &str) {
    menu_line::reveal(h, caption);
    h.get_by_label(caption).focus();
    h.run();
    assert!(h.get_by_label(caption).is_focused(), "{caption}");
    h.key_press(egui::Key::Enter);
    h.step();
}

fn type_into(h: &mut Harness<'_, PulseApp>, caption: &str, text: &str) {
    h.query_all_by_role(egui::accesskit::Role::TextInput)
        .find(|node| node.accesskit_node().label().as_deref() == Some(caption))
        .unwrap_or_else(|| panic!("missing input {caption}"))
        .focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text(text.into()));
    h.run();
}

fn browse(h: &mut Harness<'_, PulseApp>) {
    if h.query_by_label("Browse").is_some() && h.query_by_label("Search research").is_none() {
        press(h, "Browse");
    }
}

fn open_study(h: &mut Harness<'_, PulseApp>, caption: &str) {
    browse(h);
    // The tree filter lives in Find, with the matching rows under it.
    if h.query_by_label("Filter tree").is_none() {
        press(h, "Find panel");
    }
    type_into(h, "Filter tree", caption);
    h.query_all_by_label(caption)
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .expect("project in filtered tree")
        .focus();
    h.run();
    assert!(h.query_all_by_label(caption).any(|node| node.is_focused()));
    h.key_press(egui::Key::Enter);
    h.run();
}

fn exercise(corpus: &Corpus, width: f32) {
    let mut h = corpus.open(width);
    // A fresh lab opens with a Start tab in front of the view this test is about. The lab
    // declares no claim, so that is the only tab; close it.
    h.get_by_label("Tab · Start");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    h.run();
    assert_eq!(h.query_all_by_label_contains("Tab · ").count(), 0);
    let started = Instant::now();
    press(&mut h, "Setup");
    type_into(&mut h, "Journal file", corpus.journal.to_str().unwrap());
    type_into(&mut h, "Recorded through sequence", "1");
    submit(&mut h, "Show later corrections");
    settle(&mut h, "Graph through entry #1 · 1 / 1");
    let journal_ms = started.elapsed().as_secs_f64() * 1_000.;

    open_study(&mut h, "Isolated study");
    // A study with no links has no fold for them.
    assert!(h.query_by_label_contains("Study relationships").is_none());
    open_study(&mut h, "Adversarial study");
    browse(&mut h);
    type_into(&mut h, "Search research", "C-0001");
    press(&mut h, FROM_ANCHOR);
    let total = corpus.targets + 2;
    press(&mut h, &format!("Relationships · {total}"));
    let next = format!("To · Ambiguous mention · {}", corpus.targets);
    press(&mut h, &next);
    press(&mut h, "Graph");
    h.get_by_label(&format!(
        "{} / {total} relationships match the filter",
        corpus.targets
    ));
    h.get_by_label("From · Challenges · 1");
    let start = Instant::now();
    let mut offset = 0;
    loop {
        let upper = (offset + 40).min(corpus.targets);
        h.get_by_label(&format!("{}–{} / {}", offset + 1, upper, corpus.targets));
        assert_eq!(
            h.query_all_by_label_contains("Inspect graph edge").count(),
            upper - offset
        );
        if upper == corpus.targets {
            break;
        }
        next_of(
            &mut h,
            &format!("{}–{} / {}", offset + 1, upper, corpus.targets),
        );
        offset = upper;
    }
    let paging_ms = start.elapsed().as_secs_f64() * 1_000.;
    let candidate = &corpus.challenge_label;
    h.get_by_label(&format!(
        "Inspect graph edge · To · Ambiguous mention · {candidate}"
    ));
    press(&mut h, "Table");
    h.get_by_label(&format!(
        "{}–{} / {}",
        offset + 1,
        corpus.targets,
        corpus.targets
    ));
    h.get_by_label(&format!(
        "Inspect edge · To · Ambiguous mention · {candidate}"
    ));

    let start = Instant::now();
    press(&mut h, "From · Challenges · 1");
    press(&mut h, "Graph");
    h.get_by_label(&format!("1 / {total} relationships match the filter"));
    press(
        &mut h,
        &format!("Inspect graph edge · From · Challenges · {candidate}"),
    );
    h.get_by_label("Relationship details");
    h.get_by_label(EVENT);
    assert_eq!(h.query_all_by_label("Revision").count(), 2);
    assert!(h.query_all_by_label(REASON).next().is_some());
    for revision in &corpus.revisions {
        assert!(
            h.query_all_by_label(revision).next().is_some(),
            "{revision}"
        );
    }
    press(&mut h, "Table");
    h.get_by_label(EVENT);
    h.get_by_label(&format!("Inspect edge · From · Challenges · {candidate}"));
    assert!(h.query_all_by_label(candidate).next().is_some());
    let inspector_ms = start.elapsed().as_secs_f64() * 1_000.;
    h.query_all_by_label(candidate).next().unwrap().focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    press(&mut h, &format!("Relationships · {}", corpus.sources + 2));
    h.get_by_label(&format!("From · Ambiguous mention · {}", corpus.sources));
    press(&mut h, "To · Challenges · 1");
    press(
        &mut h,
        &format!("Inspect edge · To · Challenges · {FROM_ANCHOR}"),
    );
    h.get_by_label(EVENT);
    println!(
        "width={width:.0} journal_ms={journal_ms:.2} page_steps={} paging_ms={paging_ms:.2} inspector_ms={inspector_ms:.2}",
        (corpus.targets - 1) / 40,
    );
}

fn run(sources: usize, targets: usize) {
    let start = Instant::now();
    let corpus = Corpus::new(sources, targets);
    println!(
        "source_claims={} candidate_claims={} ambiguous_pairs={} fixture_and_oracle_ms={:.2}",
        corpus.sources,
        corpus.targets,
        corpus.sources * corpus.targets,
        start.elapsed().as_secs_f64() * 1_000.,
    );
    for width in [650., 1366.] {
        exercise(&corpus, width);
    }
}

#[test]
fn graph_window_scale_smoke() {
    run(3, 83);
}

#[test]
#[ignore = "opt-in graph/table/inspector timing on 50,000 lazy pairs"]
fn graph_window_scale_50k() {
    run(200, 250);
}
