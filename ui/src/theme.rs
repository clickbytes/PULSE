//! Look: tokens from `docs/UX.md` and the prototype (plan section 1.8). Amber has no token in the
//! prototype; `#e0b052` is chosen here for decisions and corrections.
use eframe::egui::{self, Color32, CornerRadius, FontId, TextStyle};

// Surfaces, from the prototype's dark theme (docs/THEME.md section 3): blue-tinted layers
// separated by 1 px hairlines, darkest at the back.
pub const BG: Color32 = Color32::from_rgb(0x15, 0x17, 0x1d);
pub const RAIL: Color32 = Color32::from_rgb(0x17, 0x18, 0x1e);
pub const HEADER: Color32 = Color32::from_rgb(0x1a, 0x1b, 0x22);
pub const TABSTRIP: Color32 = Color32::from_rgb(0x19, 0x1a, 0x21);
pub const TAB_ACTIVE: Color32 = Color32::from_rgb(0x22, 0x24, 0x2d);
pub const PANEL: Color32 = Color32::from_rgb(0x1b, 0x1d, 0x24);
pub const TREE: Color32 = Color32::from_rgb(0x1e, 0x20, 0x28);
pub const CANVAS: Color32 = Color32::from_rgb(0x14, 0x16, 0x1e);
pub const INSPECTOR: Color32 = Color32::from_rgb(0x1f, 0x21, 0x2a);
pub const CARD: Color32 = Color32::from_rgb(0x22, 0x25, 0x30);
pub const HOVER: Color32 = Color32::from_rgb(0x30, 0x33, 0x3f);
pub const ROW_SELECTED: Color32 = Color32::from_rgb(0x34, 0x30, 0x49);
pub const LINE: Color32 = Color32::from_rgb(0x34, 0x36, 0x40);
pub const INPUT: Color32 = Color32::from_rgb(0x25, 0x26, 0x30);
// The activity rail: idle icon, the active and hovered fill, the active item's left edge.
pub const RAIL_ICON: Color32 = Color32::from_rgb(0x97, 0x9c, 0xaf);
pub const RAIL_ACTIVE: Color32 = Color32::from_rgb(0x26, 0x25, 0x31);
pub const RAIL_EDGE: Color32 = Color32::from_rgb(0xa4, 0x8b, 0xff);
pub const INPUT_LINE: Color32 = Color32::from_rgb(0x41, 0x43, 0x50);
// Text levels and the accent.
pub const TEXT: Color32 = Color32::from_rgb(0xe4, 0xe6, 0xef);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xc1, 0xc6, 0xd6);
/// Text on a selected row.
pub const TEXT_SELECTED: Color32 = Color32::from_rgb(0xde, 0xd6, 0xff);
pub const TEXT_STRONG: Color32 = Color32::from_rgb(0xf3, 0xf0, 0xff);
pub const CAPTION: Color32 = Color32::from_rgb(0x9b, 0xa2, 0xb6);
pub const ACCENT: Color32 = Color32::from_rgb(0x71, 0x53, 0xd6);
pub const ACCENT_LINE: Color32 = Color32::from_rgb(0xac, 0x95, 0xff);
pub const STATUS_BAR: Color32 = Color32::from_rgb(0x37, 0x2d, 0x57);
pub const SELECTION: Color32 = Color32::from_rgb(0xb2, 0xa1, 0xff);
pub const MUTED: Color32 = Color32::from_rgb(0xa1, 0xa7, 0xb9);
pub const MINT: Color32 = Color32::from_rgb(0x57, 0xde, 0xba);
pub const ROSE: Color32 = Color32::from_rgb(0xff, 0x88, 0x9f);
pub const SKY: Color32 = Color32::from_rgb(0x79, 0xba, 0xff);
pub const AMBER: Color32 = Color32::from_rgb(0xe0, 0xb0, 0x52);
// Primary button (rest fill is `ACCENT`), soft button, link.
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x83, 0x65, 0xee);
pub const SOFT_FILL: Color32 = Color32::from_rgb(0x38, 0x31, 0x51);
pub const SOFT_TEXT: Color32 = Color32::from_rgb(0xd5, 0xc8, 0xff);
pub const LINK: Color32 = Color32::from_rgb(0xc3, 0xb4, 0xff);
// Record kinds; `graph::kind_color` is the one mapping.
pub const KIND_CLAIM: Color32 = Color32::from_rgb(0xb6, 0x9a, 0xfa);
pub const KIND_HYPOTHESIS: Color32 = Color32::from_rgb(0xc7, 0x98, 0xff);
pub const KIND_FINDING: Color32 = Color32::from_rgb(0x55, 0xda, 0xbb);
pub const KIND_CONFLICT: Color32 = Color32::from_rgb(0xff, 0x87, 0x9f);
pub const KIND_SOURCE: Color32 = Color32::from_rgb(0x7c, 0xbc, 0xff);
pub const KIND_EXPERIMENT: Color32 = Color32::from_rgb(0xff, 0xbc, 0x70);
// Statuses (never the kind colours): open is a neutral grey-blue, the rest follow the meaning.
pub const STATUS_OPEN: Color32 = Color32::from_rgb(0x8f, 0xa3, 0xc4);
pub const STATUS_PROPOSED: Color32 = Color32::from_rgb(0xb0, 0x8c, 0xff);
pub const STATUS_CONTESTED: Color32 = Color32::from_rgb(0xf0, 0x8f, 0xc8);
/// Tree icons that do not stand for a record kind.
pub const TREE_ICON: Color32 = Color32::from_rgb(0xac, 0xaf, 0xc1);
// Section band and count badge.
pub const BAND_FILL: Color32 = Color32::from_rgb(0x25, 0x27, 0x30);
pub const BADGE_FILL: Color32 = Color32::from_rgb(0x34, 0x36, 0x44);
pub const BADGE_TEXT: Color32 = Color32::from_rgb(0xcd, 0xd0, 0xdf);

/// The colour of a status pill (its fill is a dark tint of it, its text a paler one).
pub fn status_color(status: &str) -> Color32 {
    match status {
        "open" => STATUS_OPEN,
        "proposed" => STATUS_PROPOSED,
        "reported" | "accepted" | "done" | "closed" => MINT,
        "withdrawn" | "rejected" => ROSE,
        "contested" => STATUS_CONTESTED,
        _ => MUTED,
    }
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
    v.window_fill = PANEL;
    v.window_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x4a, 0x4b, 0x60));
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
    v.extreme_bg_color = INPUT;
    v.faint_bg_color = Color32::from_rgb(0x20, 0x22, 0x2a);
    // Widgets: flat fills on the tinted greys, a violet press, pale text.
    v.widgets.inactive.bg_fill = INPUT;
    v.widgets.inactive.weak_bg_fill = INPUT;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, INPUT_LINE);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, TEXT);
    v.widgets.hovered.bg_fill = HOVER;
    v.widgets.hovered.weak_bg_fill = HOVER;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x55, 0x57, 0x68));
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, TEXT_STRONG);
    v.widgets.active.bg_fill = ROW_SELECTED;
    v.widgets.active.weak_bg_fill = ROW_SELECTED;
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT_LINE);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0, TEXT_STRONG);
    v.widgets.open.weak_bg_fill = ROW_SELECTED;
    v.selection.bg_fill = ROW_SELECTED;
    v.selection.stroke = egui::Stroke::new(1.0, TEXT_SELECTED);
    v.hyperlink_color = LINK;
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
    /// Tracked uppercase captions.
    pub const CAPTION: f32 = 10.0;
    /// Pills, badges, hints.
    pub const SMALL: f32 = 11.5;
    /// Body text, rows, buttons.
    pub const BODY: f32 = 13.0;
    /// Section headings inside a panel.
    pub const SECTION: f32 = 14.0;
    /// The Inspector's record title.
    pub const TITLE: f32 = 18.0;
    /// Tree and list row labels (medium weight).
    pub const ROW_LABEL: f32 = 12.5;
    /// Count badges (semibold), their box height and corner radius.
    pub const BADGE: f32 = 11.0;
    pub const BADGE_HEIGHT: f32 = 18.0;
    pub const BADGE_RADIUS: u8 = 6;
    /// Dialog titles.
    pub const DISPLAY: f32 = 20.0;
    /// A record id in monospace (`widgets::id_label`, queue, suggestions, graph at zoom 1).
    pub const ID: f32 = 12.0;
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
    d.separator.color_hovered = ACCENT_LINE;
    d.separator.color_dragged = ACCENT_LINE;
    d.tab_bar.bg_fill = TABSTRIP;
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
    d.tab.inactive = tab(TABSTRIP, MUTED);
    d.tab.inactive_with_kb_focus = tab(TABSTRIP, MUTED);
    d.tab.hovered = tab(HOVER, TEXT);
    d.tab.active = tab(TAB_ACTIVE, TEXT_STRONG);
    d.tab.active_with_kb_focus = tab(TAB_ACTIVE, TEXT);
    d.tab.focused = tab(TAB_ACTIVE, ACCENT_LINE);
    d.tab.focused_with_kb_focus = tab(TAB_ACTIVE, ACCENT_LINE);
    d.tab.hline_below_active_tab_name = false;
    d.tab.tab_body.bg_fill = PANEL;
    d.tab.tab_body.stroke = egui::Stroke::NONE;
    d.tab.tab_body.corner_radius = CornerRadius::ZERO;
    d.tab.tab_body.inner_margin = egui::Margin::ZERO;
    d.buttons.close_tab_color = CAPTION;
    d.buttons.close_tab_active_color = TEXT_STRONG;
    d.buttons.close_tab_bg_fill = HOVER;
    d.overlay.selection_color = ACCENT_LINE.gamma_multiply(0.35);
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
            color: CAPTION,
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
        .color(TEXT_STRONG)
}
