use eframe::egui;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

fn solution(
    size: egui::Vec2,
    prepare: impl FnOnce(&Path, &mut serde_json::Value, &mut pulse::solution::Mapping),
) -> (tempfile::TempDir, Harness<'static, PulseApp>) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let demo = repo.join("docs/examples/solution");
    let temp = tempfile::tempdir().unwrap();
    let map_file = temp.path().join("local.json");
    let manifest_file = temp.path().join("solution.json");
    let mut map: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(demo.join("local.json")).unwrap()).unwrap();
    for mapping in map.values_mut() {
        mapping.path = repo.join(&mapping.path);
    }
    let mut manifest =
        serde_json::from_slice(&std::fs::read(demo.join("research.solution.json")).unwrap())
            .unwrap();
    prepare(temp.path(), &mut manifest, &mut map);
    std::fs::write(&map_file, serde_json::to_vec(&map).unwrap()).unwrap();
    std::fs::write(&manifest_file, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&manifest_file, &map_file);
    let mut h = Harness::builder()
        .with_size(size)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..200 {
        h.step();
        if h.query_all_by_label("3 of 3 folders found")
            .next()
            .is_some()
        {
            return (temp, h);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("solution did not finish loading");
}

fn open_study(h: &mut Harness<'_, PulseApp>, title: &str) {
    h.query_all_by_label(title)
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .expect("study in the tree")
        .focus();
    h.run();
    assert!(h.query_all_by_label(title).any(|node| node.is_focused()));
    h.key_press(egui::Key::Enter);
    h.run();
}

#[test]
fn narrow_graph_keeps_both_directions_discoverable_and_opens_exact_edge() {
    let (_temp, mut h) = solution(egui::vec2(650., 950.), |_, manifest, _| {
        manifest["nodes"][0]["children"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!("isolated"));
        manifest["nodes"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id": "isolated",
                "name": "Isolated study",
                "kind": "research",
                "bindings": [{"repo": "papers", "role": "main", "root": "absent"}]
            }));
    });
    h.get_by_label("Browse").click();
    h.run();
    open_study(&mut h, "Isolated study");
    // A study with no links has no fold for them.
    assert!(h.query_by_label_contains("Study relationships").is_none());
    h.get_by_label("Browse").click();
    h.run();
    open_study(&mut h, "Opóźnienia");
    h.get_by_label("Browse").click();
    h.run();
    // Search and its document list live in Find.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label("C-0013 · Opóźnienia · papers")
        .scroll_to_me();
    h.run();
    h.get_by_label("C-0013 · Opóźnienia · papers").click();
    h.run();
    h.get_by_label("Relationships · 4").click();
    h.run();
    h.get_by_label("Graph").click();
    h.run();
    h.get_by_label("From · Mention · 1").click();
    h.run();
    h.get_by_label("To · Mention · 1");
    h.get_by_label("1 / 4 relationships match the filter");
    let incoming = "Inspect graph edge · From · Mention · Q-0001 · Opóźnienia · papers";
    h.get_by_label(incoming).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label("Relationship details");
    h.get_by_label("Mentioned identifier · C-0013");
    assert_eq!(h.query_all_by_label("Revision").count(), 2);

    h.get_by_label("Table").click_accesskit();
    h.run();
    h.get_by_label("1 / 4 relationships match the filter");
    assert!(h.query_all_by_label(incoming).next().is_none());
    h.get_by_label("Mentioned identifier · C-0013");
    h.get_by_label("To · Mention · 1").click_accesskit();
    h.run();
    h.get_by_label("Inspect edge · To · Mention · Q-0001 · Opóźnienia · papers")
        .click_accesskit();
    h.run();
    h.get_by_label("Mentioned identifier · Q-0001");
    h.query_all_by_label("Q-0001 · Opóźnienia · papers")
        .next()
        .unwrap()
        .click_accesskit();
    h.run();
    assert!(h
        .query_all_by_label("Jak szybko odpowiada model?")
        .next()
        .is_some());
}

#[test]
fn graph_and_table_share_bounded_category_pages() {
    let (_temp, mut h) = solution(egui::vec2(750., 950.), |temp, _, map| {
        let papers = temp.join("papers");
        let claims = papers.join("claims");
        std::fs::create_dir_all(&claims).unwrap();
        let mut mentions = Vec::new();
        for i in 100..=140 {
            let id = format!("C-{i:04}");
            mentions.push(id.clone());
            std::fs::write(
                claims.join(format!("{id}.md")),
                format!("---\nid: {id}\ntitle: Related record {i}\n---\n\n## Statement\nPeer."),
            )
            .unwrap();
        }
        std::fs::write(
            claims.join("C-0013.md"),
            format!(
                "---\nid: C-0013\ntitle: Anchor\n---\n\n## Statement\n{}",
                mentions.join(", ")
            ),
        )
        .unwrap();
        map.get_mut("papers").unwrap().path = papers;
    });
    h.get_by_label("Browse").click();
    h.run();
    // Search and its document list live in Find.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label("C-0013 · Opóźnienia · papers").click();
    h.run();
    h.get_by_label("1–40 / 41 mentions");
    h.get_by_label("C-0100 · Opóźnienia · papers");
    assert!(h
        .query_all_by_label("C-0140 · Opóźnienia · papers")
        .next()
        .is_none());
    h.get_by_label("Next mentions").click_accesskit();
    h.run();
    h.get_by_label("41–41 / 41 mentions");
    h.get_by_label("C-0140 · Opóźnienia · papers");
    assert!(h
        .query_all_by_label("C-0100 · Opóźnienia · papers")
        .next()
        .is_none());
    h.get_by_label("Relationships · 42").click();
    h.run();
    h.get_by_label("To · Mention · 41").click();
    h.run();
    h.get_by_label("Graph").click();
    h.run();
    h.get_by_label("1–40 / 41");
    assert_eq!(
        h.query_all_by_label_contains("Inspect graph edge").count(),
        40
    );
    h.get_by_label("Next").click();
    h.run();
    h.get_by_label("41–41 / 41");
    h.get_by_label("Inspect graph edge · To · Mention · C-0140 · Opóźnienia · papers");
    h.get_by_label("Table").click();
    h.run();
    h.get_by_label("41–41 / 41");
    h.get_by_label("Inspect edge · To · Mention · C-0140 · Opóźnienia · papers");
    h.get_by_label("From · Membership · 1");
}
