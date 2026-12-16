//! The Explorer tab: the left column of the prototype's "RESEARCH EXPLORER" (docs/SHELL.md S2, S3).
//! Three folding sections: the user's projects, the open project's records by kind, and the
//! knowledge counts. It only draws what `Model` holds. A click on a record becomes a
//! `Command::Select`; a click on a project or on "+ Add project" is a request in `ExplorerOut`,
//! which the shell acts on after the dock is drawn.
use crate::theme::{AMBER, MINT, MUTED, ROSE, SELECTION, SKY};
use crate::Model;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Label, Layout, Pos2, Rect, RichText, Role, Sense,
    Shape, Stroke, Vec2, WidgetInfo,
};
use pulse::command::Command;
use pulse::projects::Health;
use pulse::view::{OutlineGroup, OutlineItem, QueueRow};
use std::path::{Path, PathBuf};

/// A row of the lists, in points.
const ROW_H: f32 = 20.0;
/// The diameter of the project status dot.
const DOT: f32 = 7.0;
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
    ui.add_space(4.0);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            projects(ui, m, out);
            ui.add_space(8.0);
            records(ui, m, cmds);
            ui.add_space(8.0);
            knowledge(ui, m);
        });
}

/// A folding section: a small uppercase header with a painted fold mark.
fn section(
    ui: &mut egui::Ui,
    salt: &str,
    title: &str,
    default_open: bool,
    body: impl FnOnce(&mut egui::Ui),
) {
    egui::CollapsingHeader::new(crate::theme::caption(title))
        .id_salt(salt)
        .default_open(default_open)
        .icon(fold_icon)
        .show(ui, body);
}

/// The fold mark, drawn with the painter because the font has no arrow glyphs: a triangle that
/// points right when closed (openness 0) and down when open (openness 1).
fn fold_icon(ui: &mut egui::Ui, openness: f32, response: &egui::Response) {
    let c = response.rect.center();
    let t = openness.clamp(0.0, 1.0);
    let (dx, dy) = (1.0 - t, t);
    let len = (dx * dx + dy * dy).sqrt();
    let d = Vec2::new(dx / len, dy / len);
    let across = Vec2::new(-d.y, d.x);
    let s = 4.0;
    let base = c - d * (s * 0.6);
    let points = vec![
        c + d * s,
        base + across * (s * 0.8),
        base - across * (s * 0.8),
    ];
    ui.painter()
        .add(Shape::convex_polygon(points, MUTED, Stroke::NONE));
}

/// The user's projects: the open one in mint, other repositories in muted, missing or
/// not-a-repository folders in rose. A click on a repository asks to open it.
fn projects(ui: &mut egui::Ui, m: &Model, out: &mut ExplorerOut) {
    let n = m.project_scan.entries.len();
    section(
        ui,
        "explorer-projects",
        &format!("PROJECTS \u{b7} {n}"),
        true,
        |ui| {
            if m.project_scan.entries.is_empty() {
                ui.label(muted("No projects in the list. Ctrl+O adds them."));
            }
            for (i, e) in m.project_scan.entries.iter().enumerate() {
                let here = m.project_is_open.get(i).copied().unwrap_or(false);
                let ok = e.health == Health::Repository;
                let color = if here {
                    SELECTION
                } else if ok {
                    Color32::WHITE
                } else {
                    MUTED
                };
                let mut name = RichText::new(&e.name).color(color);
                if here {
                    name = name.strong();
                }
                let dot = if here {
                    MINT
                } else if ok {
                    MUTED
                } else {
                    ROSE
                };
                let (row, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::hover());
                let text_rect =
                    Rect::from_min_max(row.min, Pos2::new(row.right() - DOT - 8.0, row.bottom()));
                let r = ui
                    .put(text_rect, Label::new(name).truncate().sense(Sense::click()))
                    .on_hover_text(e.path.display().to_string());
                ui.painter().circle_filled(
                    Pos2::new(row.right() - DOT / 2.0, row.center().y),
                    DOT / 2.0,
                    dot,
                );
                if r.clicked() && ok && !here {
                    out.open = Some(e.path.clone());
                }
            }
            ui.add_space(2.0);
            let add = Label::new(RichText::new("+ Add project").color(SKY)).sense(Sense::click());
            if ui
                .add(add)
                .on_hover_text("pin a folder to the list (Ctrl+O)")
                .clicked()
            {
                out.add_project = true;
            }
        },
    );
}

/// The open project's records by kind (docs/SHELL.md S3). The header carries the project's name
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
    section(ui, "explorer-records", &title, true, |ui| {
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
    });
}

/// One kind, folding; a record row is its id (its own label) and its title.
fn group(ui: &mut egui::Ui, m: &Model, g: &OutlineGroup, cmds: &mut Vec<Command>) {
    let n = g.items.len();
    egui::CollapsingHeader::new(format!("{} ({})", g.kind, n))
        .id_salt(("outline", &g.kind))
        .default_open(n <= FOLD_OVER)
        .icon(fold_icon)
        .show(ui, |ui| {
            for it in &g.items {
                item(ui, m, it, cmds);
            }
        });
}

/// A record row: "ID · title". The id is monospace and clickable; the title is cut at the
/// panel's edge and shows in full on hover. The selected record has a SELECTION band.
fn item(ui: &mut egui::Ui, m: &Model, it: &OutlineItem, cmds: &mut Vec<Command>) {
    let selected = m.ui.selected.as_deref() == Some(it.id.as_str());
    let band = ui.painter().add(Shape::Noop);
    let row = ui.horizontal(|ui| {
        let id = RichText::new(&it.id)
            .monospace()
            .color(if selected { SELECTION } else { SKY });
        if ui.add(Label::new(id).sense(Sense::click())).clicked() {
            cmds.push(Command::Select(it.id.clone()));
        }
        let title = RichText::new(format!("\u{b7} {}", it.title)).color(MUTED);
        let r = ui
            .add(Label::new(title).truncate().sense(Sense::click()))
            .on_hover_text(&it.title);
        if r.clicked() {
            cmds.push(Command::Select(it.id.clone()));
        }
    });
    // A full-width band, as the prototype's tree: hover in the hover fill, the selection in the
    // selected-row fill with a 2 px accent edge.
    let mut rect = row.response.rect.expand2(egui::vec2(0.0, 2.0));
    rect.set_left(ui.max_rect().left() - 4.0);
    rect.set_right(ui.max_rect().right());
    let hovered = ui.rect_contains_pointer(rect);
    if selected || hovered {
        let fill = if selected {
            crate::theme::ROW_SELECTED
        } else {
            crate::theme::HOVER
        };
        let mut shapes = vec![Shape::rect_filled(rect, CornerRadius::ZERO, fill)];
        if selected {
            let edge = egui::Rect::from_min_size(rect.left_top(), egui::vec2(2.0, rect.height()));
            shapes.push(Shape::rect_filled(
                edge,
                CornerRadius::ZERO,
                crate::theme::ACCENT_LINE,
            ));
        }
        ui.painter().set(band, Shape::Vec(shapes));
    }
}

/// Knowledge: the two counts of the Queue's chips, taken from the unfiltered queue (`base`), so a
/// filter in the Queue does not change them.
fn knowledge(ui: &mut egui::Ui, m: &Model) {
    section(ui, "explorer-knowledge", "KNOWLEDGE", true, |ui| {
        let base = m.base.as_ref().map(|(_, a)| a);
        let (author, ready) = match base {
            Some(Ok(v)) => (
                Some(v.rows.iter().filter(|r| needs_author(r)).count()),
                Some(v.rows.iter().filter(|r| r.ready).count()),
            ),
            _ => (None, None),
        };
        knowledge_row(ui, "Needs author", author, AMBER);
        knowledge_row(ui, "Ready", ready, MINT);
        if let Some(Err(e)) = base {
            ui.label(RichText::new("count unavailable").color(ROSE))
                .on_hover_text(e);
        }
    });
}

fn knowledge_row(ui: &mut egui::Ui, label: &str, count: Option<usize>, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(color));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let text = count.map_or_else(|| "?".to_string(), |n| n.to_string());
            badge(ui, text, color);
        });
    });
}

/// A small rounded badge with a count, drawn with the painter.
fn badge(ui: &mut egui::Ui, text: String, color: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.clone(), FontId::proportional(11.0), color);
    let size = Vec2::new((galley.size().x + 12.0).max(20.0), 16.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(8),
        color.gamma_multiply(0.18),
        Stroke::new(1.0, color),
        egui::StrokeKind::Inside,
    );
    let at = rect.center() - galley.size() / 2.0;
    painter.galley(at, galley, color);
    let label = text.clone();
    response.widget_info(move || WidgetInfo::labeled(Role::Label, true, label.clone()));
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
