//! Shared drawing pieces for the panels (docs/THEME-COMPARE.md): the prototype's icons, section
//! bands and tree rows. Panels call these instead of styling widgets inline, so one change here
//! changes every panel.
use eframe::egui::{self, Color32, CornerRadius, Rect, RichText, Sense, Stroke};

use crate::fonts::Role;

use crate::theme::{
    size, ACCENT_SOFT, ACCENT_TEXT, HOVER, LINE, LINE_STRONG, RAISED, SELECTED, TEXT, TEXT_2,
    TEXT_3,
};

pub(crate) mod pager;

/// Reveal a control once when keyboard or accessibility focus enters it.
pub(crate) fn reveal_focus(response: egui::Response) -> egui::Response {
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
    response
}

const CHEVRON: f32 = 12.0;
const ICON: f32 = 16.0;
const ICON_GAP: f32 = 8.0;

/// Paints `icon` in `rect`, tinted `color`.
pub fn paint_icon(ui: &egui::Ui, icon: crate::icons::Icon, rect: Rect, color: Color32) {
    crate::icons::paint(ui, icon, rect, color);
}

const TAB_ICON: f32 = 16.0;
const TAB_ICON_GAP: f32 = 6.0;
/// egui_dock 0.23's close button width (`Style::TAB_CLOSE_BUTTON_SIZE`, not public).
const TAB_CLOSE: f32 = 24.0;

/// A dock tab's title: room for the icon in front, and for the Queue the count after the name.
/// The count is laid out invisibly to reserve its room; `paint_tab` draws it as a badge.
///
/// A record tab (its title is a record id) is set in the id style, medium. Its text is drawn by
/// `paint_tab` (which knows if the tab is active), so here it is transparent.
pub fn tab_title(title: &str, record: bool, badge: Option<usize>) -> egui::WidgetText {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        title,
        TAB_ICON + TAB_ICON_GAP,
        egui::TextFormat {
            font_id: if record {
                crate::fonts::id()
            } else {
                crate::fonts::font(Role::Button)
            },
            color: if record {
                Color32::TRANSPARENT
            } else {
                Color32::PLACEHOLDER
            },
            valign: egui::Align::Center,
            ..Default::default()
        },
    );
    if let Some(n) = badge {
        job.append(
            &format!(" {n}"),
            8.0,
            egui::TextFormat {
                font_id: crate::fonts::font(Role::Pill),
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
    pub icon: crate::icons::Icon,
    /// A record tab: its title is a record id, set in the id style.
    pub record: bool,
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
            ACCENT_TEXT(),
        );
    }
    p.vline(rect.right() - 0.5, rect.y_range(), Stroke::new(1.0, LINE()));

    // Where egui_dock centred the title: the tab without its close button.
    let close = if mark.closeable {
        TAB_CLOSE.min(rect.height())
    } else {
        0.0
    };
    let galley = tab_title(mark.title, mark.record, mark.badge).into_galley(
        &ui,
        None,
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    let left = rect.center().x - close / 2.0 - galley.size().x / 2.0;
    let color = if mark.focused || mark.active {
        TEXT()
    } else {
        TEXT_3()
    };
    let icon = Rect::from_center_size(
        egui::pos2(left + TAB_ICON / 2.0, rect.center().y),
        egui::Vec2::splat(TAB_ICON),
    );
    paint_icon(&ui, mark.icon, icon, color);
    if mark.record {
        let text_color = if mark.focused || mark.active {
            TEXT()
        } else {
            TEXT_2()
        };
        let g = p.layout_no_wrap(mark.title.to_string(), crate::fonts::id(), text_color);
        let at = egui::pos2(
            left + TAB_ICON + TAB_ICON_GAP,
            rect.center().y - g.size().y / 2.0,
        );
        p.galley(at, g, text_color);
    }
    if let Some(n) = mark.badge {
        let g = p.layout_no_wrap(n.to_string(), crate::fonts::font(Role::Pill), TEXT_3());
        let center = egui::pos2(left + galley.size().x - g.size().x / 2.0, rect.center().y);
        let w = (g.size().x + 10.0).max(size::BADGE_HEIGHT());
        let b = Rect::from_center_size(center, egui::vec2(w, size::BADGE_HEIGHT()));
        p.rect_filled(
            b,
            CornerRadius::same(crate::theme::radius::BADGE()),
            RAISED(),
        );
        p.galley(center - g.size() / 2.0, g, TEXT_3());
    }
}

/// The accessible name of a tab: its title, and a count as words ("Queue, 11 records"), not as a
/// number run into the title.
pub fn tab_name(title: &str, badge: Option<usize>) -> String {
    match badge {
        Some(1) => format!("{title}, 1 record"),
        Some(n) => format!("{title}, {n} records"),
        None => title.to_string(),
    }
}

/// Gives a tab button its accessible name and says whether it is the active tab of its region.
pub fn name_tab(ctx: &egui::Context, response: &egui::Response, name: String, active: bool) {
    ctx.accesskit_node_builder(response.id, |node| {
        node.set_label(name);
        node.set_selected(active);
    });
}

/// The icon of a record kind (the kind directory, as in `pulse::view`).
pub fn kind_icon(kind: &str) -> crate::icons::Icon {
    crate::icons::for_kind(kind)
}

/// The disclosure chevron of a tree row or section band: down when `open`, else right.
pub fn chevron_icon(open: bool) -> crate::icons::Icon {
    if open {
        crate::icons::Icon::ChevronDown
    } else {
        crate::icons::Icon::ChevronRight
    }
}

/// A count badge whose right edge is at `right`. Returns its width.
fn badge(p: &egui::Painter, right: f32, center_y: f32, n: &str) -> f32 {
    let g = p.layout_no_wrap(n.to_string(), crate::fonts::font(Role::Pill), TEXT_3());
    let w = (g.size().x + 10.0).max(size::BADGE_HEIGHT());
    let b = Rect::from_center_size(
        egui::pos2(right - w / 2.0, center_y),
        egui::vec2(w, size::BADGE_HEIGHT()),
    );
    p.rect_filled(
        b,
        CornerRadius::same(crate::theme::radius::BADGE()),
        RAISED(),
    );
    p.galley(b.center() - g.size() / 2.0, g, TEXT_3());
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
        TEXT_3(),
    );
}

/// A full-width section band with a fold mark and a tracked caption, as the prototype's
/// "Projects · 5". Returns whether the section is open (the state persists by `id`).
pub fn section_band(ui: &mut egui::Ui, id: &str, caption: &str, default_open: bool) -> bool {
    let id = ui.make_persistent_id(id);
    let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(default_open);
    ui.add_space((size::BAND_GAP() - ui.spacing().item_spacing.y).max(0.0));
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, size::BAND()), Sense::click());
    let full = Rect::from_x_y_ranges(ui.max_rect().x_range().expand(size::PAD()), rect.y_range());
    let p = ui.painter().clone();
    p.rect_filled(
        full,
        CornerRadius::ZERO,
        if resp.hovered() { HOVER() } else { RAISED() },
    );
    let chevron = Rect::from_center_size(
        egui::pos2(rect.left() + CHEVRON / 2.0, rect.center().y),
        egui::Vec2::splat(CHEVRON),
    );
    paint_icon(ui, chevron_icon(open), chevron, TEXT_3());
    let left = rect.left() + CHEVRON + ICON_GAP;
    paint_caption(ui, &p, left, rect.right(), rect.center().y, caption);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, caption));
    let open = if resp.clicked() { !open } else { open };
    ui.data_mut(|d| d.insert_temp(id, open));
    open
}

/// What a tree row shows.
pub struct TreeRow<'a> {
    pub icon: Option<(crate::icons::Icon, Color32)>,
    /// The short, bright part (an id or a name), in the medium weight.
    pub label: &'a str,
    pub label_color: Option<Color32>,
    /// Constrain a long title to the space before status and count indicators.
    pub truncate_label: bool,
    /// Set for a record id: the label is then drawn in the one id style of `id_label`
    /// (medium, strong text), and `label_color` is not used.
    pub is_id: bool,
    /// The muted second part, cut at the edge.
    pub detail: Option<&'a str>,
    /// A second, single-line title below an identifier row.
    pub detail_below: Option<&'a str>,
    /// The colour of `detail`; muted when unset.
    pub detail_color: Option<Color32>,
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
            truncate_label: false,
            is_id: false,
            detail: None,
            detail_below: None,
            detail_color: None,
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
    let detail_line = crate::fonts::font(Role::Small).size;
    let detail_top = size::ROW() * 0.72;
    let stacked_height = detail_top + detail_line + 6.0;
    let height = if row.detail_below.is_some() {
        stacked_height
    } else {
        size::ROW()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
    let full = Rect::from_x_y_ranges(ui.max_rect().x_range().expand(size::PAD()), rect.y_range());
    let p = ui.painter().clone();
    if row.selected {
        p.rect_filled(full, CornerRadius::ZERO, SELECTED());
        p.rect_filled(
            Rect::from_min_size(full.left_top(), egui::vec2(2.0, full.height())),
            CornerRadius::ZERO,
            ACCENT_TEXT(),
        );
    } else if resp.hovered() {
        p.rect_filled(full, CornerRadius::ZERO, HOVER());
    }
    // Keyboard focus is an outline, distinct from both the hover fill and selection fill.
    if resp.has_focus() {
        p.rect_stroke(
            full.shrink(1.0),
            CornerRadius::ZERO,
            egui::Stroke::new(1.0, ACCENT_TEXT()),
            egui::StrokeKind::Inside,
        );
    }
    let mut x = rect.left() + row.indent;
    if let Some((icon, color)) = row.icon {
        let line_center = if row.detail_below.is_some() {
            rect.top() + size::ROW() / 2.0
        } else {
            rect.center().y
        };
        let r = Rect::from_center_size(
            egui::pos2(x + ICON / 2.0, line_center),
            egui::Vec2::splat(ICON),
        );
        paint_icon(ui, icon, r, color);
        x += ICON + ICON_GAP;
    }
    let mut right = rect.right();
    if let Some((text, color)) = row.pill {
        let text_color = crate::panels::lighten(color);
        let g = p.layout_no_wrap(
            text.to_string(),
            crate::fonts::sized(Role::Pill, size::CAPTION()),
            text_color,
        );
        let w = g.size().x + 16.0;
        let r = Rect::from_center_size(
            egui::pos2(right - w / 2.0, rect.center().y),
            egui::vec2(w, size::PILL_HEIGHT()),
        );
        p.rect_filled(
            r,
            CornerRadius::same(crate::theme::radius::PILL()),
            color.gamma_multiply(0.2),
        );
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
    let (font, label_color) = if row.is_id {
        (id_font(), TEXT())
    } else {
        (
            crate::fonts::font(Role::Body),
            row.label_color.unwrap_or(TEXT()),
        )
    };
    let lg = if row.truncate_label {
        ui.fonts_mut(|fonts| {
            fonts.layout_job(egui::text::LayoutJob {
                wrap: egui::text::TextWrapping::truncate_at_width((right - x).max(0.0)),
                ..egui::text::LayoutJob::single_section(
                    row.label.to_owned(),
                    egui::TextFormat::simple(font, label_color),
                )
            })
        })
    } else {
        p.layout_no_wrap(row.label.to_string(), font, label_color)
    };
    let lw = lg.size().x;
    let label_y = if row.detail_below.is_some() {
        rect.top() + size::ROW() / 2.0 - lg.size().y / 2.0
    } else {
        rect.center().y - lg.size().y / 2.0
    };
    p.galley(egui::pos2(x, label_y), lg, label_color);
    x += lw + 8.0;
    if let Some(d) = row.detail {
        let avail = (right - x - 4.0).max(0.0);
        let job = egui::text::LayoutJob {
            wrap: egui::text::TextWrapping::truncate_at_width(avail),
            ..egui::text::LayoutJob::single_section(
                d.to_string(),
                egui::TextFormat::simple(
                    crate::fonts::font(Role::Small),
                    row.detail_color.unwrap_or(TEXT_3()),
                ),
            )
        };
        let dg = ui.fonts_mut(|f| f.layout_job(job));
        p.galley(
            egui::pos2(x, rect.center().y - dg.size().y / 2.0),
            dg,
            TEXT_3(),
        );
    }
    if let Some(d) = row.detail_below {
        let detail_x = rect.left() + row.indent + ICON + ICON_GAP;
        let detail_width = (right - detail_x - 4.0).max(0.0);
        let job = egui::text::LayoutJob {
            wrap: egui::text::TextWrapping::truncate_at_width(detail_width),
            ..egui::text::LayoutJob::single_section(
                d.to_owned(),
                egui::TextFormat::simple(
                    crate::fonts::font(Role::Small),
                    row.detail_color.unwrap_or(TEXT_2()),
                ),
            )
        };
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        p.galley(
            egui::pos2(detail_x, rect.top() + detail_top),
            galley,
            TEXT_2(),
        );
    }
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), row.selected, row.label)
    });
    reveal_focus(resp)
}

/// A full-width primary button; compact_primary_button uses the same styling at content width.
pub fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    primary_button_with_width(ui, text, None)
}

/// A content-width primary button, for compact action rows.
pub fn compact_primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    primary_button_with_width(ui, text, Some(0.0))
}

fn primary_button_with_width(
    ui: &mut egui::Ui,
    text: &str,
    min_width: Option<f32>,
) -> egui::Response {
    ui.scope(|ui| {
        let hover = ACCENT_SOFT().lerp_to_gamma(crate::theme::ACCENT(), 0.3);
        let v = &mut ui.visuals_mut().widgets;
        for (w, fill) in [
            (&mut v.inactive, ACCENT_SOFT()),
            (&mut v.hovered, hover),
            (&mut v.active, hover),
        ] {
            w.weak_bg_fill = fill;
            w.bg_stroke = egui::Stroke::NONE;
            w.corner_radius = egui::CornerRadius::same(crate::theme::radius::WIDGET());
            w.expansion = 0.0;
        }
        let label = egui::RichText::new(text)
            .font(crate::fonts::font(Role::Strong))
            .color(ACCENT_TEXT());
        let button = egui::Button::new(label).min_size(egui::vec2(
            min_width.unwrap_or_else(|| ui.available_width()),
            size::BUTTON_HEIGHT(),
        ));
        ui.add(button)
    })
    .inner
}

/// One choice of a small switch: soft (filled) when on, outlined when off.
pub fn toggle_button(ui: &mut egui::Ui, text: &str, on: bool) -> egui::Response {
    let (fill, line, color) = if on {
        (ACCENT_SOFT(), ACCENT_SOFT(), ACCENT_TEXT())
    } else {
        (Color32::TRANSPARENT, LINE_STRONG(), TEXT_3())
    };
    let resp = ui.add(
        egui::Button::new(RichText::new(text).color(color))
            .fill(fill)
            .stroke(Stroke::new(1.0, line)),
    );
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, text));
    resp
}

/// The one font of a record id everywhere (the theme's id role).
pub fn id_font() -> egui::FontId {
    crate::fonts::id()
}

/// Title of an opened record in the research workspace.
pub(crate) fn record_title(ui: &mut egui::Ui, title: &str) -> egui::Response {
    ui.heading(crate::theme::heading(title, crate::theme::size::TITLE()))
}

/// A focusable link that displays an identifier and copies its exact value.
/// The caller controls the visible label so a long value can be abbreviated.
pub(crate) fn copy_identifier(
    ui: &mut egui::Ui,
    label: impl Into<egui::WidgetText>,
    value: &str,
) -> egui::Response {
    let response = reveal_focus(ui.link(label).on_hover_text(value));
    if response.clicked() {
        ui.ctx().copy_text(value.to_owned());
    }
    response
}

/// A kind's icon in the kind's colour, `size` px square, as an inline widget.
pub fn kind_mark(ui: &mut egui::Ui, kind: &str, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::Vec2::splat(size), Sense::hover());
    paint_icon(ui, kind_icon(kind), rect, crate::theme::kind_color(kind));
    resp
}

/// A record id as a link in the one id style (medium, strong text; the kind's colour is only
/// on the icon before it), pointing-hand cursor, the id as its accessible name. The caller reacts
/// to `clicked()`. `kind` is not used for the colour.
pub fn id_label(ui: &mut egui::Ui, id: &str) -> egui::Response {
    let text = RichText::new(id).font(id_font()).color(TEXT());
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
    ui.add_space(space::M());
    let resp = ui.add(egui::Label::new(crate::theme::caption(
        &text.to_uppercase(),
    )));
    let name = text.to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, name.clone()));
    ui.add_space(space::S());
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
    row.icon = Some((kind_icon(kind), crate::theme::kind_color(kind)));
    row.detail_color = Some(crate::theme::TEXT_2());
    row.is_id = true;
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
    row.icon = Some((kind_icon(kind), crate::theme::kind_color(kind)));
    row.detail_color = Some(crate::theme::TEXT_2());
    row.is_id = true;
    row.detail = Some(title);
    row.selected = selected;
    row.pill = status.map(|st| {
        let c = if st == "missing" {
            crate::theme::ROSE()
        } else {
            crate::theme::status_color(st)
        };
        (st, c)
    });
    tree_row(ui, row)
}

/// A small neutral chip for a list value (a kind of data, a tag).
pub fn value_chip(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), crate::fonts::font(Role::Pill), TEXT_3());
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(galley.size().x + 14.0, size::PILL_HEIGHT()),
        Sense::hover(),
    );
    let p = ui.painter();
    p.rect_filled(
        rect,
        CornerRadius::same(crate::theme::radius::CHIP()),
        RAISED(),
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(crate::theme::radius::CHIP()),
        Stroke::new(1.0, LINE_STRONG()),
        egui::StrokeKind::Inside,
    );
    p.galley(rect.center() - galley.size() / 2.0, galley, TEXT_3());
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
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, size::ROW()), Sense::click());
    let p = ui.painter().clone();
    let chevron = Rect::from_center_size(
        egui::pos2(rect.left() + SUB_INDENT + CHEVRON / 2.0, rect.center().y),
        egui::Vec2::splat(CHEVRON),
    );
    paint_icon(ui, chevron_icon(open), chevron, TEXT_3());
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
        ui.label(RichText::new(t).size(size::SMALL()).color(TEXT_3()));
    };
    egui::Frame::new()
        .fill(crate::theme::PANEL())
        .inner_margin(egui::Margin::same(size::PAD() as i8))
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
            r.icon = Some((crate::icons::Icon::Target, TEXT_3()));
            r.detail = Some("A claim title that is long enough to be cut at the edge of the panel");
            r.count = Some(4);
            tree_row(ui, r);
            let mut r = TreeRow::new("C-0013");
            r.icon = Some((crate::icons::Icon::Target, TEXT_3()));
            r.detail = Some("Selected row");
            r.selected = true;
            r.dot = Some(crate::theme::GREEN());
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
            ui.horizontal_wrapped(|ui| {
                for (_kind, id) in [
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
                    id_label(ui, id);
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
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 8.0);
                for row in crate::icons::Icon::ALL.chunks(6) {
                    ui.horizontal(|ui| {
                        for &icon in row {
                            ui.vertical(|ui| {
                                ui.set_width(76.0);
                                let (rect, _) =
                                    ui.allocate_exact_size(egui::Vec2::splat(16.0), Sense::hover());
                                crate::icons::paint(ui, icon, rect, TEXT());
                                ui.label(
                                    RichText::new(icon.name())
                                        .size(size::CAPTION())
                                        .color(TEXT_3()),
                                );
                            });
                        }
                    });
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::Icon;

    #[test]
    fn a_tab_name_counts_in_words() {
        assert_eq!(tab_name("Queue", Some(11)), "Queue, 11 records");
        assert_eq!(tab_name("Queue", Some(1)), "Queue, 1 record");
        assert_eq!(tab_name("History", None), "History");
    }

    #[test]
    fn copy_identifier_copies_the_full_value_when_activated_by_keyboard() {
        let ctx = egui::Context::default();
        let short = "snapshot-123";
        let value = "snapshot-123-456-789";
        let mut idle = ctx.run_ui(Default::default(), |ui| {
            copy_identifier(ui, short, value).request_focus();
        });
        idle.textures_delta.clear();
        assert!(idle.platform_output.commands.is_empty());

        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut activated = ctx.run_ui(input, |ui| {
            copy_identifier(ui, short, value);
        });
        activated.textures_delta.clear();
        assert_eq!(
            activated.platform_output.commands,
            vec![egui::OutputCommand::CopyText(value.to_owned())]
        );
    }

    #[test]
    fn the_kind_lookup_gives_the_icon_of_the_kind() {
        assert_eq!(kind_icon("claims"), Icon::Claims);
        assert_eq!(kind_icon("claim"), Icon::Claims);
        assert_eq!(kind_icon("registry claim"), Icon::Claims);
        assert_eq!(kind_icon("questions"), Icon::Questions);
        assert_eq!(kind_icon("absent"), Icon::Alert);
        assert_eq!(kind_icon("something else"), Icon::Grid);
    }

    #[test]
    fn the_chevron_points_down_when_open_and_right_when_closed() {
        assert_eq!(chevron_icon(true), Icon::ChevronDown);
        assert_eq!(chevron_icon(false), Icon::ChevronRight);
    }

    #[test]
    fn paint_icon_draws_the_icon_it_is_given() {
        let ctx = egui::Context::default();
        let shapes = |f: &dyn Fn(&egui::Ui, Rect)| {
            let mut out = ctx.run_ui(Default::default(), |ui| {
                let rect = Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(16.0, 16.0));
                f(ui, rect);
            });
            out.textures_delta.clear();
            format!(
                "{:?}",
                out.shapes.iter().map(|s| &s.shape).collect::<Vec<_>>()
            )
        };
        let blank = shapes(&|_, _| {});
        let target = shapes(&|ui, r| paint_icon(ui, Icon::Target, r, TEXT()));
        assert_ne!(blank, target, "the icon draws something");
    }
}
