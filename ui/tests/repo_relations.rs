//! The relations page of the repository face (issue #52). The checks of `relations.rs` for the
//! old tab are repeated here; those of the list in Details and of the status changes link stand
//! in `repo_details.rs` and `repo_history.rs`.
mod repo_support;
mod support;

use eframe::egui::{self, pos2, Key, Rect};
use egui_kittest::kittest::Queryable;
use pulse::command::Command;
use pulse::view::GraphView;
use pulse_ui::{Tab, TabId};
use repo_support::{at, click, open, restart_in_polish, WIDE};
use support::{scratch_repo, window, window_at, Win};

const SOURCES: [&str; 4] = ["S-0001", "S-0003", "S-0006", "S-0007"];
const SHARING: [&str; 3] = ["C-0006", "C-0014", "C-0016"];

fn select(w: &mut Win, id: &str) {
    w.h.state_mut().model.run(Command::Select(id.into()));
    w.settle();
    w.h.run();
}

/// The relations page stands in front from the start; C-0013 is chosen.
fn relations() -> Win {
    let mut w = open(WIDE);
    select(&mut w, "C-0013");
    w
}

/// The new frame on a repository of the caller's own, with `id` chosen.
fn scratch(files: &[(&str, &str)], size: egui::Vec2, id: &str) -> Win {
    let (tmp, repo) = scratch_repo(files);
    let state = tmp.path().join("state.json");
    let mut w = window_at(tmp, repo, state, size);
    w.h.state_mut().set_repo_frame(true);
    w.settle();
    w.h.run();
    select(&mut w, id);
    w
}

fn graph(w: &Win) -> &GraphView {
    let (_, answer) = w.h.state().model.graph.as_ref().expect("graph asked");
    answer.as_ref().expect("graph result")
}

/// The drawing: under the zoom buttons, above the bottom panel, between the page's edges.
fn canvas(w: &Win) -> Rect {
    let zoom = at(w, "Zoom in");
    let left = at(w, "1 hop").left() - 16.0;
    let bottom = at(w, "Panel tab · Queue").top();
    Rect::from_min_max(pos2(left, zoom.bottom()), pos2(zoom.right() + 16.0, bottom))
}

/// The node of the drawing called `id`; the tree and the queue carry the same ids elsewhere.
fn node(w: &Win, id: &str) -> Option<Rect> {
    let canvas = canvas(w);
    w.h.query_all_by_label(id)
        .map(|node| node.rect())
        .find(|rect| canvas.contains(rect.center()))
}

fn click_node(w: &mut Win, id: &str) {
    let canvas = canvas(w);
    w.h.query_all_by_label(id)
        .find(|node| canvas.contains(node.rect().center()))
        .unwrap_or_else(|| panic!("no node {id}"))
        .click();
    w.settle();
    w.h.run();
}

/// The words painted so that all of them can be seen, with where they start.
fn painted(w: &Win) -> Vec<(String, egui::Pos2)> {
    fn walk(shape: &egui::Shape, clip: Rect, out: &mut Vec<(String, egui::Pos2)>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, clip, out)),
            egui::Shape::Text(text) => {
                let middle = text.pos + text.galley.size() / 2.0;
                let bottom = text.pos.y + text.galley.size().y;
                if clip.contains(middle) && bottom <= clip.bottom() + 0.5 {
                    out.push((text.galley.text().to_owned(), text.pos));
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.h.output().shapes {
        walk(&clipped.shape, clipped.clip_rect, &mut out);
    }
    out
}

fn says(w: &Win, words: &str) -> bool {
    painted(w).iter().any(|(text, _)| text == words)
}

fn hover(w: &mut Win, pos: egui::Pos2) {
    w.h.ctx.all_styles_mut(|style| {
        style.interaction.tooltip_delay = 0.0;
        style.interaction.show_tooltips_only_when_still = false;
    });
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    w.h.run();
}

#[test]
fn the_page_draws_the_neighbours_and_one_or_two_hops() {
    let mut w = relations();
    assert_eq!(graph(&w).center, "C-0013");
    assert_eq!(graph(&w).nodes.len(), 8);
    assert!(w.has("Relations of C-0013"));
    assert!(w.has(&counts(&w)));
    for id in SOURCES.iter().chain(&SHARING) {
        assert!(node(&w, id).is_some(), "{id} is drawn");
    }
    // What C-0013 names stands to its right or left of it, under its field's name.
    assert!(says(&w, "sources"), "the words on the lines");
    click(&mut w, "1 hop");
    assert_eq!((graph(&w).hops, graph(&w).nodes.len()), (1, 5));
    assert!(w.has(&counts(&w)));
    for id in SHARING {
        assert!(node(&w, id).is_none(), "{id} is two hops away");
    }
    click(&mut w, "2 hops");
    assert_eq!((graph(&w).hops, graph(&w).nodes.len()), (2, 8));
}

/// The counts as the page writes them in English.
fn counts(w: &Win) -> String {
    let g = graph(w);
    format!(
        "\u{b7} {} records, {} links, {} hop{}",
        g.records,
        g.edges.len(),
        g.hops,
        if g.hops == 1 { "" } else { "s" }
    )
}

#[test]
fn a_click_on_a_neighbour_selects_it_and_the_drawing_follows() {
    let mut w = relations();
    click_node(&mut w, "S-0001");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0001"));
    assert_eq!(graph(&w).center, "S-0001");
    assert!(w.has("Relations of S-0001"));
}

#[test]
fn hovering_a_node_and_the_question_mark_says_what_they_are() {
    let mut w = relations();
    let centre = node(&w, "C-0013").expect("the centre").center();
    hover(&mut w, centre);
    assert!(w.h.query_by_label_contains("names: ").is_some());
    assert!(w
        .h
        .query_by_label_contains("C-0013 \u{b7} claim \u{b7}")
        .is_some());
    let help = at(&w, "?").center();
    hover(&mut w, help);
    assert!(w
        .h
        .query_by_label_contains("click a record to select it")
        .is_some());
}

#[test]
fn the_legend_names_the_kinds_in_view() {
    let w = relations();
    assert!(says(&w, "claim"));
    assert!(says(&w, "source"));
    assert!(!says(&w, "question"), "none is drawn");
}

#[test]
fn a_wrapped_legend_is_shown_whole() {
    let files = [
        (
            "claims/C-0001.md",
            "---\nid: C-0001\nstatus: reported\nneeds: [Q-0001, E-0001, R-0001, D-0001, F-0001, S-0001, T-0001, Z-9999]\n---\n\n## Statement\n\nOne.\n",
        ),
        (
            "questions/Q-0001.md",
            "---\nid: Q-0001\nstatus: open\n---\n\n## Statement\n\nx\n",
        ),
        (
            "experiments/E-0001.md",
            "---\nid: E-0001\nstatus: done\n---\n\n## Statement\n\nx\n",
        ),
        (
            "runs/R-0001.md",
            "---\nid: R-0001\nstatus: done\n---\n\n## Statement\n\nx\n",
        ),
        (
            "datasets/D-0001.md",
            "---\nid: D-0001\nstatus: done\n---\n\n## Statement\n\nx\n",
        ),
        (
            "findings/F-0001.md",
            "---\nid: F-0001\nstatus: reported\n---\n\n## Statement\n\nx\n",
        ),
        (
            "sources/S-0001.md",
            "---\nid: S-0001\nstatus: read\n---\n\n## Statement\n\nx\n",
        ),
        (
            "tasks/T-0001.md",
            "---\nid: T-0001\nstatus: open\n---\n\n## Statement\n\nx\n",
        ),
    ];
    let mut w = scratch(&files, egui::vec2(360.0, 800.0), "C-0001");
    w.h.run();
    let mut kinds: Vec<String> = graph(&w).nodes.iter().map(|n| n.kind.clone()).collect();
    kinds.sort();
    kinds.dedup();
    assert!(kinds.len() >= 5, "{kinds:?}");
    let shown = painted(&w);
    let mut lines: Vec<f32> = kinds
        .iter()
        .map(|kind| {
            let word = match kind.as_str() {
                "datasets" | "dataset" => "data set",
                "absent" => "absent",
                other => other.strip_suffix('s').unwrap_or(other),
            };
            shown
                .iter()
                .find(|(text, _)| text == word)
                .unwrap_or_else(|| panic!("no {word:?} in the legend: {shown:?}"))
                .1
                .y
        })
        .collect();
    lines.sort_by(f32::total_cmp);
    lines.dedup();
    assert!(lines.len() > 1, "the legend wraps at this width");
}

#[test]
fn zoom_buttons_change_the_zoom_up_to_its_limits_and_fit_clears_it() {
    let mut w = relations();
    let zoom = |w: &Win| w.h.state().model.graph_zoom;
    assert_eq!(zoom(&w), None);
    click(&mut w, "Zoom in");
    let near = zoom(&w).expect("zoomed in");
    click(&mut w, "Zoom out");
    assert!(zoom(&w).unwrap() < near);
    click(&mut w, "Fit");
    assert_eq!(zoom(&w), None);
    for _ in 0..10 {
        click(&mut w, "Zoom in");
    }
    assert_eq!(zoom(&w), Some(3.0));
    for _ in 0..12 {
        click(&mut w, "Zoom out");
    }
    assert_eq!(zoom(&w), Some(0.5));
    click_node(&mut w, "S-0001");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0001"));
    assert_eq!(zoom(&w), None, "another record starts fitted");
}

fn assert_centre_in_view(w: &Win, id: &str, when: &str) {
    assert!(node(w, id).is_some(), "{when}: {id} left the drawing");
}

#[test]
fn zooming_hops_and_a_new_centre_keep_the_centre_node_in_view() {
    let mut w = relations();
    for step in 0..6 {
        assert_centre_in_view(&w, "C-0013", &format!("zoom step {step}"));
        click(&mut w, "Zoom in");
        w.h.run();
    }
    for hops in ["1 hop", "2 hops"] {
        click(&mut w, hops);
        w.h.run();
        assert_centre_in_view(&w, "C-0013", hops);
    }
    click(&mut w, "Fit");
    click_node(&mut w, "S-0007");
    w.h.run();
    assert_centre_in_view(&w, "S-0007", "after a new centre");
}

#[test]
fn show_relations_in_details_brings_the_closed_page_back() {
    let mut w = relations();
    let page = TabId::from(Tab::Relations);
    click(&mut w, "Close Relations");
    assert!(!w.h.state().repo_tabs().contains(&page));
    click(&mut w, "Show relations");
    assert!(w.h.state().repo_tabs().contains(&page));
    assert_eq!(w.h.state().model.focus, Tab::Relations);
    assert_eq!(graph(&w).center, "C-0013");
}

#[test]
fn enter_on_a_record_page_opens_relations_and_esc_or_the_button_returns() {
    let mut w = relations();
    assert!(!w.has("Back to document"), "not opened from a document");
    click(&mut w, "Open in tab");
    let relations = "Show relations \u{b7} C-0013";
    assert!(w.has(relations), "the record page is in front");
    w.key(Key::Enter);
    w.h.run();
    assert_eq!(w.h.state().model.focus, Tab::Relations);
    assert_eq!(graph(&w).center, "C-0013");
    assert!(w.has("Back to document"));
    w.key(Key::Escape);
    w.h.run();
    assert!(w.has(relations), "Esc returns to the record page");
    click(&mut w, relations);
    click(&mut w, "Back to document");
    assert!(w.has(relations), "so does the button");
    assert!(!w.has("Back to document"));
}

#[test]
fn nothing_chosen_and_an_absent_record_say_there_is_nothing_to_draw() {
    let mut w = open(WIDE);
    assert!(w.has("Select a record to see what it rests on and what rests on it."));
    select(&mut w, "C-9999");
    assert!(w
        .h
        .query_by_label_contains("C-9999 is not a record at")
        .is_some());
    assert!(w.h.query_by_label_contains("loading relations").is_none());
}

#[test]
fn the_header_counts_records_and_not_absent_ids() {
    let files = [
        (
            "claims/C-0001.md",
            "---\nid: C-0001\nstatus: reported\nsources: [S-0001, Z-9999]\n---\n\n## Statement\n\nOne.\n",
        ),
        (
            "sources/S-0001.md",
            "---\nid: S-0001\nstatus: read\nneeds: C-0001\n---\n\n## Statement\n\nA source.\n",
        ),
    ];
    let w = scratch(&files, WIDE, "C-0001");
    assert_eq!((graph(&w).nodes.len(), graph(&w).records), (3, 2));
    assert!(w
        .h
        .query_by_label_contains("\u{b7} 2 records, 3 links, 2 hops")
        .is_some());
    assert!(w.h.query_by_label_contains("3 records").is_none());
    assert!(says(&w, "no record at this revision"), "the absent node");
}

#[test]
fn a_truncated_header_names_the_limit_of_the_view() {
    let mut files = vec![(
        "claims/C-0001.md".to_string(),
        "---\nid: C-0001\nstatus: reported\n---\n\n## Statement\n\nOne.\n".to_string(),
    )];
    for i in 1..=70 {
        files.push((
            format!("sources/S-{i:04}.md"),
            format!("---\nid: S-{i:04}\nstatus: read\nneeds: C-0001\n---\n\n## Statement\n\nA source.\n"),
        ));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let w = scratch(&files, WIDE, "C-0001");
    let g = graph(&w);
    assert!(g.truncated);
    let expect = format!(
        "\u{b7} {} records, {} links, 2 hops, the nearest {} shown",
        g.records,
        g.edges.len(),
        g.limit
    );
    assert!(w.h.query_by_label_contains(&expect).is_some(), "{expect}");
}

#[test]
fn a_polish_window_names_the_page_and_its_controls_in_polish() {
    let mut w = open(WIDE);
    restart_in_polish(&mut w, WIDE);
    select(&mut w, "C-0013");
    for words in [
        "Powiązania rekordu C-0013",
        "1 poziom",
        "2 poziomy",
        "Przybliż",
        "Oddal",
        "Dopasuj",
    ] {
        assert!(w.has(words), "{words}");
    }
    assert!(w.h.query_by_label_contains("rekordy: ").is_some());
    assert!(says(&w, "teza") && says(&w, "źródło"), "the legend");
    for words in ["Relations of C-0013", "1 hop", "Zoom in", "Fit"] {
        assert!(!w.has(words), "{words}");
    }
    assert!(!says(&w, "claim") && !says(&w, "source"));
}

#[test]
fn with_the_switch_off_the_old_tab_draws_as_before() {
    let mut w = window();
    select(&mut w, "C-0013");
    click(&mut w, "Relations");
    let g = graph(&w);
    let expect = format!(
        "\u{b7} {} records, {} links, 2 hops",
        g.records,
        g.edges.len()
    );
    let kind = g
        .nodes
        .iter()
        .find(|n| n.id == "C-0013")
        .unwrap()
        .kind
        .clone();
    assert!(w.has("Relations of C-0013"));
    assert!(w.has(&expect), "{expect}");
    assert!(w.has("Zoom in") && w.has("Zoom out") && w.has("Fit"));
    assert!(says(&w, &kind.to_uppercase()), "the old legend");
    let centre =
        w.h.query_all_by_label("C-0013")
            .map(|node| node.rect())
            .find(|rect| rect.top() > at(&w, "2 hops").bottom() && rect.width() > 100.0)
            .expect("the centre node")
            .center();
    hover(&mut w, centre);
    assert!(w
        .h
        .query_by_label_contains(&format!("C-0013 \u{b7} {kind} \u{b7}"))
        .is_some());
    assert!(w.h.query_by_label_contains("names: ").is_some());
}
