use super::*;
use egui_kittest::{kittest::Queryable, Harness};

fn drawn(ui: &mut Ui, picked: &mut Option<Picked>) {
    let nodes = [
        Node {
            id: "F-057",
            caption: "a caption far longer than the thirty letters that are shown",
            ink: Ink::Conflict,
            icon: Icon::Conflicts,
            at: Pos2::new(200.0, 220.0),
            closed: None,
        },
        Node {
            id: "C-017",
            caption: "",
            ink: Ink::Claim,
            icon: Icon::Target,
            at: Pos2::new(600.0, 220.0),
            closed: None,
        },
    ];
    let edges = [Edge {
        from: 0,
        to: 1,
        label: "challenges",
        side: Side::Against,
        opens: true,
        closed: None,
    }];
    let found = graph(
        ui,
        "test",
        &Graph {
            nodes: &nodes,
            edges: &edges,
            chosen: *picked,
            fit: "Fit",
        },
    );
    if let Some((what, _)) = found {
        *picked = Some(what);
    }
}

#[test]
fn things_and_links_are_named_in_full_and_can_be_picked() {
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(800., 600.))
        .build_ui_state(drawn, None);
    h.run();
    h.get_by_label("F-057 → C-017 · challenges").click();
    h.run();
    assert_eq!(*h.state(), Some(Picked::Edge(0)));
    h.get_by_label("F-057 a caption far longer than the thirty letters that are shown")
        .click();
    h.run();
    assert_eq!(*h.state(), Some(Picked::Node(0)));
    h.get_by_label("C-017").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(*h.state(), Some(Picked::Node(1)));
    h.get_by_label("+").click();
    h.run();
    h.get_by_label("Fit").click();
    h.run();
}
