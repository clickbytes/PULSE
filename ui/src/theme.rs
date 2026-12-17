//! Look: the colour and type tokens. Every colour and size in the crate comes from here.
use eframe::egui::{self, Color32, CornerRadius, FontId, TextStyle};

// Surfaces: four layers (chrome, panel, raised, overlay) on one hue, separated by hairlines.
pub const CHROME: Color32 = Color32::from_rgb(0x11, 0x12, 0x18);
pub const PANEL: Color32 = Color32::from_rgb(0x18, 0x19, 0x1f);
pub const RAISED: Color32 = Color32::from_rgb(0x21, 0x22, 0x29);
pub const OVERLAY: Color32 = Color32::from_rgb(0x2a, 0x2b, 0x31);
pub const HOVER: Color32 = Color32::from_rgb(0x2c, 0x2d, 0x34);
pub const SELECTED: Color32 = Color32::from_rgb(0x2b, 0x27, 0x40);
pub const LINE: Color32 = Color32::from_rgb(0x31, 0x32, 0x39);
pub const LINE_STRONG: Color32 = Color32::from_rgb(0x41, 0x42, 0x49);
// Text levels.
pub const TEXT: Color32 = Color32::from_rgb(0xe6, 0xe7, 0xf0);
pub const TEXT_2: Color32 = Color32::from_rgb(0xbc, 0xbd, 0xc6);
pub const TEXT_3: Color32 = Color32::from_rgb(0x93, 0x95, 0x9d);
pub const TEXT_DISABLED: Color32 = Color32::from_rgb(0x62, 0x63, 0x6a);
// Accent: violet means interaction only.
pub const ACCENT: Color32 = Color32::from_rgb(0x6b, 0x50, 0xc2);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0xbc, 0xb3, 0xfa);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x33, 0x2c, 0x54);
// Status colours: used for statuses and nothing else.
pub const GREEN: Color32 = Color32::from_rgb(0x63, 0xd1, 0x8f);
pub const ROSE: Color32 = Color32::from_rgb(0xff, 0x90, 0x9a);
pub const AMBER: Color32 = Color32::from_rgb(0xe6, 0xac, 0x3d);
// Record kinds, on the icon only; iterations use `TEXT_3`. `kind_color` is the one mapping.
pub const KIND_CLAIMS: Color32 = Color32::from_rgb(0xd3, 0xae, 0xe4);
pub const KIND_QUESTIONS: Color32 = Color32::from_rgb(0x99, 0xc1, 0xf4);
pub const KIND_TASKS: Color32 = Color32::from_rgb(0x77, 0xcf, 0xcf);
pub const KIND_SOURCES: Color32 = Color32::from_rgb(0xa6, 0xca, 0x93);
pub const KIND_DECISIONS: Color32 = Color32::from_rgb(0xde, 0xb6, 0x7f);
pub const KIND_CONFLICTS: Color32 = Color32::from_rgb(0xef, 0xa8, 0xac);

// Aliases for the old names, removed in wave 2.
pub const BG: Color32 = CHROME;
pub const RAIL: Color32 = CHROME;
pub const HEADER: Color32 = CHROME;
pub const TABSTRIP: Color32 = CHROME;
pub const CANVAS: Color32 = CHROME;
pub const STATUS_BAR: Color32 = CHROME;
pub const TAB_ACTIVE: Color32 = PANEL;
pub const TREE: Color32 = PANEL;
pub const INSPECTOR: Color32 = PANEL;
pub const CARD: Color32 = RAISED;
pub const INPUT: Color32 = RAISED;
pub const BAND_FILL: Color32 = RAISED;
pub const BADGE_FILL: Color32 = RAISED;
pub const RAIL_ACTIVE: Color32 = RAISED;
pub const ROW_SELECTED: Color32 = SELECTED;
pub const INPUT_LINE: Color32 = LINE_STRONG;
pub const TEXT_STRONG: Color32 = TEXT;
pub const TEXT_SELECTED: Color32 = TEXT;
pub const TEXT_SECONDARY: Color32 = TEXT_2;
pub const BADGE_TEXT: Color32 = TEXT_2;
pub const CAPTION: Color32 = TEXT_3;
pub const MUTED: Color32 = TEXT_3;
pub const RAIL_ICON: Color32 = TEXT_3;
pub const TREE_ICON: Color32 = TEXT_3;
pub const ACCENT_LINE: Color32 = ACCENT_TEXT;
pub const SELECTION: Color32 = ACCENT_TEXT;
pub const LINK: Color32 = ACCENT_TEXT;
pub const SOFT_TEXT: Color32 = ACCENT_TEXT;
pub const RAIL_EDGE: Color32 = ACCENT_TEXT;
pub const SOFT_FILL: Color32 = ACCENT_SOFT;
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x7b, 0x61, 0xd4);
pub const MINT: Color32 = GREEN;
pub const SKY: Color32 = KIND_QUESTIONS;
pub const KIND_CLAIM: Color32 = KIND_CLAIMS;
pub const KIND_HYPOTHESIS: Color32 = KIND_CLAIMS;
pub const KIND_FINDING: Color32 = KIND_SOURCES;
pub const KIND_CONFLICT: Color32 = KIND_CONFLICTS;
pub const KIND_SOURCE: Color32 = KIND_SOURCES;
pub const KIND_EXPERIMENT: Color32 = KIND_DECISIONS;
pub const STATUS_OPEN: Color32 = TEXT_3;
pub const STATUS_PROPOSED: Color32 = AMBER;
pub const STATUS_CONTESTED: Color32 = ROSE;

/// The colour of a status pill (its fill is a dark tint of it, its text a paler one).
pub fn status_color(status: &str) -> Color32 {
    match status {
        "open" => TEXT_3,
        "proposed" => AMBER,
        "reported" | "accepted" | "done" | "closed" => GREEN,
        "withdrawn" | "rejected" | "retracted" | "contested" => ROSE,
        _ => TEXT_3,
    }
}

/// The colour of a record kind (plural or singular word). Kinds only the graph uses take the
/// colour of their family.
pub fn kind_color(kind: &str) -> Color32 {
    match kind {
        "claims" | "claim" | "registry claim" | "hypotheses" | "hypothesis" => KIND_CLAIMS,
        "questions" | "question" => KIND_QUESTIONS,
        "tasks" | "task" => KIND_TASKS,
        "sources" | "source" | "datasets" | "dataset" | "findings" | "finding" => KIND_SOURCES,
        "decisions" | "decision" | "experiments" | "experiment" => KIND_DECISIONS,
        "conflicts" | "conflict" => KIND_CONFLICTS,
        "absent" => ROSE,
        _ => TEXT_3,
    }
}

/// Draws the palette: every token with its name, for the `palette` snapshot test.
#[doc(hidden)]
pub fn palette_gallery(ui: &mut egui::Ui) {
    apply(ui.ctx());
    let surfaces = [
        ("CHROME", CHROME),
        ("PANEL", PANEL),
        ("RAISED", RAISED),
        ("OVERLAY", OVERLAY),
        ("HOVER", HOVER),
        ("SELECTED", SELECTED),
    ];
    let paint_text = |ui: &egui::Ui, at: egui::Pos2, text: &str, font: FontId, color: Color32| {
        ui.painter()
            .text(at, egui::Align2::LEFT_CENTER, text, font, color)
    };
    ui.painter()
        .rect_filled(ui.max_rect(), CornerRadius::ZERO, PANEL);
    ui.add_space(space::S);
    ui.label(caption("SURFACES AND TEXT"));
    for (name, fill) in surfaces {
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
        let y = rect.center().y;
        let mut x = rect.left() + space::S;
        paint_text(
            ui,
            egui::pos2(x, y),
            name,
            crate::fonts::semibold(size::SMALL),
            TEXT,
        );
        x += 80.0;
        for (label, color) in [
            ("TEXT", TEXT),
            ("TEXT_2", TEXT_2),
            ("TEXT_3", TEXT_3),
            ("DISABLED", TEXT_DISABLED),
        ] {
            let r = paint_text(
                ui,
                egui::pos2(x, y),
                label,
                FontId::proportional(size::BODY),
                color,
            );
            x += r.width() + space::M;
        }
    }
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 18.0), egui::Sense::hover());
    let mut x = rect.left() + space::S;
    for (name, color) in [("LINE", LINE), ("LINE_STRONG", LINE_STRONG)] {
        let sw = egui::Rect::from_min_size(egui::pos2(x, rect.top() + 6.0), egui::vec2(48.0, 2.0));
        ui.painter().rect_filled(sw, CornerRadius::ZERO, color);
        let r = paint_text(
            ui,
            egui::pos2(x + 54.0, rect.center().y),
            name,
            FontId::proportional(size::SMALL),
            TEXT_3,
        );
        x += 54.0 + r.width() + space::L;
    }
    ui.add_space(space::S);
    ui.label(caption("ACCENT"));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::hover());
    let mut x = rect.left() + space::S;
    for (name, fill, fg) in [
        ("ACCENT", ACCENT, TEXT),
        ("ACCENT_SOFT", ACCENT_SOFT, ACCENT_TEXT),
        ("SELECTED", SELECTED, ACCENT_TEXT),
    ] {
        let r = egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(112.0, 26.0));
        ui.painter().rect_filled(r, CornerRadius::same(4), fill);
        paint_text(
            ui,
            egui::pos2(x + 8.0, rect.center().y),
            name,
            crate::fonts::medium(size::BODY),
            fg,
        );
        x += 120.0;
    }
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), egui::Sense::hover());
    paint_text(
        ui,
        egui::pos2(rect.left() + space::S, rect.center().y),
        "ACCENT_TEXT: links, focus line, active rail icon",
        FontId::proportional(size::BODY),
        ACCENT_TEXT,
    );
    ui.add_space(space::S);
    ui.label(caption("STATUS"));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::hover());
    let mut x = rect.left() + space::S;
    for status in ["open", "proposed", "reported", "rejected"] {
        let color = status_color(status);
        let galley = ui.painter().layout_no_wrap(
            status.to_owned(),
            crate::fonts::medium(size::SMALL),
            color,
        );
        let pill = egui::Rect::from_min_size(
            egui::pos2(x, rect.top() + 2.0),
            galley.size() + egui::vec2(16.0, 4.0),
        );
        ui.painter().rect_filled(
            pill,
            CornerRadius::same(size::BADGE_RADIUS),
            color.gamma_multiply(0.2),
        );
        ui.painter()
            .galley(pill.center() - galley.size() / 2.0, galley, color);
        x = pill.right() + space::S;
    }
    ui.add_space(space::S);
    ui.label(caption("KINDS (ICON COLOUR)"));
    for chunk in [
        ["claims", "questions", "tasks"],
        ["sources", "decisions", "conflicts"],
    ] {
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), egui::Sense::hover());
        let mut x = rect.left() + space::S;
        for kind in chunk {
            ui.painter()
                .circle_filled(egui::pos2(x + 6.0, rect.center().y), 6.0, kind_color(kind));
            let r = paint_text(
                ui,
                egui::pos2(x + 18.0, rect.center().y),
                kind,
                FontId::proportional(size::BODY),
                TEXT,
            );
            x += 18.0 + r.width() + space::L;
        }
    }
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), egui::Sense::hover());
    ui.painter().circle_filled(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        6.0,
        kind_color("iterations"),
    );
    paint_text(
        ui,
        egui::pos2(rect.left() + 26.0, rect.center().y),
        "iterations",
        FontId::proportional(size::BODY),
        TEXT,
    );
    ui.add_space(space::S);
    ui.label(caption("TYPE SCALE"));
    for (text, font) in [
        ("Caption 11 SEMIBOLD", crate::fonts::semibold(size::CAPTION)),
        ("Small 12 MEDIUM", crate::fonts::medium(size::SMALL)),
        ("Body 13 REGULAR", FontId::proportional(size::BODY)),
        ("Title 16 SEMIBOLD", crate::fonts::semibold(size::TITLE)),
    ] {
        ui.label(egui::RichText::new(text).font(font).color(TEXT));
    }
    ui.add_space(space::S);
    ui.label(
        egui::RichText::new("mono: a1b2c3d src/main.rs")
            .font(FontId::monospace(size::BODY))
            .color(TEXT_2),
    );
}

/// Draws the component gallery (docs/THEME.md T7), for the `gallery` snapshot test.
#[doc(hidden)]
pub fn gallery(ui: &mut egui::Ui) {
    apply(ui.ctx());
    crate::widgets::gallery(ui);
}

pub fn apply(ctx: &egui::Context) {
    let flag = egui::Id::unique("pulse-themed");
    if ctx.data(|d| d.get_temp::<bool>(flag)).is_some() {
        return;
    }
    crate::fonts::install(ctx);
    // SVG icons (the rail) load through egui_extras.
    egui_extras::install_image_loaders(ctx);
    ctx.data_mut(|d| d.insert_temp(flag, true));
    // A character no font has draws a box; it never panics (kittest would otherwise panic).
    ctx.set_missing_glyph_policy(egui::epaint::text::MissingGlyphPolicy::Tofu);
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = OVERLAY;
    v.window_stroke = egui::Stroke::new(1.0, LINE_STRONG);
    v.window_corner_radius = CornerRadius::same(9);
    v.window_shadow = egui::Shadow {
        offset: [0, 16],
        blur: 48,
        spread: 0,
        color: Color32::from_black_alpha(150),
    };
    v.popup_shadow = egui::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(110),
    };
    v.extreme_bg_color = RAISED;
    v.faint_bg_color = RAISED;
    // Widgets: flat fills on the tinted greys, a violet press, pale text.
    v.widgets.inactive.bg_fill = RAISED;
    v.widgets.inactive.weak_bg_fill = RAISED;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, LINE_STRONG);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, TEXT);
    v.widgets.hovered.bg_fill = HOVER;
    v.widgets.hovered.weak_bg_fill = HOVER;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, LINE_STRONG);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, TEXT);
    v.widgets.active.bg_fill = SELECTED;
    v.widgets.active.weak_bg_fill = SELECTED;
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT_TEXT);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0, TEXT);
    v.widgets.open.weak_bg_fill = SELECTED;
    v.selection.bg_fill = SELECTED;
    v.selection.stroke = egui::Stroke::new(1.0, TEXT);
    v.hyperlink_color = ACCENT_TEXT;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, LINE);
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT);
    let r = CornerRadius::same(4);
    v.widgets.noninteractive.corner_radius = r;
    v.widgets.inactive.corner_radius = r;
    v.widgets.hovered.corner_radius = r;
    v.widgets.active.corner_radius = r;
    v.widgets.open.corner_radius = r;
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        // One spacing scale (`space`) and one type scale (`size`) for every panel.
        s.spacing.item_spacing = egui::vec2(space::S, space::XS + 2.0);
        s.spacing.button_padding = egui::vec2(space::M - 2.0, space::XS);
        s.spacing.interact_size.y = 24.0;
        s.spacing.icon_spacing = space::XS + 2.0;
        s.spacing.window_margin = egui::Margin::same(space::L as i8);
        s.spacing.menu_margin = egui::Margin::same(space::S as i8);
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(size::BODY));
        s.text_styles
            .insert(TextStyle::Monospace, FontId::monospace(size::BODY));
        s.text_styles
            .insert(TextStyle::Button, crate::fonts::medium(size::BODY));
        s.text_styles
            .insert(TextStyle::Small, FontId::proportional(size::SMALL));
        s.text_styles
            .insert(TextStyle::Heading, crate::fonts::semibold(size::TITLE));
    });
}

/// The spacing scale (docs/THEME-COMPARE.md section 3): every margin and gap is one of these.
pub mod space {
    pub const XS: f32 = 4.0;
    pub const S: f32 = 8.0;
    pub const M: f32 = 12.0;
    pub const L: f32 = 16.0;
    pub const XL: f32 = 24.0;
}

/// The type scale, in points.
pub mod size {
    /// Tracked uppercase captions (semibold).
    pub const CAPTION: f32 = 11.0;
    /// Pills, badges, chips, hints (medium).
    pub const SMALL: f32 = 12.0;
    /// Text, rows, buttons, ids.
    pub const BODY: f32 = 13.0;
    /// The Inspector's record title, dialog titles (semibold).
    pub const TITLE: f32 = 16.0;
    // Aliases for the old names, removed in wave 2.
    pub const ROW_LABEL: f32 = BODY;
    pub const SECTION: f32 = BODY;
    pub const BADGE: f32 = SMALL;
    pub const DISPLAY: f32 = TITLE;
    pub const ID: f32 = BODY;
    /// Count badges: their box height and corner radius.
    pub const BADGE_HEIGHT: f32 = 18.0;
    pub const BADGE_RADIUS: u8 = 6;
    /// Line height of running text, as a factor of the font size.
    pub const LEADING: f32 = 1.5;
}

/// Running text (a statement, a body, a description): body size at 1.5 line height, wrapped to
/// the available width, in `color`. egui's default leading is about 1.2, which reads cramped.
pub fn paragraph(text: &str, color: Color32) -> egui::WidgetText {
    leaded(text, color, size::LEADING)
}

/// `paragraph` with its own line height factor.
pub fn leaded(text: &str, color: Color32, leading: f32) -> egui::WidgetText {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: FontId::proportional(size::BODY),
            color,
            line_height: Some(size::BODY * leading),
            ..Default::default()
        },
    );
    job.into()
}

/// The dock's chrome (docs/THEME.md T3): square tabs on a dark strip, the active tab lighter
/// (its top line and the tab icons are `widgets::paint_tab`), the focused one in the accent, 1 px hairline separators.
pub fn dock_style(style: &egui::Style) -> egui_dock::Style {
    use egui_dock::TabInteractionStyle;
    let mut d = egui_dock::Style::from_egui(style);
    d.dock_area_padding = None;
    d.main_surface_border_stroke = egui::Stroke::NONE;
    d.main_surface_border_rounding = CornerRadius::ZERO;
    d.separator.width = 1.0;
    d.separator.extra_interact_width = 4.0;
    d.separator.color_idle = LINE;
    d.separator.color_hovered = ACCENT_TEXT;
    d.separator.color_dragged = ACCENT_TEXT;
    d.tab_bar.bg_fill = CHROME;
    d.tab_bar.height = 34.0;
    d.tab_bar.hline_color = LINE;
    d.tab_bar.corner_radius = CornerRadius::ZERO;
    d.tab_bar.fill_tab_bar = false;
    d.tab.spacing = 0.0;
    d.tab.minimum_width = Some(84.0);
    let tab = |bg: Color32, text: Color32| TabInteractionStyle {
        outline_color: Color32::TRANSPARENT,
        corner_radius: CornerRadius::ZERO,
        bg_fill: bg,
        text_color: text,
    };
    d.tab.inactive = tab(CHROME, TEXT_3);
    d.tab.inactive_with_kb_focus = tab(CHROME, TEXT_3);
    d.tab.hovered = tab(HOVER, TEXT);
    d.tab.active = tab(PANEL, TEXT);
    d.tab.active_with_kb_focus = tab(PANEL, TEXT);
    d.tab.focused = tab(PANEL, ACCENT_TEXT);
    d.tab.focused_with_kb_focus = tab(PANEL, ACCENT_TEXT);
    d.tab.hline_below_active_tab_name = false;
    d.tab.tab_body.bg_fill = PANEL;
    d.tab.tab_body.stroke = egui::Stroke::NONE;
    d.tab.tab_body.corner_radius = CornerRadius::ZERO;
    d.tab.tab_body.inner_margin = egui::Margin::ZERO;
    d.buttons.close_tab_color = TEXT_3;
    d.buttons.close_tab_active_color = TEXT;
    d.buttons.close_tab_bg_fill = HOVER;
    d.overlay.selection_color = ACCENT_TEXT.gamma_multiply(0.35);
    d
}

/// A section caption as in the prototype ("RESEARCH EXPLORER"): small, semibold, tracked 1.1 px,
/// in the caption colour. The text is drawn as given, so its accessible name stays the same.
pub fn caption(text: &str) -> egui::WidgetText {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: crate::fonts::semibold(size::CAPTION),
            color: TEXT_3,
            extra_letter_spacing: 0.5,
            ..Default::default()
        },
    );
    job.into()
}

/// A heading inside a panel: semibold, in the strong text colour.
pub fn heading(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text)
        .font(crate::fonts::semibold(size))
        .color(TEXT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: Color32) -> f64 {
        let f = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f64 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn text_is_readable_on_every_surface() {
        let surfaces = [
            ("CHROME", CHROME),
            ("PANEL", PANEL),
            ("RAISED", RAISED),
            ("OVERLAY", OVERLAY),
            ("HOVER", HOVER),
            ("SELECTED", SELECTED),
        ];
        for (sn, s) in surfaces {
            for (tn, t) in [("TEXT", TEXT), ("TEXT_2", TEXT_2), ("TEXT_3", TEXT_3)] {
                let c = contrast(t, s);
                assert!(c >= 4.5, "{tn} on {sn}: {c:.2}");
            }
        }
    }

    #[test]
    fn status_and_kind_colours_are_readable_on_the_panel() {
        let all = [
            ("GREEN", GREEN),
            ("ROSE", ROSE),
            ("AMBER", AMBER),
            ("KIND_CLAIMS", KIND_CLAIMS),
            ("KIND_QUESTIONS", KIND_QUESTIONS),
            ("KIND_TASKS", KIND_TASKS),
            ("KIND_SOURCES", KIND_SOURCES),
            ("KIND_DECISIONS", KIND_DECISIONS),
            ("KIND_CONFLICTS", KIND_CONFLICTS),
            ("ACCENT_TEXT", ACCENT_TEXT),
        ];
        for (n, c) in all {
            let r = contrast(c, PANEL);
            assert!(r >= 4.5, "{n} on PANEL: {r:.2}");
        }
    }
}
