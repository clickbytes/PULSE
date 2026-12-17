//! Shared drawing pieces for the panels (docs/THEME-COMPARE.md): the prototype's icons, section
//! bands and tree rows. Panels call these instead of styling widgets inline, so one change here
//! changes every panel.
use eframe::egui::{self, Color32, CornerRadius, Rect, RichText, Sense, Stroke};

use crate::theme::{
    size, ACCENT_LINE, BADGE_FILL, BADGE_TEXT, CAPTION, HOVER, LINE, MUTED, ROW_SELECTED, TEXT,
    TEXT_SELECTED, TEXT_STRONG, TREE_ICON,
};

/// Row height of trees and lists (a little under the prototype's 31 px, for density).
pub const ROW: f32 = 28.0;
/// Height of a section band.
pub const BAND: f32 = 31.0;
/// Space above a section band.
const BAND_GAP: f32 = 8.0;
const CHEVRON: f32 = 12.0;
const ICON: f32 = 15.0;
const ICON_GAP: f32 = 8.0;
/// Inner margin of every panel (docs/THEME-COMPARE.md section 3).
pub const PAD: i8 = 12;
pub use crate::theme::BAND_FILL;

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
        "task" => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M13.5 12a1.5 1.5 0 1 1-3 0 1.5 1.5 0 1 1 3 0",
        "question" => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1 .9-1 1.7M12 17v.5",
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

const TAB_ICON: f32 = 16.0;
const TAB_ICON_GAP: f32 = 6.0;
/// egui_dock 0.23's close button width (`Style::TAB_CLOSE_BUTTON_SIZE`, not public).
const TAB_CLOSE: f32 = 24.0;

/// A dock tab's title: room for the icon in front, and for the Queue the count after the name.
/// The count is laid out invisibly to reserve its room; `paint_tab` draws it as a badge.
pub fn tab_title(title: &str, badge: Option<usize>) -> egui::WidgetText {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        title,
        TAB_ICON + TAB_ICON_GAP,
        egui::TextFormat {
            font_id: crate::fonts::medium(size::BODY),
            color: Color32::PLACEHOLDER,
            valign: egui::Align::Center,
            ..Default::default()
        },
    );
    if let Some(n) = badge {
        job.append(
            &format!(" {n}"),
            8.0,
            egui::TextFormat {
                font_id: crate::fonts::semibold(size::BADGE),
                color: Color32::TRANSPARENT,
                valign: egui::Align::Center,
                ..Default::default()
            },
        );
    }
    job.into()
}

/// What `paint_tab` adds to one tab button.
pub struct TabMark<'a> {
    pub title: &'a str,
    pub icon: &'a str,
    pub badge: Option<usize>,
    pub closeable: bool,
    pub active: bool,
    pub focused: bool,
}

/// Paints over a tab egui_dock has drawn: the icon, the badge, the focused tab's top line and the
/// hairline to its right. It paints in the tab's own layer (so under dialogs and other windows),
/// clipped to the visible part of the tab.
pub fn paint_tab(ui: &mut egui::Ui, response: &egui::Response, mark: TabMark<'_>) {
    let rect = response.rect;
    let clip = response.interact_rect;
    if !clip.is_positive() || response.dragged() {
        return;
    }
    let mut ui = ui.new_child(
        egui::UiBuilder::new()
            .layer_id(response.layer_id)
            .max_rect(rect),
    );
    ui.set_clip_rect(clip);
    let p = ui.painter().clone();
    // The violet top line marks the tab with keyboard focus only; other active tabs keep their
    // lighter fill and bright text.
    if mark.focused {
        p.rect_filled(
            Rect::from_min_size(rect.min, egui::vec2(rect.width(), 2.0)),
            CornerRadius::ZERO,
            ACCENT_LINE,
        );
    }
    p.vline(rect.right() - 0.5, rect.y_range(), Stroke::new(1.0, LINE));

    // Where egui_dock centred the title: the tab without its close button.
    let close = if mark.closeable {
        TAB_CLOSE.min(rect.height())
    } else {
        0.0
    };
    let galley = tab_title(mark.title, mark.badge).into_galley(
        &ui,
        None,
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    let left = rect.center().x - close / 2.0 - galley.size().x / 2.0;
    let color = if mark.focused {
        ACCENT_LINE
    } else if mark.active {
        TEXT_STRONG
    } else {
        MUTED
    };
    let icon = Rect::from_center_size(
        egui::pos2(left + TAB_ICON / 2.0, rect.center().y),
        egui::Vec2::splat(TAB_ICON),
    );
    paint_icon(&ui, mark.icon, icon, color);
    if let Some(n) = mark.badge {
        let g = p.layout_no_wrap(
            n.to_string(),
            crate::fonts::semibold(size::BADGE),
            BADGE_TEXT,
        );
        let center = egui::pos2(left + galley.size().x - g.size().x / 2.0, rect.center().y);
        let w = (g.size().x + 10.0).max(size::BADGE_HEIGHT);
        let b = Rect::from_center_size(center, egui::vec2(w, size::BADGE_HEIGHT));
        p.rect_filled(b, CornerRadius::same(size::BADGE_RADIUS), BADGE_FILL);
        p.galley(center - g.size() / 2.0, g, BADGE_TEXT);
    }
}

/// The icon of a record kind (the kind directory, as in `pulse::view`).
pub fn kind_icon(kind: &str) -> &'static str {
    match kind {
        "claims" | "registry claim" => "target",
        "questions" => "question",
        "tasks" => "task",
        "decisions" => "branch",
        "sources" => "file",
        "iterations" => "clock",
        "absent" => "alert",
        _ => "grid",
    }
}

/// A count badge whose right edge is at `right`. Returns its width.
fn badge(p: &egui::Painter, right: f32, center_y: f32, n: &str) -> f32 {
    let g = p.layout_no_wrap(
        n.to_string(),
        crate::fonts::semibold(size::BADGE),
        BADGE_TEXT,
    );
    let w = (g.size().x + 10.0).max(size::BADGE_HEIGHT);
    let b = Rect::from_center_size(
        egui::pos2(right - w / 2.0, center_y),
        egui::vec2(w, size::BADGE_HEIGHT),
    );
    p.rect_filled(b, CornerRadius::same(size::BADGE_RADIUS), BADGE_FILL);
    p.galley(b.center() - g.size() / 2.0, g, BADGE_TEXT);
    w
}

/// Splits a caption that ends in a count, "PROJECTS \u{b7} 5" or "Waiting (9)".
fn split_count(caption: &str) -> (&str, Option<&str>) {
    let number = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    let split = caption
        .strip_suffix(')')
        .and_then(|c| c.rsplit_once(" ("))
        .or_else(|| caption.rsplit_once(" \u{b7} "));
    match split {
        Some((head, n)) if number(n) => (head, Some(n)),
        _ => (caption, None),
    }
}

/// Paints a band's caption from `left`, uppercase, with its count as a badge ending at `right`.
/// The accessible name is the caller's: it keeps the caption as written.
pub fn paint_caption(
    ui: &egui::Ui,
    p: &egui::Painter,
    left: f32,
    right: f32,
    center_y: f32,
    caption: &str,
) {
    let (head, count) = split_count(caption);
    let taken = count.map_or(0.0, |n| badge(p, right, center_y, n) + ICON_GAP);
    let galley = crate::theme::caption(&head.to_uppercase()).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        (right - left - taken).max(0.0),
        egui::TextStyle::Small,
    );
    p.galley(
        egui::pos2(left, center_y - galley.size().y / 2.0),
        galley,
        CAPTION,
    );
}

/// A full-width section band with a fold mark and a tracked caption, as the prototype's
/// "Projects · 5". Returns whether the section is open (the state persists by `id`).
pub fn section_band(ui: &mut egui::Ui, id: &str, caption: &str, default_open: bool) -> bool {
    let id = ui.make_persistent_id(id);
    let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(default_open);
    ui.add_space((BAND_GAP - ui.spacing().item_spacing.y).max(0.0));
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, BAND), Sense::click());
    let full = Rect::from_x_y_ranges(ui.max_rect().x_range().expand(PAD as f32), rect.y_range());
    let p = ui.painter().clone();
    p.rect_filled(
        full,
        CornerRadius::ZERO,
        if resp.hovered() { HOVER } else { BAND_FILL },
    );
    let chevron = Rect::from_center_size(
        egui::pos2(rect.left() + CHEVRON / 2.0, rect.center().y),
        egui::Vec2::splat(CHEVRON),
    );
    paint_icon(ui, if open { "down" } else { "chev" }, chevron, CAPTION);
    let left = rect.left() + CHEVRON + ICON_GAP;
    paint_caption(ui, &p, left, rect.right(), rect.center().y, caption);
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
    /// Set for a record id: the label is then monospace at `size::ID` in this colour (the kind's),
    /// as `id_label` draws it, and `label_color` is not used.
    pub id_color: Option<Color32>,
    /// The muted second part, cut at the edge.
    pub detail: Option<&'a str>,
    /// A right-hand count badge.
    pub count: Option<usize>,
    /// A right-hand status dot.
    pub dot: Option<Color32>,
    /// A right-hand status pill (text, colour), as `panels::pill` filled.
    pub pill: Option<(&'a str, Color32)>,
    pub selected: bool,
    pub indent: f32,
}

impl<'a> TreeRow<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            icon: None,
            label,
            label_color: None,
            id_color: None,
            detail: None,
            count: None,
            dot: None,
            pill: None,
            selected: false,
            indent: 0.0,
        }
    }
}

/// A full-width row of height `ROW`: hover and selection fill the panel's width, the selection with a 2 px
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
        let r = Rect::from_center_size(
            egui::pos2(x + ICON / 2.0, rect.center().y),
            egui::Vec2::splat(ICON),
        );
        paint_icon(ui, name, r, color);
        x += ICON + ICON_GAP;
    }
    let mut right = rect.right();
    if let Some((text, color)) = row.pill {
        let text_color = crate::panels::lighten(color);
        let g = p.layout_no_wrap(text.to_string(), crate::fonts::medium(11.0), text_color);
        let w = g.size().x + 16.0;
        let r = Rect::from_center_size(
            egui::pos2(right - w / 2.0, rect.center().y),
            egui::vec2(w, 18.0),
        );
        p.rect_filled(r, CornerRadius::same(9), color.gamma_multiply(0.2));
        p.galley(r.center() - g.size() / 2.0, g, text_color);
        right -= w + 8.0;
    }
    if let Some(c) = row.dot {
        p.circle_filled(egui::pos2(right - 6.0, rect.center().y), 3.0, c);
        right -= 16.0;
    }
    if let Some(n) = row.count {
        right -= badge(&p, right, rect.center().y, &n.to_string()) + 8.0;
    }
    let (font, label_color) = match row.id_color {
        Some(c) => (egui::FontId::monospace(size::ID), c),
        None => (
            crate::fonts::medium(size::ROW_LABEL),
            row.label_color
                .unwrap_or(if row.selected { TEXT_SELECTED } else { TEXT }),
        ),
    };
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

/// The prototype's primary button: full width, 35 px, accent fill that lightens on hover.
pub fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.scope(|ui| {
        let v = &mut ui.visuals_mut().widgets;
        for (w, fill) in [
            (&mut v.inactive, crate::theme::ACCENT),
            (&mut v.hovered, crate::theme::ACCENT_HOVER),
            (&mut v.active, crate::theme::ACCENT_HOVER),
        ] {
            w.weak_bg_fill = fill;
            w.bg_stroke = egui::Stroke::NONE;
            w.corner_radius = egui::CornerRadius::same(4);
            w.expansion = 0.0;
        }
        let label = egui::RichText::new(text).color(Color32::WHITE).strong();
        let size = egui::vec2(ui.available_width(), 35.0);
        ui.add_sized(size, egui::Button::new(label))
    })
    .inner
}

/// One choice of a small switch: soft (filled) when on, outlined when off.
pub fn toggle_button(ui: &mut egui::Ui, text: &str, on: bool) -> egui::Response {
    use crate::theme::{INPUT_LINE, SOFT_FILL, SOFT_TEXT};
    let (fill, line, color) = if on {
        (SOFT_FILL, SOFT_FILL, SOFT_TEXT)
    } else {
        (Color32::TRANSPARENT, INPUT_LINE, MUTED)
    };
    let resp = ui.add(
        egui::Button::new(RichText::new(text).color(color))
            .fill(fill)
            .stroke(Stroke::new(1.0, line)),
    );
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, text));
    resp
}

/// A record id as a link: monospace 12 in the kind's colour, pointing-hand cursor, the id as its
/// accessible name. The caller reacts to `clicked()`.
pub fn id_label(ui: &mut egui::Ui, id: &str, kind: &str) -> egui::Response {
    let text = RichText::new(id)
        .font(egui::FontId::monospace(crate::theme::size::ID))
        .color(crate::graph::kind_color(kind));
    let resp = ui
        .add(egui::Label::new(text).sense(Sense::click()))
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let name = id.to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
    resp
}

/// The one section caption of a panel: tracked uppercase, with the same space above and below.
/// The accessible name is the text as given.
pub fn section_caption(ui: &mut egui::Ui, text: &str) {
    use crate::theme::space;
    ui.add_space(space::S);
    let resp = ui.add(egui::Label::new(crate::theme::caption(
        &text.to_uppercase(),
    )));
    let name = text.to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, name.clone()));
    ui.add_space(space::XS);
}

/// A record in a list: the kind's icon, the id and the muted title. The accessible name is the id.
pub fn record_row(
    ui: &mut egui::Ui,
    kind: &str,
    id: &str,
    title: &str,
    selected: bool,
) -> egui::Response {
    let mut row = TreeRow::new(id);
    row.icon = Some((kind_icon(kind), crate::graph::kind_color(kind)));
    row.id_color = Some(crate::graph::kind_color(kind));
    row.detail = Some(title);
    row.selected = selected;
    tree_row(ui, row)
}

/// `record_row` with a right-aligned status pill: the status in its colour (`theme::status_color`),
/// or "missing" in rose when `status` is `Some("missing")`.
pub fn record_row_status(
    ui: &mut egui::Ui,
    kind: &str,
    id: &str,
    title: &str,
    selected: bool,
    status: Option<&str>,
) -> egui::Response {
    let mut row = TreeRow::new(id);
    row.icon = Some((kind_icon(kind), crate::graph::kind_color(kind)));
    row.id_color = Some(crate::graph::kind_color(kind));
    row.detail = Some(title);
    row.selected = selected;
    row.pill = status.map(|st| {
        let c = if st == "missing" {
            crate::theme::ROSE
        } else {
            crate::theme::status_color(st)
        };
        (st, c)
    });
    tree_row(ui, row)
}

/// A small neutral chip for a list value (a kind of data, a tag).
pub fn value_chip(ui: &mut egui::Ui, text: &str) -> egui::Response {
    use crate::theme::{INPUT, INPUT_LINE};
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), crate::fonts::medium(size::SMALL), MUTED);
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(galley.size().x + 14.0, 18.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(5), INPUT);
    p.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0, INPUT_LINE),
        egui::StrokeKind::Inside,
    );
    p.galley(rect.center() - galley.size() / 2.0, galley, MUTED);
    let name = text.to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, name.clone()));
    resp
}

/// Indent of a sub-section header.
const SUB_INDENT: f32 = 12.0;

/// A sub-section header inside a section: no fill, indented, a chevron, the caption in capitals
/// and its count (a trailing "(10)" or "\u{b7} 10") as a badge on the right. The accessible name
/// is `caption` as given. Returns whether it is open (persisted by `id`).
pub fn sub_band(ui: &mut egui::Ui, id: &str, caption: &str, default_open: bool) -> bool {
    let id = ui.make_persistent_id(id);
    let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(default_open);
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, ROW), Sense::click());
    let p = ui.painter().clone();
    let chevron = Rect::from_center_size(
        egui::pos2(rect.left() + SUB_INDENT + CHEVRON / 2.0, rect.center().y),
        egui::Vec2::splat(CHEVRON),
    );
    paint_icon(ui, if open { "down" } else { "chev" }, chevron, CAPTION);
    let left = rect.left() + SUB_INDENT + CHEVRON + ICON_GAP;
    paint_caption(ui, &p, left, rect.right(), rect.center().y, caption);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, caption));
    let open = if resp.clicked() { !open } else { open };
    ui.data_mut(|d| d.insert_temp(id, open));
    open
}

/// Every component in every state, on the panel background (docs/THEME.md T7). Drawn by
/// `theme::gallery` for the `gallery` snapshot.
pub fn gallery(ui: &mut egui::Ui) {
    let note = |ui: &mut egui::Ui, t: &str| {
        ui.label(RichText::new(t).size(size::SMALL).color(MUTED));
    };
    egui::Frame::new()
        .fill(crate::theme::PANEL)
        .inner_margin(egui::Margin::same(PAD))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            note(ui, "section_caption");
            section_caption(ui, "Research explorer");
            note(ui, "section_band open / closed");
            section_band(ui, "g-band-open", "PROJECTS \u{b7} 5", true);
            section_band(ui, "g-band-closed", "Waiting (9)", false);
            note(ui, "sub_band open / closed");
            sub_band(ui, "g-sub-open", "questions (10)", true);
            sub_band(ui, "g-sub-closed", "tasks (3)", false);
            note(ui, "tree_row normal / selected");
            let mut r = TreeRow::new("C-0012");
            r.icon = Some(("target", TREE_ICON));
            r.detail = Some("A claim title that is long enough to be cut at the edge of the panel");
            r.count = Some(4);
            tree_row(ui, r);
            let mut r = TreeRow::new("C-0013");
            r.icon = Some(("target", TREE_ICON));
            r.detail = Some("Selected row");
            r.selected = true;
            r.dot = Some(crate::theme::MINT);
            tree_row(ui, r);
            note(ui, "record_row per kind, id_label per kind");
            for (kind, id) in [
                ("claims", "C-0012"),
                ("questions", "Q-0003"),
                ("tasks", "T-0007"),
                ("decisions", "D-0001"),
                ("sources", "S-0002"),
                ("hypotheses", "H-0004"),
                ("findings", "F-0005"),
                ("conflicts", "X-0006"),
                ("experiments", "E-0008"),
            ] {
                record_row(ui, kind, id, "A record title", kind == "tasks");
            }
            note(ui, "record_row_status: withdrawn, missing");
            record_row_status(
                ui,
                "sources",
                "S-0009",
                "A withdrawn source",
                false,
                Some("withdrawn"),
            );
            record_row_status(ui, "sources", "S-0010", "", false, Some("missing"));
            ui.horizontal(|ui| {
                for (kind, id) in [
                    ("claims", "C-0012"),
                    ("questions", "Q-0003"),
                    ("tasks", "T-0007"),
                    ("decisions", "D-0001"),
                    ("sources", "S-0002"),
                    ("hypotheses", "H-0004"),
                    ("findings", "F-0005"),
                    ("conflicts", "X-0006"),
                    ("experiments", "E-0008"),
                ] {
                    id_label(ui, id, kind);
                }
            });
            note(ui, "value_chip");
            ui.horizontal(|ui| {
                for t in ["data", "model", "literature"] {
                    value_chip(ui, t);
                }
            });
            note(ui, "pills per status");
            ui.horizontal_wrapped(|ui| {
                for s in [
                    "open",
                    "proposed",
                    "reported",
                    "accepted",
                    "done",
                    "closed",
                    "withdrawn",
                    "rejected",
                    "contested",
                    "other",
                ] {
                    crate::panels::status_pill(ui, s);
                }
            });
            note(ui, "buttons");
            primary_button(ui, "Primary action");
            ui.horizontal(|ui| {
                toggle_button(ui, "On", true);
                toggle_button(ui, "Off", false);
            });
            note(ui, "badge");
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(60.0, 20.0), Sense::hover());
                let p = ui.painter().clone();
                badge(&p, rect.left() + 24.0, rect.center().y, "7");
                badge(&p, rect.left() + 60.0, rect.center().y, "128");
            });
            note(ui, "icons");
            ui.horizontal(|ui| {
                for name in [
                    "task", "question", "target", "branch", "file", "clock", "alert",
                ] {
                    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(18.0), Sense::hover());
                    paint_icon(ui, name, rect, TEXT);
                }
            });
        });
}
