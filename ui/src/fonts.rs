//! Fonts: which file each text role (`Role`) is drawn in. The theme (`theme::Fonts`) names one
//! family for text and one for code; each role picks a weight in its family (the nearest weight the
//! family has is used) and may override the family with a face of its own.
//!
//! Bundled, so every platform and the snapshots look alike: Inter Regular and Medium (SIL OFL 1.1)
//! and JetBrains Mono NL (OFL 1.1), licences and sources in `ui/assets/fonts/`. egui's own fonts
//! follow every face as fallbacks for glyphs it lacks. A debug build also finds the files in
//! `ui/assets/fonts/dev/` and in the system's font folders, so their families can be chosen in the
//! DevTool theme editor. Families and weights are read from the files (`skrifa`), not from file
//! names.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId, FontTweak};
use skrifa::{string::StringId, MetadataProvider};

use crate::theme;

const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
const MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMonoNL-Regular.ttf");

/// The faces compiled into the binary, by the name a role's `face` override may use for them.
pub const BUNDLED: &[(&str, &[u8])] = &[
    ("Inter-Regular", INTER_REGULAR),
    ("Inter-Medium", INTER_MEDIUM),
    ("JetBrainsMono", MONO),
];

/// What a piece of text is; each role has its own weight and size in the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Body,
    Small,
    Pill,
    Button,
    Strong,
    Id,
    Caption,
    Title,
    Logo,
    Mono,
}

impl Role {
    pub const ALL: [Role; 10] = [
        Role::Body,
        Role::Small,
        Role::Pill,
        Role::Button,
        Role::Strong,
        Role::Id,
        Role::Caption,
        Role::Title,
        Role::Logo,
        Role::Mono,
    ];

    /// The role's field name in `theme::Fonts` (and in theme JSON).
    pub fn key(self) -> &'static str {
        match self {
            Role::Body => "body",
            Role::Small => "small",
            Role::Pill => "pill",
            Role::Button => "button",
            Role::Strong => "strong",
            Role::Id => "id",
            Role::Caption => "caption",
            Role::Title => "title",
            Role::Logo => "logo",
            Role::Mono => "mono",
        }
    }
}

/// The egui family of a role: body text is egui's proportional family and mono its monospace
/// family, so plain egui widgets follow the theme; every other role has a family of its own.
pub fn family(role: Role) -> FontFamily {
    match role {
        Role::Body => FontFamily::Proportional,
        Role::Mono => FontFamily::Monospace,
        r => FontFamily::Name(format!("pulse-{}", r.key()).into()),
    }
}

/// The font of `role` at its theme size.
pub fn font(role: Role) -> FontId {
    let size = theme::with(|t| t.fonts.spec(role).size);
    FontId::new(size, family(role))
}

/// The face of `role` at another size (the graph scales its text with the zoom).
pub fn sized(role: Role, size: f32) -> FontId {
    FontId::new(size, family(role))
}

/// The DevTool's own text: a fixed family (bundled Inter Regular) that no theme can change, so the
/// editor reads the same whatever it edits.
pub fn devtool_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(DEVTOOL_FAMILY.into()))
}

const DEVTOOL_FAMILY: &str = "devtool";

/// The id face at the id size: one look for every record id.
pub fn id() -> FontId {
    font(Role::Id)
}

/// One font file: the family and weight written in it, and where its bytes are.
#[derive(Clone, Debug)]
pub struct Face {
    pub family: String,
    pub weight: u16,
    source: Source,
}

#[derive(Clone, Debug)]
enum Source {
    Bundled(&'static str, &'static [u8]),
    File(String),
}

impl Face {
    /// The bundled name or the path: what identifies the file.
    pub fn key(&self) -> &str {
        match &self.source {
            Source::Bundled(n, _) => n,
            Source::File(p) => p,
        }
    }

    /// "Inter 500 (Inter-Medium)": family, weight and file, for the editor.
    pub fn label(&self) -> String {
        format!(
            "{} {} ({})",
            self.family,
            self.weight,
            face_label(self.key())
        )
    }

    fn data(&self) -> Result<FontData, String> {
        match &self.source {
            Source::Bundled(_, b) => Ok(FontData::from_static(b)),
            Source::File(p) => std::fs::read(p)
                .map(FontData::from_owned)
                .map_err(|e| format!("{p}: {e}")),
        }
    }
}

/// Weight words some fonts leave in their family name when they have no typographic family
/// (Segoe UI Semibold): taken off so the weights of one family come together.
const WEIGHT_WORDS: &[&str] = &[
    "Thin",
    "Hairline",
    "ExtraLight",
    "Extra Light",
    "UltraLight",
    "Light",
    "SemiLight",
    "Semilight",
    "Regular",
    "Normal",
    "Book",
    "Medium",
    "SemiBold",
    "Semibold",
    "DemiBold",
    "Bold",
    "ExtraBold",
    "Extra Bold",
    "UltraBold",
    "Black",
    "Heavy",
];

/// `name` without the weight words at its end ("Segoe UI Semibold" is "Segoe UI").
fn strip_weight_words(name: &str) -> String {
    let mut f = name.trim().to_owned();
    while let Some(w) = WEIGHT_WORDS
        .iter()
        .find(|w| f.len() > w.len() + 1 && f.ends_with(&format!(" {w}")))
    {
        f.truncate(f.len() - w.len() - 1);
    }
    f
}

/// The family and weight in a font file; `None` for italics and files that are not fonts.
fn describe(bytes: &[u8]) -> Option<(String, u16)> {
    let font = skrifa::FontRef::new(bytes).ok()?;
    let attrs = font.attributes();
    if attrs.style != skrifa::attribute::Style::Normal {
        return None;
    }
    let name = |id: StringId| {
        font.localized_strings(id)
            .english_or_first()
            .map(|s| s.to_string())
            .filter(|s| !s.trim().is_empty())
    };
    let family = match name(StringId::TYPOGRAPHIC_FAMILY_NAME) {
        Some(f) => f,
        None => strip_weight_words(&name(StringId::FAMILY_NAME)?),
    };
    Some((
        family.trim().to_owned(),
        attrs.weight.value().round() as u16,
    ))
}

/// The bundled faces with their families and weights.
pub fn bundled() -> &'static [Face] {
    static FACES: OnceLock<Vec<Face>> = OnceLock::new();
    FACES.get_or_init(|| {
        BUNDLED
            .iter()
            .filter_map(|&(n, b)| {
                describe(b).map(|(family, weight)| Face {
                    family,
                    weight,
                    source: Source::Bundled(n, b),
                })
            })
            .collect()
    })
}

/// Every face a family can come from: the bundled ones, then (debug builds) the files in
/// `ui/assets/fonts/dev/` and in the system's font folders. Read once; reading the system folders
/// takes a moment, so `devtool::load_at_start` starts it in the background.
pub fn catalog() -> &'static [Face] {
    static FACES: OnceLock<Vec<Face>> = OnceLock::new();
    FACES.get_or_init(|| {
        let mut out = bundled().to_vec();
        if cfg!(debug_assertions) {
            let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts/dev")];
            dirs.extend(system_font_dirs());
            for path in dirs.iter().flat_map(|d| font_files(d)) {
                let Ok(bytes) = std::fs::read(&path) else {
                    continue;
                };
                if let Some((family, weight)) = describe(&bytes) {
                    out.push(Face {
                        family,
                        weight,
                        source: Source::File(path),
                    });
                }
            }
        }
        out
    })
}

/// The families of the catalogue, the bundled ones first, then by name.
pub fn families() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for f in bundled() {
        if !out.contains(&f.family) {
            out.push(f.family.clone());
        }
    }
    let first = out.len();
    for f in catalog() {
        if !out.contains(&f.family) {
            out.push(f.family.clone());
        }
    }
    out[first..].sort_by_key(|a| a.to_lowercase());
    out
}

/// The weights `family` has in the catalogue, lightest first.
pub fn weights(family: &str) -> Vec<u16> {
    let mut w: Vec<u16> = catalog()
        .iter()
        .filter(|f| f.family.eq_ignore_ascii_case(family))
        .map(|f| f.weight)
        .collect();
    w.sort_unstable();
    w.dedup();
    w
}

/// The face of `family` nearest to `weight` (on a tie the lighter one). The bundled faces are
/// asked first, so the built-in theme never reads the system folders.
pub fn resolve(family: &str, weight: u16) -> Option<Face> {
    let nearest = |faces: &[Face]| {
        faces
            .iter()
            .filter(|f| f.family.eq_ignore_ascii_case(family))
            .min_by_key(|f| (f.weight.abs_diff(weight), f.weight))
            .cloned()
    };
    match nearest(bundled()) {
        Some(f) if f.weight == weight => Some(f),
        found => nearest(catalog()).or(found),
    }
}

/// The outcome of the last `install`: per role the face used, and the faces that fell back.
#[derive(Clone, Debug, Default)]
pub struct Installed {
    pub used: Vec<(Role, String)>,
    pub errors: Vec<String>,
}

fn installed() -> &'static Mutex<Installed> {
    static LAST: OnceLock<Mutex<Installed>> = OnceLock::new();
    LAST.get_or_init(Default::default)
}

/// What the last `install` used.
pub fn last_installed() -> Installed {
    installed().lock().map(|i| i.clone()).unwrap_or_default()
}

/// Sets the theme's fonts on `ctx`; `theme::apply` calls it when the theme changes.
pub fn install(ctx: &egui::Context, fonts: &theme::Fonts) {
    let (defs, info) = definitions(fonts);
    if let Ok(mut i) = installed().lock() {
        *i = info;
    }
    ctx.set_fonts(defs);
}

/// A role's `face` override: a bundled face name or a file.
fn face_override(face: &str) -> Result<(String, FontData), String> {
    if let Some((n, bytes)) = BUNDLED.iter().find(|(n, _)| *n == face) {
        return Ok((n.to_string(), FontData::from_static(bytes)));
    }
    if !Path::new(face).is_file() {
        return Err(format!("{face}: no bundled face and no such file"));
    }
    std::fs::read(face)
        .map(|b| (face.to_owned(), FontData::from_owned(b)))
        .map_err(|e| format!("{face}: {e}"))
}

/// The face of one role: its override, else its family at its weight.
fn role_face(fonts: &theme::Fonts, role: Role) -> Result<(String, String, FontData), String> {
    let spec = fonts.spec(role);
    if !spec.face.is_empty() {
        let (key, data) = face_override(&spec.face)?;
        return Ok((key.clone(), face_label(&key), data));
    }
    let family = fonts.family_of(role);
    let face = resolve(family, spec.weight)
        .ok_or_else(|| format!("{}: no font of the family {family:?}", role.key()))?;
    Ok((face.key().to_owned(), face.label(), face.data()?))
}

/// The font files and family chains for `fonts`, and what each role ended up with.
fn definitions(fonts: &theme::Fonts) -> (FontDefinitions, Installed) {
    let mut defs = FontDefinitions::default();
    let fallbacks = |family: &FontFamily| defs.families.get(family).cloned().unwrap_or_default();
    let proportional_fallbacks = fallbacks(&FontFamily::Proportional);
    let mono_fallbacks = fallbacks(&FontFamily::Monospace);
    let mut info = Installed::default();
    for role in Role::ALL {
        let mono = role == Role::Mono;
        let (key, label, data) = role_face(fonts, role).unwrap_or_else(|e| {
            info.errors.push(e);
            let (name, bytes) = if mono {
                ("JetBrainsMono", MONO)
            } else {
                ("Inter-Regular", INTER_REGULAR)
            };
            (
                name.to_owned(),
                format!("{name} (fallback)"),
                FontData::from_static(bytes),
            )
        });
        info.used.push((role, label));
        // The tweak belongs to the file, so a face used as mono and as text is loaded twice.
        let key = format!("{key}{}", if mono { "#mono" } else { "" });
        if !defs.font_data.contains_key(&key) {
            let tweak = FontTweak {
                y_offset_factor: if mono {
                    fonts.mono_y_offset
                } else {
                    fonts.y_offset
                },
                ..Default::default()
            };
            defs.font_data
                .insert(key.clone(), Arc::new(data.tweak(tweak)));
        }
        let rest = if mono {
            &mono_fallbacks
        } else {
            &proportional_fallbacks
        };
        let chain = std::iter::once(key).chain(rest.iter().cloned()).collect();
        defs.families.insert(family(role), chain);
    }
    // The DevTool's family: Inter Regular with the built-in nudge, whatever the theme says.
    let devtool_key = "devtool-Inter-Regular".to_owned();
    let tweak = FontTweak {
        y_offset_factor: theme::Fonts::default().y_offset,
        ..Default::default()
    };
    defs.font_data.insert(
        devtool_key.clone(),
        Arc::new(FontData::from_static(INTER_REGULAR).tweak(tweak)),
    );
    let chain = std::iter::once(devtool_key)
        .chain(proportional_fallbacks)
        .collect();
    defs.families
        .insert(FontFamily::Name(DEVTOOL_FAMILY.into()), chain);
    (defs, info)
}

fn system_font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(w) = std::env::var_os("WINDIR") {
        dirs.push(PathBuf::from(w).join("Fonts"));
    }
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(l).join("Microsoft/Windows/Fonts"));
    }
    if let Some(h) = std::env::var_os("HOME") {
        let h = PathBuf::from(h);
        dirs.push(h.join(".local/share/fonts"));
        dirs.push(h.join(".fonts"));
        dirs.push(h.join("Library/Fonts"));
    }
    dirs.extend(
        [
            "/usr/share/fonts",
            "/usr/local/share/fonts",
            "/Library/Fonts",
        ]
        .iter()
        .map(PathBuf::from),
    );
    dirs
}

/// The `.ttf` and `.otf` files under `dir` (two levels deep), sorted by path.
fn font_files(dir: &Path) -> Vec<String> {
    fn walk(dir: &Path, depth: u8, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() && depth > 0 {
                walk(&p, depth - 1, out);
            } else if p
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| x.eq_ignore_ascii_case("ttf") || x.eq_ignore_ascii_case("otf"))
            {
                out.push(p.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, 2, &mut out);
    out.sort();
    out
}

/// A short name for a face: the bundled name, or the file name without its folder.
pub fn face_label(face: &str) -> String {
    Path::new(face)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| face.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(defs: &FontDefinitions, role: Role) -> String {
        defs.families[&family(role)][0].clone()
    }

    #[test]
    fn the_bundled_files_name_their_family_and_weight() {
        let got: Vec<(String, u16)> = bundled()
            .iter()
            .map(|f| (f.family.clone(), f.weight))
            .collect();
        assert_eq!(
            got,
            [
                ("Inter".to_owned(), 400),
                ("Inter".to_owned(), 500),
                ("JetBrains Mono NL".to_owned(), 400)
            ]
        );
    }

    #[test]
    fn default_body_is_regular_and_the_emphasis_is_medium() {
        let (defs, info) = definitions(&theme::Fonts::default());
        assert!(info.errors.is_empty(), "{:?}", info.errors);
        assert_eq!(first(&defs, Role::Body), "Inter-Regular");
        assert_eq!(first(&defs, Role::Id), "Inter-Medium");
        assert_eq!(first(&defs, Role::Caption), "Inter-Regular");
        assert_eq!(first(&defs, Role::Mono), "JetBrainsMono#mono");
    }

    #[test]
    fn a_weight_the_family_lacks_takes_the_nearest() {
        let f = |w| resolve("Inter", w).map(|f| f.weight);
        assert_eq!(f(400), Some(400));
        assert_eq!(f(500), Some(500));
        // Bundled Inter has 400 and 500 only; a debug build may also find 300 and 600 in dev/.
        assert!(matches!(f(600), Some(500) | Some(600)));
        assert!(matches!(f(100), Some(400) | Some(300)));
    }

    #[test]
    fn every_role_has_its_own_family_with_fallbacks() {
        let (defs, _) = definitions(&theme::Fonts::default());
        for role in Role::ALL {
            assert!(defs.families[&family(role)].len() > 1, "{role:?}");
        }
    }

    #[test]
    fn an_unknown_family_falls_back_and_says_why() {
        let f = theme::Fonts {
            family: "No Such Family 123".into(),
            ..Default::default()
        };
        let (defs, info) = definitions(&f);
        assert!(info.errors.iter().any(|e| e.contains("No Such Family 123")));
        assert_eq!(first(&defs, Role::Body), "Inter-Regular");
        assert_eq!(first(&defs, Role::Mono), "JetBrainsMono#mono");
    }

    #[test]
    fn a_role_override_given_as_a_path_is_read_from_disk() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("copy.ttf");
        std::fs::write(&p, INTER_MEDIUM).unwrap();
        let mut f = theme::Fonts::default();
        f.title.face = p.to_string_lossy().into_owned();
        let (defs, info) = definitions(&f);
        assert!(info.errors.is_empty(), "{:?}", info.errors);
        assert_eq!(first(&defs, Role::Title), f.title.face);
        assert_eq!(first(&defs, Role::Body), "Inter-Regular");
    }

    #[test]
    fn the_devtool_family_is_the_same_whatever_the_theme() {
        let devtool = FontFamily::Name("devtool".into());
        let fixed = "devtool-Inter-Regular";
        let (plain, _) = definitions(&theme::Fonts::default());
        let (other, _) = definitions(&theme::Fonts {
            family: "No Such Family 123".into(),
            y_offset: 0.5,
            ..Default::default()
        });
        assert_eq!(plain.families[&devtool][0], fixed);
        assert_eq!(other.families[&devtool][0], fixed);
        assert_eq!(
            plain.font_data[fixed].tweak.y_offset_factor,
            other.font_data[fixed].tweak.y_offset_factor
        );
        assert!(plain.families[&devtool].len() > 1);
    }

    #[test]
    fn weight_words_come_off_a_family_without_a_typographic_name() {
        assert_eq!(strip_weight_words("Segoe UI Semibold"), "Segoe UI");
        assert_eq!(strip_weight_words("Arial Black"), "Arial");
        assert_eq!(strip_weight_words("Bold"), "Bold");
        assert_eq!(strip_weight_words("Inter"), "Inter");
    }
}
