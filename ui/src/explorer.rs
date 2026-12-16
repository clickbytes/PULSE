//! The Explorer tab: the left column of the prototype's "RESEARCH EXPLORER" (docs/SHELL.md S2, S3).
//! Three folding sections: the user's projects, the open project's records by kind, and the
//! knowledge counts. It only draws what `Model` holds. A click on a record becomes a
//! `Command::Select`; a click on a project or on "Add project" is a request in `ExplorerOut`,
//! which the shell acts on after the dock is drawn.
use crate::theme::{AMBER, MINT, MUTED, ROSE, SELECTION, SKY, TEXT, TREE_ICON};
use crate::widgets::{kind_icon, section_band, tree_row, TreeRow};
use crate::Model;
use eframe::egui::{self, Color32, Label, Rect, RichText, Role, Sense, WidgetInfo};
use pulse::command::Command;
use pulse::projects::Health;
use pulse::view::{OutlineGroup, QueueRow};
use std::path::{Path, PathBuf};

/// A kind with more records than this starts folded.
const FOLD_OVER: usize = 12;

/// What the Explorer asked for this frame. `open` names a repository to open; `add_project` asks
/// the shell to open the projects dialog (`Model::open_dialog`).
#[derive(Debug, Default)]
pub struct ExplorerOut {
    pub open: Option<PathBuf>,
    pub add_project: bool,
}

/// Draws the Explorer tab.
pub fn show(ui: &mut egui::Ui, m: &Model, out: &mut ExplorerOut, cmds: &mut Vec<Command>) {
    ui.label(crate::theme::caption("RESEARCH EXPLORER"));
    ui.add_space(6.0);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            projects(ui, m, out);
            records(ui, m, cmds);
            knowledge(ui, m);
        });
}

/// The user's projects: the open one in mint, other repositories in muted, missing or
/// not-a-repository folders in rose. A click on a repository asks to open it.
fn projects(ui: &mut egui::Ui, m: &Model, out: &mut ExplorerOut) {
    let n = m.project_scan.entries.len();
    if !section_band(
        ui,
        "explorer-projects",
        &format!("PROJECTS \u{b7} {n}"),
        true,
    ) {
        return;
    }
    if m.project_scan.entries.is_empty() {
        // One line; egui shows the whole text on hover when it is cut.
        ui.add(Label::new(muted("No projects in the list. Ctrl+O adds them.")).truncate());
    }
    for (i, e) in m.project_scan.entries.iter().enumerate() {
        let here = m.project_is_open.get(i).copied().unwrap_or(false);
        let ok = e.health == Health::Repository;
        let dot = if here {
            MINT
        } else if ok {
            MUTED
        } else {
            ROSE
        };
        let mut row = TreeRow::new(&e.name);
        row.icon = Some(("cube", TREE_ICON));
        row.label_color = Some(if here {
            SELECTION
        } else if ok {
            TEXT
        } else {
            MUTED
        });
        row.dot = Some(dot);
        let r = tree_row(ui, row).on_hover_text(e.path.display().to_string());
        if r.clicked() && ok && !here {
            out.open = Some(e.path.clone());
        }
    }
    let mut add = TreeRow::new("Add project");
    add.icon = Some(("plus", TREE_ICON));
    add.label_color = Some(SKY);
    if tree_row(ui, add)
        .on_hover_text("pin a folder to the list (Ctrl+O)")
        .clicked()
    {
        out.add_project = true;
    }
}

/// The open project's records by kind (docs/SHELL.md S3). The band carries the project's name
/// and the record total; the tree is read on the worker, so it may still be on its way.
fn records(ui: &mut egui::Ui, m: &Model, cmds: &mut Vec<Command>) {
    let Some(repo) = m.repo.as_deref() else {
        return;
    };
    let name = folder_name(repo).to_uppercase();
    let title = match &m.outline {
        Some((_, Ok(o))) => format!("{name} \u{b7} RECORDS \u{b7} {}", o.total),
        _ => format!("{name} \u{b7} RECORDS"),
    };
    if !section_band(ui, "explorer-records", &title, true) {
        return;
    }
    match &m.outline {
        None => {
            if m.pending_outline.is_some() {
                ui.label(muted("reading records\u{2026}"));
            }
        }
        Some((_, Err(e))) => {
            ui.label(RichText::new(format!("records: {e}")).color(ROSE));
        }
        Some((_, Ok(o))) => {
            for g in &o.groups {
                group(ui, m, g, cmds);
            }
        }
    }
}

/// One kind, a band that folds; a record row is its id (the bright label) and its title.
fn group(ui: &mut egui::Ui, m: &Model, g: &OutlineGroup, cmds: &mut Vec<Command>) {
    let n = g.items.len();
    let caption = format!("{} ({})", g.kind, n);
    let id = format!("explorer-group-{}", g.kind);
    if !section_band(ui, &id, &caption, n <= FOLD_OVER) {
        return;
    }
    let color = crate::graph::kind_color(&g.kind);
    for it in &g.items {
        let mut row = TreeRow::new(&it.id);
        row.icon = Some((kind_icon(&g.kind), color));
        // The kind colour is on the icon; the id stays bright, as in the prototype.
        row.detail = Some(&it.title);
        row.selected = m.ui.selected.as_deref() == Some(it.id.as_str());
        if tree_row(ui, row).on_hover_text(&it.title).clicked() {
            cmds.push(Command::Select(it.id.clone()));
        }
    }
}

/// Knowledge: the two counts of the Queue's chips, taken from the unfiltered queue (`base`), so a
/// filter in the Queue does not change them.
fn knowledge(ui: &mut egui::Ui, m: &Model) {
    if !section_band(ui, "explorer-knowledge", "KNOWLEDGE", true) {
        return;
    }
    let base = m.base.as_ref().map(|(_, a)| a);
    let (author, ready) = match base {
        Some(Ok(v)) => (
            Some(v.rows.iter().filter(|r| needs_author(r)).count()),
            Some(v.rows.iter().filter(|r| r.ready).count()),
        ),
        _ => (None, None),
    };
    knowledge_row(ui, "Needs author", author, AMBER, "target");
    knowledge_row(ui, "Ready", ready, MINT, "check");
    if let Some(Err(e)) = base {
        ui.label(RichText::new("count unavailable").color(ROSE))
            .on_hover_text(e);
    }
}

fn knowledge_row(ui: &mut egui::Ui, label: &str, count: Option<usize>, color: Color32, icon: &str) {
    let mut row = TreeRow::new(label);
    row.icon = Some((icon, TREE_ICON));
    row.label_color = Some(color);
    row.count = count;
    let r = tree_row(ui, row);
    // The painted badge has no node of its own; expose the count (or "?") as a label.
    let text = count.map_or_else(|| "?".to_string(), |n| n.to_string());
    let badge = Rect::from_min_max(
        egui::pos2(r.rect.right() - 36.0, r.rect.top()),
        r.rect.right_bottom(),
    );
    let id = ui.make_persistent_id(("explorer-count", label));
    ui.interact(badge, id, Sense::hover())
        .widget_info(move || WidgetInfo::labeled(Role::Label, true, text.clone()));
}

fn needs_author(r: &QueueRow) -> bool {
    r.needs.iter().any(|n| n == "author")
}

fn folder_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(MUTED)
}
