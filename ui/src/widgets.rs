//! Shared drawing pieces for the panels (docs/THEME-COMPARE.md): the prototype's icons, section
//! bands and tree rows. Panels call these instead of styling widgets inline, so one change here
//! changes every panel.
#![allow(dead_code)] // until every panel uses these; removed at the end of the D-steps
use eframe::egui::{self, Color32, CornerRadius, Rect, RichText, Sense, Stroke};

use crate::theme::{ACCENT_LINE, CAPTION, HOVER, MUTED, ROW_SELECTED, TEXT, TEXT_STRONG};

/// Row height of trees and lists (the prototype's 31 px).
pub const ROW: f32 = 31.0;
/// Height of a section band.
pub const BAND: f32 = 28.0;
/// Inner margin of every panel (docs/THEME-COMPARE.md section 3).
pub const PAD: i8 = 12;
/// Band fill (`#252730`).
pub const BAND_FILL: Color32 = Color32::from_rgb(0x25, 0x27, 0x30);

/// The prototype's outline icons (prototypes/PULSE_SEED.html, `paths`): one SVG path each on a
/// 24 x 24 grid. Unknown names have none.
pub fn icon_path(name: &str) -> Option<&'static str> {
    Some(match name {
        "folder" => "M3 19V5h7l2 3h9v11Z",
        "code" => "M8 6l-6 6 6 6M16 6l6 6-6 6M14 3l-4 18",
        "chev" => "M9 5l7 7-7 7",
        "down" => "M5 9l7 7 7-7",
        "plus" => "M5 12h14M12 5v14",
        "check" => "M4 13l5 5L20 6",
        "play" => "M6 4l13 8-13 8Z",
        "search" => "M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0M16 16l6 6",
        "panel" => "M3 4h18v16H3ZM15 4v16",
        "x" => "M5 5l14 14M19 5L5 19",
        "file" => "M5 2h9l5 5v15H5ZM14 2v6h5M8 12h8M8 16h6",
        "term" => "M3 4h18v16H3ZM6 9l4 3-4 3M12 16h5",
        "enter" => "M20 5v10H4m6-6-6 6 6 6",
        "expand" => "M3 9V3h6M15 3h6v6M21 15v6h-6M9 21H3v-6",
        "voice" => "M3 10v4M7 6v12M11 2v20M15 8v8M19 5v14M23 10v4",
        "link" => "M12 8a3 3 0 1 0 0-6 3 3 0 1 0 0 6ZM5 22a3 3 0 1 0 0-6 3 3 0 1 0 0 6ZM19 22a3 3 0 1 0 0-6 3 3 0 1 0 0 6ZM12 8v4M5 16v-4h14v4",
        "flask" => "M9 3h6M10 3v7L4 20q0 1 2 1h12q2 0 2-1l-6-10V3M8 14h8",
        "cube" => "M12 2l9 5v10l-9 5-9-5V7ZM3 7l9 5 9-5M12 12v10",
        "alert" => "M12 3l10 18H2ZM12 9v5M12 17v1",
        "arrow" => "M3 12h17M14 6l6 6-6 6",
        "inbox" => "M2 14l4-10h12l4 10v6H2ZM2 14h6l2 3h4l2-3h6",
        "gear" => "M12 8a4 4 0 1 0 .1 0ZM12 2v2M12 20v2M2 12h2M20 12h2M5 5l2 2M17 17l2 2M5 19l2-2M17 7l2-2M20 12a8 8 0 1 0-16 0 8 8 0 1 0 16 0",
        "branch" => "M6 2v13m0 0a3 3 0 1 0 0 6 3 3 0 1 0 0-6ZM18 3a3 3 0 1 0 0 6 3 3 0 1 0 0-6ZM18 9q0 6-9 8",
        "grid" => "M3 3h7v7H3ZM14 3h7v7h-7ZM3 14h7v7H3ZM14 14h7v7h-7",
        "clock" => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 7v5l4 2",
        "target" => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0M12 1v5M12 18v5M1 12h5M18 12h5",
        "pause" => "M8 5v14M16 5v14",
        _ => return None,
    })
}

/// Paints icon `name` in `rect`, tinted `color`, with the prototype's 1.75 stroke.
pub fn paint_icon(ui: &egui::Ui, name: &str, rect: Rect, color: Color32) {
    let Some(d) = icon_path(name) else {
        return;
    };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="{d}"/></svg>"#
    );
    egui::Image::from_bytes(format!("bytes://pulse-icon-{name}.svg"), svg.into_bytes())
        .tint(color)
        .paint_at(ui, rect);
}

/// Allocates `size` and paints icon `name` there.
pub fn icon(ui: &mut egui::Ui, name: &str, size: f32, color: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    paint_icon(ui, name, rect, color);
    resp
}

/// The icon of a record kind (the kind directory, as in `pulse::view`).
pub fn kind_icon(kind: &str) -> &'static str {
    match kind {
        "claims" | "registry claim" => "target",
        "questions" => "search",
        "tasks" => "check",
        "decisions" => "branch",
        "sources" => "file",
        "iterations" => "clock",
        "absent" => "alert",
        _ => "grid",
    }
}

/// A full-width section band with a fold mark and a tracked caption, as the prototype's
/// "Projects · 5". Returns whether the section is open (the state persists by `id`).
pub fn section_band(ui: &mut egui::Ui, id: &str, caption: &str, default_open: bool) -> bool {
    let id = ui.make_persistent_id(id);
    let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(default_open);
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, BAND), Sense::click());
    let full = Rect::from_x_y_ranges(ui.max_rect().x_range().expand(PAD as f32), rect.y_range());
    let p = ui.painter();
    p.rect_filled(
        full,
        CornerRadius::ZERO,
        if resp.hovered() { HOVER } else { BAND_FILL },
    );
    let c = egui::pos2(rect.left() + 6.0, rect.center().y);
    let tri = if open {
        vec![
            c + egui::vec2(-4.0, -2.0),
            c + egui::vec2(4.0, -2.0),
            c + egui::vec2(0.0, 3.0),
        ]
    } else {
        vec![
            c + egui::vec2(-2.0, -4.0),
            c + egui::vec2(3.0, 0.0),
            c + egui::vec2(-2.0, 4.0),
        ]
    };
    p.add(egui::Shape::convex_polygon(tri, CAPTION, Stroke::NONE));
    let galley = crate::theme::caption(caption).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        width - 20.0,
        egui::TextStyle::Small,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 16.0, rect.center().y - galley.size().y / 2.0),
        galley,
        CAPTION,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, caption));
    let open = if resp.clicked() { !open } else { open };
    ui.data_mut(|d| d.insert_temp(id, open));
    open
}

/// What a tree row shows.
pub struct TreeRow<'a> {
    pub icon: Option<(&'a str, Color32)>,
    /// The short, bright part (an id or a name), in the medium weight.
    pub label: &'a str,
    pub label_color: Option<Color32>,
    /// The muted second part, cut at the edge.
    pub detail: Option<&'a str>,
    /// A right-hand count badge.
    pub count: Option<usize>,
    /// A right-hand status dot.
    pub dot: Option<Color32>,
    pub selected: bool,
    pub indent: f32,
}

impl<'a> TreeRow<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            icon: None,
            label,
            label_color: None,
            detail: None,
            count: None,
            dot: None,
            selected: false,
            indent: 0.0,
        }
    }
}

/// A 31 px full-width row: hover and selection fill the panel's width, the selection with a 2 px
/// accent edge. The accessible name is the label. Returns the click response.
pub fn tree_row(ui: &mut egui::Ui, row: TreeRow<'_>) -> egui::Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, ROW), Sense::click());
    let full = Rect::from_x_y_ranges(ui.max_rect().x_range().expand(PAD as f32), rect.y_range());
    let p = ui.painter().clone();
    if row.selected {
        p.rect_filled(full, CornerRadius::ZERO, ROW_SELECTED);
        p.rect_filled(
            Rect::from_min_size(full.left_top(), egui::vec2(2.0, full.height())),
            CornerRadius::ZERO,
            ACCENT_LINE,
        );
    } else if resp.hovered() {
        p.rect_filled(full, CornerRadius::ZERO, HOVER);
    }
    let mut x = rect.left() + row.indent;
    if let Some((name, color)) = row.icon {
        let r =
            Rect::from_center_size(egui::pos2(x + 8.0, rect.center().y), egui::vec2(16.0, 16.0));
        paint_icon(ui, name, r, color);
        x += 24.0;
    }
    let mut right = rect.right();
    if let Some(c) = row.dot {
        p.circle_filled(egui::pos2(right - 6.0, rect.center().y), 3.0, c);
        right -= 16.0;
    }
    if let Some(n) = row.count {
        let g = p.layout_no_wrap(
            n.to_string(),
            egui::FontId::proportional(11.0),
            Color32::from_rgb(0xcd, 0xd0, 0xdf),
        );
        let w = (g.size().x + 10.0).max(18.0);
        let b = Rect::from_center_size(
            egui::pos2(right - w / 2.0, rect.center().y),
            egui::vec2(w, 18.0),
        );
        p.rect_filled(
            b,
            CornerRadius::same(6),
            Color32::from_rgb(0x34, 0x36, 0x44),
        );
        p.galley(b.center() - g.size() / 2.0, g, Color32::WHITE);
        right -= w + 8.0;
    }
    let label_color = row
        .label_color
        .unwrap_or(if row.selected { TEXT_STRONG } else { TEXT });
    let font = crate::fonts::medium(13.0);
    let lg = p.layout_no_wrap(row.label.to_string(), font, label_color);
    let lw = lg.size().x;
    p.galley(
        egui::pos2(x, rect.center().y - lg.size().y / 2.0),
        lg,
        label_color,
    );
    x += lw + 8.0;
    if let Some(d) = row.detail {
        let avail = (right - x - 4.0).max(0.0);
        let job = egui::text::LayoutJob {
            wrap: egui::text::TextWrapping::truncate_at_width(avail),
            ..egui::text::LayoutJob::single_section(
                d.to_string(),
                egui::TextFormat::simple(egui::FontId::proportional(12.5), MUTED),
            )
        };
        let dg = ui.fonts_mut(|f| f.layout_job(job));
        p.galley(
            egui::pos2(x, rect.center().y - dg.size().y / 2.0),
            dg,
            MUTED,
        );
    }
    let label = row.label.to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
    let _ = RichText::new("");
    resp
}
