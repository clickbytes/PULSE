//! The top bar keeps some of what it opens under "More".
use eframe::egui;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};

const LINES: [&str; 10] = [
    "Checks",
    "Inbox",
    "Draft claim",
    "Setup",
    "Refresh · F5",
    "Projects",
    "PL / EN",
    "Open start page",
    "Reset layout",
    "Startup review",
];

/// Opens the menu by keyboard when `label` is one of its lines and is not on screen.
pub fn reveal<S>(h: &mut Harness<'_, S>, label: &str) {
    let shown = h
        .query_all_by_label(label)
        .any(|node| node.accesskit_node().role() != egui::accesskit::Role::Label);
    if LINES.contains(&label) && !shown {
        h.get_by_label("More").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
    }
}
