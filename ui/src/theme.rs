//! Look: tokens from `docs/UX.md` and the prototype (plan section 1.8). Amber has no token in the
//! prototype; `#e0b052` is chosen here for decisions and corrections.
use eframe::egui::{self, Color32, CornerRadius, FontId, TextStyle};

pub const BG: Color32 = Color32::from_rgb(0x14, 0x15, 0x1a);
pub const PANEL: Color32 = Color32::from_rgb(0x1b, 0x1d, 0x24);
pub const CARD: Color32 = Color32::from_rgb(0x23, 0x25, 0x2e);
pub const LINE: Color32 = Color32::from_rgb(0x34, 0x36, 0x40);
pub const SELECTION: Color32 = Color32::from_rgb(0xb2, 0xa1, 0xff);
pub const MUTED: Color32 = Color32::from_rgb(0xa1, 0xa7, 0xb9);
pub const MINT: Color32 = Color32::from_rgb(0x57, 0xde, 0xba);
pub const ROSE: Color32 = Color32::from_rgb(0xff, 0x88, 0x9f);
pub const SKY: Color32 = Color32::from_rgb(0x79, 0xba, 0xff);
pub const AMBER: Color32 = Color32::from_rgb(0xe0, 0xb0, 0x52);

pub fn apply(ctx: &egui::Context) {
    let flag = egui::Id::unique("pulse-themed");
    if ctx.data(|d| d.get_temp::<bool>(flag)).is_some() {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(flag, true));
    // A character no font has draws a box; it never panics (kittest would otherwise panic).
    ctx.set_missing_glyph_policy(egui::epaint::text::MissingGlyphPolicy::Tofu);
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = BG;
    v.faint_bg_color = Color32::from_rgb(0x20, 0x22, 0x2a);
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0xb2, 0xa1, 0xff, 60);
    v.selection.stroke = egui::Stroke::new(1.0, SELECTION);
    v.hyperlink_color = SELECTION;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, LINE);
    v.widgets.noninteractive.fg_stroke =
        egui::Stroke::new(1.0, Color32::from_rgb(0xdd, 0xe0, 0xea));
    let r = CornerRadius::same(4);
    v.widgets.noninteractive.corner_radius = r;
    v.widgets.inactive.corner_radius = r;
    v.widgets.hovered.corner_radius = r;
    v.widgets.active.corner_radius = r;
    v.widgets.open.corner_radius = r;
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles
            .insert(TextStyle::Monospace, FontId::monospace(13.0));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles
            .insert(TextStyle::Small, FontId::proportional(11.5));
    });
}
