//! Inter (SIL Open Font License 1.1), bundled in `ui/assets/fonts/` with its licence and README.
//! Inter is the proportional font; egui's own proportional fonts follow it as fallbacks for glyphs
//! Inter lacks. Monospace keeps egui's Hack. Bundling keeps every platform and the snapshots alike.
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId};

const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");

const MEDIUM: &str = "medium";
const SEMIBOLD: &str = "semibold";

/// Sets the fonts once per context; `theme::apply` calls it behind its own "applied" flag.
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        ("Inter", INTER_REGULAR),
        ("Inter-Medium", INTER_MEDIUM),
        ("Inter-SemiBold", INTER_SEMIBOLD),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    // The proportional chain: Inter, then egui's own fonts as fallbacks.
    let defaults = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let chain = |first: &str| -> Vec<String> {
        std::iter::once(first.to_owned())
            .chain(defaults.iter().cloned())
            .collect()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, chain("Inter"));
    // Named weights: their Inter file first, then the proportional chain.
    fonts
        .families
        .insert(FontFamily::Name(MEDIUM.into()), chain("Inter-Medium"));
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), chain("Inter-SemiBold"));
    ctx.set_fonts(fonts);
}

/// Inter Medium at `size`.
pub fn medium(size: f32) -> egui::FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}

/// Inter SemiBold at `size`.
pub fn semibold(size: f32) -> egui::FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}
