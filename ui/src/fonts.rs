//! Inter (SIL Open Font License 1.1), bundled in `ui/assets/fonts/` with its licence and README.
//! Inter Medium is the proportional font; egui's own proportional fonts follow it as fallbacks for glyphs
//! Inter lacks. JetBrains Mono (OFL 1.1) is the monospace font, with
//! egui's Hack behind it. Bundling keeps every platform and the snapshots alike.
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId, FontTweak};

const INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
const MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMonoNL-Regular.ttf");

const MEDIUM: &str = "medium";
const SEMIBOLD: &str = "semibold";

/// Sets the fonts once per context; `theme::apply` calls it behind its own "applied" flag.
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    // Inter's glyphs sit high in egui's line box: shift them down a little so text centres in rows
    // and buttons. Hinting stays egui's default: both fonts carry their own TrueType hints, and the
    // `SmoothHinting` variants (horizontal snapping, light mode) rendered pixel-identical here.
    let inter = FontTweak {
        y_offset_factor: 0.06,
        ..Default::default()
    };
    let mono = FontTweak {
        y_offset_factor: 0.04,
        ..Default::default()
    };
    for (name, bytes, tweak) in [
        ("Inter-Medium", INTER_MEDIUM, inter.clone()),
        ("Inter-SemiBold", INTER_SEMIBOLD, inter.clone()),
        ("JetBrainsMono", MONO, mono),
    ] {
        fonts.font_data.insert(
            name.to_owned(),
            Arc::new(FontData::from_static(bytes).tweak(tweak)),
        );
    }
    let mono_chain = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    fonts.families.insert(
        FontFamily::Monospace,
        std::iter::once("JetBrainsMono".to_owned())
            .chain(mono_chain)
            .collect(),
    );
    // The proportional chain: Inter Medium, then egui's own fonts as fallbacks. Body text is Medium,
    // not Regular: egui draws text in greyscale without ClearType, and Regular's stems at 13 px read
    // thin and pale on the dark panels (Rerun, also on egui, makes the same choice).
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
        .insert(FontFamily::Proportional, chain("Inter-Medium"));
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
