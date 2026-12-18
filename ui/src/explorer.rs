//! The Explorer tab: the left column of the prototype (docs/SHELL.md S2, S3).
//! Three folding sections: the user's projects, the open project's records by kind, and the
//! knowledge counts. It only draws what `Model` holds. A click on a record becomes a
//! `Command::Select`; a click on a project or on "Add project" is a request in `ExplorerOut`,
//! which the shell acts on after the dock is drawn.
use crate::icons::Icon;
use crate::theme::{ACCENT_TEXT, AMBER, GREEN, ROSE, TEXT, TEXT_2, TEXT_3};
use crate::widgets::{record_row, section_band, sub_band, tree_row, TreeRow};
use crate::{Model, PanelAction};
use eframe::egui::{self, Color32, Label, Rect, RichText, Role, Sense, WidgetInfo};
use pulse::command::Command;
use pulse::projects::Health;
use pulse::view::OutlineGroup;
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

/// Draws the Explorer tab. The scroll bar is always drawn, and thin; the style is set inside this
/// area only.
pub(crate) fn show(
    ui: &mut egui::Ui,
    m: &Model,
    out: &mut ExplorerOut,
    cmds: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    ui.scope(|ui| {
        ui.style_mut().spacing.scroll = egui::style::ScrollStyle::thin();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
                projects(ui, m, out);
                records(ui, m, cmds, acts);
                knowledge(ui, m);
            });
    });
}

/// The user's projects. The open project comes first, in mint, even when it is not in the saved
/// list (it is then not saved either). The other repositories are muted, missing or
/// not-a-repository folders in rose. A click on a repository asks to open it.
fn projects(ui: &mut egui::Ui, m: &Model, out: &mut ExplorerOut) {
    let n = m.project_scan.entries.len();
    let open_index = (0..n).find(|&i| m.project_is_open.get(i).copied().unwrap_or(false));
    // The open project is shown first even when it is not in the saved list; it counts as a row.
    let extra_open = open_index.is_none() && m.repo.is_some();
    let shown = n + usize::from(extra_open);
    if !section_band(
        ui,
        "explorer-projects",
        &format!("PROJECTS \u{b7} {shown}"),
        true,
    ) {
        return;
    }
    if let Some(i) = open_index {
        let e = &m.project_scan.entries[i];
        open_row(ui, &e.name, &e.path);
    } else if let Some(repo) = m.repo.as_deref() {
        open_row(ui, &folder_name(repo), repo);
    }
    if shown == 0 {
        // Wraps, so that the key to press is never cut off.
        ui.add(Label::new(muted("No projects in the list. Ctrl+O adds them.")).wrap());
    } else if n == 0 {
        // Only the open project is shown: the saved list is empty.
        ui.add(Label::new(muted("Ctrl+O adds more projects.")).wrap());
    }
    for (i, e) in m.project_scan.entries.iter().enumerate() {
        if open_index == Some(i) {
            continue;
        }
        let ok = e.health == Health::Repository;
        let dot = if ok { TEXT_3() } else { ROSE() };
        let mut row = TreeRow::new(&e.name);
        row.icon = Some((Icon::Projects, TEXT_3()));
        row.label_color = Some(if ok { TEXT_2() } else { TEXT_3() });
        row.dot = Some(dot);
        let r = tree_row(ui, row).on_hover_text(e.path.display().to_string());
        if r.clicked() && ok {
            out.open = Some(e.path.clone());
        }
    }
    let mut add = TreeRow::new("Add project");
    add.icon = Some((Icon::Plus, TEXT_3()));
    add.label_color = Some(ACCENT_TEXT());
    if tree_row(ui, add)
        .on_hover_text("pin a folder to the list (Ctrl+O)")
        .clicked()
    {
        out.add_project = true;
    }
}

/// The open project's row: mint dot, selection-coloured label, the full path on hover. It is
/// already open, so a click does nothing.
fn open_row(ui: &mut egui::Ui, name: &str, path: &Path) {
    let mut row = TreeRow::new(name);
    row.icon = Some((Icon::Projects, TEXT_3()));
    row.label_color = Some(TEXT());
    row.dot = Some(GREEN());
    tree_row(ui, row).on_hover_text(path.display().to_string());
}

/// The open project's records by kind (docs/SHELL.md S3). The band carries the project's name
/// and the record total; the tree is read on the worker, so it may still be on its way.
fn records(ui: &mut egui::Ui, m: &Model, cmds: &mut Vec<Command>, acts: &mut Vec<PanelAction>) {
    let Some(repo) = m.repo.as_deref() else {
        return;
    };
    // The band shows "RECORDS . 98" (the project's name is in the list above and would be cut
    // at the column's width); the accessible name keeps the project, as a hidden node.
    let name = folder_name(repo).to_uppercase();
    let (visible, full) = match &m.outline {
        Some((_, Ok(o))) => (
            format!("RECORDS \u{b7} {}", o.total),
            format!("{name} \u{b7} RECORDS \u{b7} {}", o.total),
        ),
        _ => ("RECORDS".to_string(), format!("{name} \u{b7} RECORDS")),
    };
    let top = ui.cursor().min;
    let open = section_band(ui, "explorer-records", &visible, true);
    let tag = egui::Rect::from_min_size(top, egui::vec2(1.0, 1.0));
    ui.interact(
        tag,
        ui.make_persistent_id("explorer-records-name"),
        Sense::hover(),
    )
    .widget_info(move || WidgetInfo::labeled(Role::Label, true, full.clone()));
    if !open {
        return;
    }
    match &m.outline {
        // Shown from the first frame until the tree arrives: it is asked for only after the
        // Queue and its base have answered, so it is not yet "pending" for a while.
        None => {
            ui.label(muted("reading records\u{2026}"));
        }
        Some((_, Err(e))) => {
            ui.label(RichText::new(format!("records: {e}")).color(ROSE()));
        }
        Some((_, Ok(o))) => {
            for g in &o.groups {
                group(ui, m, g, cmds, acts);
            }
        }
    }
}

/// One kind, a sub-band under the RECORDS band that folds; a record row is its kind icon, its id
/// and its title.
fn group(
    ui: &mut egui::Ui,
    m: &Model,
    g: &OutlineGroup,
    cmds: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    let n = g.items.len();
    let caption = format!("{} ({})", g.kind, n);
    // Folded per project: the fold state is kept under an id that names the project, so folding
    // `claims` in one repository leaves it as it was in another (REVIEW-SHELL3 SH3-11).
    let project = m.repo.as_deref().map(|p| p.display().to_string());
    let id = format!("explorer-group-{}-{}", project.unwrap_or_default(), g.kind);
    if !sub_band(ui, &id, &caption, n <= FOLD_OVER) {
        return;
    }
    for it in &g.items {
        let selected = m.ui.selected.as_deref() == Some(it.id.as_str());
        let r = if ui.available_width() < 235.0 {
            let mut row = TreeRow::new(&it.id);
            row.icon = Some((
                crate::widgets::kind_icon(&g.kind),
                crate::theme::kind_color(&g.kind),
            ));
            row.is_id = true;
            row.detail_below = Some(&it.title);
            row.detail_color = Some(TEXT_2());
            row.selected = selected;
            tree_row(ui, row).on_hover_text(&it.title)
        } else {
            record_row(ui, &g.kind, &it.id, &it.title, selected).on_hover_text(&it.title)
        };
        if r.clicked() {
            cmds.push(Command::Select(it.id.clone()));
        }
        if r.double_clicked() {
            acts.push(PanelAction::OpenRecord(it.id.clone()));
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
            Some(v.rows.iter().filter(|r| r.needs_author()).count()),
            Some(v.rows.iter().filter(|r| r.ready).count()),
        ),
        _ => (None, None),
    };
    knowledge_row(ui, "Needs author", author, AMBER(), Icon::Target);
    knowledge_row(ui, "Ready", ready, GREEN(), Icon::Check);
    if let Some(Err(e)) = base {
        ui.label(RichText::new("count unavailable").color(ROSE()))
            .on_hover_text(e);
    }
}

fn knowledge_row(ui: &mut egui::Ui, label: &str, count: Option<usize>, color: Color32, icon: Icon) {
    let mut row = TreeRow::new(label);
    row.icon = Some((icon, TEXT_3()));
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

fn folder_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(TEXT_3())
}
