//! DevTool: a theme editor for debug builds. It edits every token of `theme::Theme` live (colours,
//! the face and size of each text role, spacing, heights, corners, shadows), copies the theme as
//! JSON, takes pasted JSON, saves and reloads `ui/theme.json`, and keeps named profiles in
//! `ui/themes/`. A profile holds only what differs from the built-in theme; the editor marks what
//! differs from the active profile and can pin a second theme (B) to compare with.
//!
//! Its commands ("devtool ...") are listed in the header's command search only in a debug build
//! (`cfg!(debug_assertions)`); a release build never shows them and never reads `ui/theme.json`.
//! The editor walks the theme's JSON form, so a new token appears in it without code here. The
//! editor draws with its own fixed look (egui's dark visuals and the `devtool` font), so it stays
//! readable whatever theme it edits.
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, RichText, TextStyle};
use serde_json::Value;

use crate::fonts::{devtool_font, Role};
use crate::theme::{self, Rgb, Theme};

/// The DevTool commands: name (as typed in the command search) and help.
pub const COMMANDS: &[(&str, &str)] = &[
    (
        "devtool theme editor",
        "Edit colours, fonts, spacing, sizes, corners and shadows live",
    ),
    (
        "devtool copy theme json",
        "Copy the current theme as JSON to the clipboard",
    ),
    (
        "devtool save theme",
        "Write the current theme to ui/theme.json",
    ),
    ("devtool reload theme", "Read ui/theme.json again"),
    ("devtool reset theme", "Go back to the built-in theme"),
];

/// The built-in theme's profile name. It has no file.
pub const DEFAULT_PROFILE: &str = "default";

/// The size of the DevTool's own text.
const FONT_SIZE: f32 = 13.0;

/// Whether this build offers the DevTool.
pub fn enabled() -> bool {
    cfg!(debug_assertions)
}

/// `ui/theme.json` in the source tree.
pub fn theme_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("theme.json")
}

/// `ui/themes/`: the profile files, one `<name>.json` each.
pub fn profiles_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("themes")
}

/// A profile name: lower-case letters, digits and hyphens.
pub fn valid_profile_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn profile_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.json"))
}

/// The profiles in `dir`: "default" first, then the file names sorted.
pub fn list_profiles(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension()?.to_str()? != "json" {
                return None;
            }
            let stem = p.file_stem()?.to_str()?.to_owned();
            (valid_profile_name(&stem) && stem != DEFAULT_PROFILE).then_some(stem)
        })
        .collect();
    names.sort();
    names.insert(0, DEFAULT_PROFILE.to_owned());
    names
}

/// The theme of profile `name` in `dir`. "default" is the built-in theme.
pub fn load_profile(dir: &Path, name: &str) -> Result<Theme, String> {
    if name == DEFAULT_PROFILE {
        return Ok(Theme::default());
    }
    if !valid_profile_name(name) {
        return Err(format!("{name:?} is not a profile name (a-z, 0-9, -)"));
    }
    let p = profile_path(dir, name);
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    Theme::from_json(&text).map_err(|e| format!("{}: {e}", p.display()))
}

/// Writes `theme` as profile `name` in `dir`: the tokens that differ from the built-in theme.
pub fn save_profile(dir: &Path, name: &str, theme: &Theme) -> Result<(), String> {
    if name == DEFAULT_PROFILE {
        return Err("default is the built-in theme and has no file".to_owned());
    }
    if !valid_profile_name(name) {
        return Err(format!("{name:?} is not a profile name (a-z, 0-9, -)"));
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let p = profile_path(dir, name);
    std::fs::write(&p, theme.diff_json(&Theme::default()) + "\n")
        .map_err(|e| format!("{}: {e}", p.display()))
}

/// Reads `ui/theme.json` if it exists. `Ok(None)`: no file, the built-in theme stays.
pub fn read_theme_file() -> Result<Option<Theme>, String> {
    let p = theme_path();
    match std::fs::read_to_string(&p) {
        Ok(text) => Theme::from_json(&text)
            .map(Some)
            .map_err(|e| format!("{}: {e}", p.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

/// At start (debug builds): uses `ui/theme.json` when there is one. The error, if any, is returned
/// for the caller to report; the built-in theme then stays.
pub fn load_at_start() -> Result<(), String> {
    if !enabled() {
        return Ok(());
    }
    // Reading the system font folders takes a moment: start it now, not when the editor opens.
    std::thread::spawn(|| {
        crate::fonts::catalog();
    });
    if let Some(t) = read_theme_file()? {
        theme::set(t);
    }
    Ok(())
}

/// The editor's state, kept in the model.
pub struct DevTool {
    pub open: bool,
    /// The JSON text area (paste a theme here, then apply it).
    pub json_text: String,
    /// The last outcome: text, and whether it was an error.
    pub message: Option<(String, bool)>,
    /// Only tokens whose path contains this text are shown.
    pub filter: String,
    /// A command chosen in the command search, run on the next `show` (it needs the context).
    pub pending: Option<&'static str>,
    /// The active profile's name.
    pub profile: String,
    /// The active profile's theme: what the modified markers compare with.
    pub base: Theme,
    /// The profile names of the picker: read from the folder on the first draw and after a save.
    pub profiles: Vec<String>,
    /// The name typed in "Save as".
    pub new_profile: String,
    /// Theme B, pinned for comparison.
    pub pinned: Option<Theme>,
    /// Whether B is the theme shown (after a swap); otherwise the live theme (A) is shown.
    pub showing_b: bool,
}

impl Default for DevTool {
    fn default() -> DevTool {
        DevTool {
            open: false,
            json_text: String::new(),
            message: None,
            filter: String::new(),
            pending: None,
            profile: DEFAULT_PROFILE.to_owned(),
            base: Theme::default(),
            profiles: Vec::new(),
            new_profile: String::new(),
            pinned: None,
            showing_b: false,
        }
    }
}

impl DevTool {
    fn ok(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), false));
    }

    fn fail(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), true));
    }

    /// Shows profile `name` from `dir`: its theme becomes the live one and its base.
    pub fn use_profile(&mut self, dir: &Path, name: &str) -> Result<(), String> {
        let t = load_profile(dir, name)?;
        theme::set(t.clone());
        self.profile = name.to_owned();
        self.base = t;
        self.showing_b = false;
        Ok(())
    }

    /// Writes the live theme as profile `name` in `dir`; it becomes the active profile.
    pub fn save_profile_as(&mut self, dir: &Path, name: &str) -> Result<(), String> {
        let t = theme::current();
        save_profile(dir, name, &t)?;
        self.profile = name.to_owned();
        self.base = t;
        self.profiles = list_profiles(dir);
        Ok(())
    }

    /// Whether the live theme differs from the active profile.
    pub fn modified(&self) -> bool {
        theme::current() != self.base
    }

    /// Keeps the live theme as B.
    pub fn pin_b(&mut self) {
        self.pinned = Some(theme::current());
        self.showing_b = false;
    }

    /// Exchanges the live theme with B; nothing happens while no B is pinned.
    pub fn swap_ab(&mut self) {
        let Some(b) = self.pinned.take() else {
            return;
        };
        let a = theme::current();
        theme::set(b);
        self.pinned = Some(a);
        self.showing_b = !self.showing_b;
    }

    /// Runs one of `COMMANDS`.
    pub fn run(&mut self, ctx: &egui::Context, name: &str) {
        match name {
            "devtool theme editor" => self.open = true,
            "devtool copy theme json" => {
                ctx.copy_text(theme::current().to_json());
                self.ok("Theme JSON copied to the clipboard");
            }
            "devtool save theme" => {
                let p = theme_path();
                match std::fs::write(&p, theme::current().to_json() + "\n") {
                    Ok(()) => self.ok(format!("Saved {}", p.display())),
                    Err(e) => self.fail(format!("{}: {e}", p.display())),
                }
            }
            "devtool reload theme" => match read_theme_file() {
                Ok(Some(t)) => {
                    theme::set(t);
                    self.ok(format!("Loaded {}", theme_path().display()));
                }
                Ok(None) => self.fail(format!("{} does not exist", theme_path().display())),
                Err(e) => self.fail(e),
            },
            "devtool reset theme" => {
                theme::set(Theme::default());
                self.ok("Built-in theme restored");
            }
            _ => {}
        }
    }
}

/// Runs a pending command and draws the editor window when it is open.
pub fn show(ctx: &egui::Context, d: &mut DevTool) {
    if let Some(name) = d.pending.take() {
        d.run(ctx, name);
        if name != "devtool theme editor" && !d.open {
            // Commands without the window still report, in the window.
            d.open = true;
        }
    }
    if !d.open {
        return;
    }
    let mut open = true;
    egui::Window::new("DevTool: Theme")
        .open(&mut open)
        .frame(egui::Frame::window(&window_style()))
        .default_width(400.0)
        .default_height(640.0)
        .default_pos(ctx.content_rect().right_top() + egui::vec2(-420.0, 60.0))
        .resizable(true)
        .show(ctx, |ui| editor(ui, d));
    d.open = open;
}

/// The window's frame in egui's dark visuals, whatever the theme.
fn window_style() -> egui::Style {
    egui::Style {
        visuals: egui::Visuals::dark(),
        ..Default::default()
    }
}

/// The editor's own look on `ui`: egui's dark visuals and the fixed DevTool font, whatever the
/// theme. Set on the window's ui, so every widget inside inherits it.
fn apply_own_look(ui: &mut egui::Ui) {
    let style = ui.style_mut();
    style.visuals = egui::Visuals::dark();
    style.override_font_id = Some(devtool_font(FONT_SIZE));
    for ts in [
        TextStyle::Body,
        TextStyle::Monospace,
        TextStyle::Button,
        TextStyle::Small,
        TextStyle::Heading,
    ] {
        style.text_styles.insert(ts, devtool_font(FONT_SIZE));
    }
}

/// The muted text colour of the editor's own look.
fn muted(ui: &egui::Ui) -> Color32 {
    ui.visuals().weak_text_color()
}

/// The editor's contents.
pub fn editor(ui: &mut egui::Ui, d: &mut DevTool) {
    apply_own_look(ui);
    if d.profiles.is_empty() {
        d.profiles = list_profiles(&profiles_dir());
    }
    profile_bar(ui, d);
    ui.horizontal_wrapped(|ui| {
        for (label, cmd) in [
            ("Copy JSON", "devtool copy theme json"),
            ("Save ui/theme.json", "devtool save theme"),
            ("Reload", "devtool reload theme"),
            ("Reset", "devtool reset theme"),
        ] {
            if ui.button(label).clicked() {
                d.run(ui.ctx(), cmd);
            }
        }
    });
    ab_row(ui, d);
    if let Some((text, err)) = &d.message {
        let color = if *err { theme::ROSE() } else { theme::GREEN() };
        ui.label(RichText::new(text).color(color));
    }
    for e in crate::fonts::last_installed().errors {
        ui.label(RichText::new(format!("Font fell back: {e}")).color(theme::ROSE()));
    }
    ui.horizontal(|ui| {
        ui.label("Filter");
        ui.add(egui::TextEdit::singleline(&mut d.filter).hint_text("e.g. pill, text, face"));
    });
    ui.separator();
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .max_height(ui.available_height() - 40.0)
        .show(ui, |ui| {
            let filter = d.filter.trim().to_lowercase();
            if type_panel_shows(&filter) {
                type_panel(ui, &d.base, &filter);
            }
            let mut value = serde_json::to_value(theme::current()).unwrap_or(Value::Null);
            let base = serde_json::to_value(&d.base).unwrap_or(Value::Null);
            // The type has its own panel above.
            if let Value::Object(map) = &mut value {
                map.remove("fonts");
            }
            if edit_object(ui, "", &mut value, &base, &filter) {
                let fonts = theme::current().fonts;
                match serde_json::from_value::<Theme>(value) {
                    Ok(mut t) => {
                        t.fonts = fonts;
                        theme::set(t);
                    }
                    Err(e) => d.fail(format!("not applied: {e}")),
                }
            }
            ui.add_space(8.0);
            egui::CollapsingHeader::new("JSON (paste a theme here)")
                .id_salt("devtool-json")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("Apply text").clicked() {
                            match apply_text(&d.json_text) {
                                Ok(t) => {
                                    theme::set(t);
                                    d.ok("Theme applied from the text");
                                }
                                Err(e) => d.fail(e),
                            }
                        }
                        if ui.button("Current theme into text").clicked() {
                            d.json_text = theme::current().to_json();
                        }
                    });
                    ui.add(
                        egui::TextEdit::multiline(&mut d.json_text)
                            .code_editor()
                            .desired_rows(12)
                            .desired_width(f32::INFINITY),
                    );
                });
        });
}

/// The profile row: the picker (the active profile, "(modified)" when the live theme differs from
/// it), Save profile, and Save as.
fn profile_bar(ui: &mut egui::Ui, d: &mut DevTool) {
    let dir = profiles_dir();
    let shown = if d.modified() {
        format!("{} (modified)", d.profile)
    } else {
        d.profile.clone()
    };
    let mut chosen: Option<String> = None;
    ui.horizontal(|ui| {
        ui.label("Profile");
        egui::ComboBox::from_id_salt("devtool-profile")
            .selected_text(shown)
            .width(200.0)
            .show_ui(ui, |ui| {
                for name in &d.profiles {
                    if ui
                        .selectable_label(*name == d.profile, name.as_str())
                        .clicked()
                    {
                        chosen = Some(name.clone());
                    }
                }
            });
    });
    if let Some(name) = chosen {
        match d.use_profile(&dir, &name) {
            Ok(()) => d.ok(format!("Profile {name} loaded")),
            Err(e) => d.fail(e),
        }
    }
    ui.horizontal(|ui| {
        let save = ui
            .add_enabled(
                d.profile != DEFAULT_PROFILE,
                egui::Button::new("Save profile"),
            )
            .on_disabled_hover_text("The built-in theme has no file: use Save as")
            .clicked();
        if save {
            let name = d.profile.clone();
            match d.save_profile_as(&dir, &name) {
                Ok(()) => d.ok(format!("Saved profile {name}")),
                Err(e) => d.fail(e),
            }
        }
        ui.label("Save as");
        ui.add(
            egui::TextEdit::singleline(&mut d.new_profile)
                .hint_text("name")
                .desired_width(110.0),
        );
        if ui.button("Save as…").clicked() {
            let name = d.new_profile.trim().to_owned();
            if profile_path(&dir, &name).is_file() {
                d.fail(format!(
                    "{name} exists: Save profile overwrites the active one"
                ));
            } else {
                match d.save_profile_as(&dir, &name) {
                    Ok(()) => {
                        d.new_profile.clear();
                        d.ok(format!("Saved profile {name}"));
                    }
                    Err(e) => d.fail(e),
                }
            }
        }
    });
}

/// The A/B row: which theme is shown, Pin as B, and Swap A/B (F11 does the same).
fn ab_row(ui: &mut egui::Ui, d: &mut DevTool) {
    ui.horizontal(|ui| {
        let shown = match (&d.pinned, d.showing_b) {
            (None, _) => "A only: pin a theme as B to compare",
            (Some(_), false) => "Showing A (live)",
            (Some(_), true) => "Showing B (pinned)",
        };
        ui.label(shown);
        if ui
            .button("Pin as B")
            .on_hover_text("Keep the live theme as B")
            .clicked()
        {
            d.pin_b();
            d.ok("The live theme is pinned as B");
        }
        let swap = ui
            .add_enabled(d.pinned.is_some(), egui::Button::new("Swap A/B"))
            .on_hover_text("Shows the other theme (F11)")
            .clicked();
        if swap {
            d.swap_ab();
        }
    });
}

/// The usual name of a weight.
fn weight_name(w: u16) -> &'static str {
    match w {
        0..=149 => "Thin",
        150..=249 => "ExtraLight",
        250..=325 => "Light",
        326..=375 => "SemiLight",
        376..=449 => "Regular",
        450..=549 => "Medium",
        550..=649 => "SemiBold",
        650..=749 => "Bold",
        750..=849 => "ExtraBold",
        _ => "Black",
    }
}

/// Whether the type panel has anything to show for `filter` (lower case; empty shows all).
fn type_panel_shows(filter: &str) -> bool {
    filter.is_empty()
        || "family".contains(filter)
        || "weight".contains(filter)
        || Role::ALL.iter().any(|r| r.key().contains(filter))
}

/// Whether a role's row shows for `filter`: its key matches, or the filter names the family or the
/// weight, which every row has.
fn role_row_shows(role: Role, filter: &str) -> bool {
    filter.is_empty()
        || role.key().contains(filter)
        || "family".contains(filter)
        || "weight".contains(filter)
}

/// The type panel: one family for text and one for code, then per role a weight and a size. Every
/// role inherits the family; what makes a caption a caption is its weight, size and tracking.
fn type_panel(ui: &mut egui::Ui, base: &Theme, filter: &str) {
    let mut t = theme::current();
    let before = t.fonts.clone();
    let used = crate::fonts::last_installed().used;
    let mut reset: Option<Role> = None;
    egui::CollapsingHeader::new("type")
        .id_salt("devtool-type")
        .default_open(true)
        .show(ui, |ui| {
            let families = crate::fonts::families();
            egui::Grid::new("devtool-families")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label("Text family");
                    family_combo(ui, "text-family", &mut t.fonts.family, &families);
                    ui.end_row();
                    ui.label("Code family");
                    family_combo(ui, "code-family", &mut t.fonts.mono_family, &families);
                    ui.end_row();
                });
            ui.label(
                RichText::new("y_offset is tuned per family: set it in the profile")
                    .color(muted(ui))
                    .small(),
            );
            ui.horizontal(|ui| {
                ui.label("All sizes");
                for (label, step) in [("-0.5", -0.5_f32), ("+0.5", 0.5)] {
                    if ui.small_button(label).clicked() {
                        for role in Role::ALL {
                            let s = &mut t.fonts.spec_mut(role).size;
                            *s = (*s + step).max(6.0);
                        }
                    }
                }
            });
            ui.add_space(4.0);
            egui::Grid::new("devtool-roles")
                .num_columns(4)
                .spacing([8.0, 4.0])
                .striped(true)
                .show(ui, |ui| {
                    for head in ["role", "weight", "size", "tracking"] {
                        ui.label(RichText::new(head).color(muted(ui)));
                    }
                    ui.end_row();
                    for role in Role::ALL {
                        if !role_row_shows(role, filter) {
                            continue;
                        }
                        let file = used
                            .iter()
                            .find(|(r, _)| *r == role)
                            .map(|(_, l)| l.clone())
                            .unwrap_or_default();
                        let family = t.fonts.family_of(role).to_owned();
                        let differs = t.fonts.spec(role) != base.fonts.spec(role);
                        let spec = t.fonts.spec_mut(role);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(role.key()).font(crate::fonts::font(role)))
                                .on_hover_text(format!("drawn with {file}"));
                            if reset_mark(ui, differs) {
                                reset = Some(role);
                            }
                        });
                        weight_combo(ui, role.key(), &family, &mut spec.weight);
                        ui.add(
                            egui::DragValue::new(&mut spec.size)
                                .range(6.0..=48.0)
                                .speed(0.1)
                                .max_decimals(1),
                        );
                        ui.add(
                            egui::DragValue::new(&mut spec.letter_spacing)
                                .range(-2.0..=6.0)
                                .speed(0.05)
                                .max_decimals(2),
                        );
                        ui.end_row();
                    }
                });
            ui.add_space(4.0);
            egui::Grid::new("devtool-type-misc")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    for (label, v, speed) in [
                        ("leading", &mut t.fonts.leading, 0.01),
                        ("y_offset", &mut t.fonts.y_offset, 0.005),
                        ("mono_y_offset", &mut t.fonts.mono_y_offset, 0.005),
                    ] {
                        ui.label(label);
                        ui.add(
                            egui::DragValue::new(v)
                                .range(-1.0..=3.0)
                                .speed(speed)
                                .max_decimals(3),
                        );
                        ui.end_row();
                    }
                });
            ui.label(
                RichText::new(
                    "A role's own face (a file) can be set in the JSON: fonts.<role>.face",
                )
                .color(muted(ui))
                .small(),
            );
        });
    if let Some(role) = reset {
        *t.fonts.spec_mut(role) = base.fonts.spec(role).clone();
    }
    if t.fonts != before {
        theme::set(t);
    }
}

/// The marker of a value that differs from the profile: a dot and a button that restores it.
/// Returns whether the button was clicked; the caller restores the value.
fn reset_mark(ui: &mut egui::Ui, differs: bool) -> bool {
    if !differs {
        return false;
    }
    ui.label(RichText::new("●").color(theme::ACCENT_TEXT()).small())
        .on_hover_text("differs from the profile");
    ui.small_button("↺")
        .on_hover_text("restore the profile's value")
        .clicked()
}

/// A family picker with a search field at the top of its list.
fn family_combo(ui: &mut egui::Ui, salt: &str, family: &mut String, families: &[String]) {
    let search_id = egui::Id::unique(("devtool-family-search", salt));
    egui::ComboBox::from_id_salt(salt)
        .selected_text(family.as_str())
        .width(220.0)
        .height(420.0)
        .show_ui(ui, |ui| {
            let mut search = ui
                .data_mut(|d| d.get_temp::<String>(search_id))
                .unwrap_or_default();
            ui.add(egui::TextEdit::singleline(&mut search).hint_text("search"));
            let q = search.to_lowercase();
            for f in families.iter().filter(|f| f.to_lowercase().contains(&q)) {
                let weights = crate::fonts::weights(f);
                let hint = weights
                    .iter()
                    .map(|w| w.to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                if ui
                    .selectable_label(family == f, f.as_str())
                    .on_hover_text(format!("weights: {hint}"))
                    .clicked()
                {
                    *family = f.clone();
                }
            }
            ui.data_mut(|d| d.insert_temp(search_id, search));
        });
}

/// A weight picker: the weights the family has; a weight it lacks is shown with the one used.
fn weight_combo(ui: &mut egui::Ui, salt: &str, family: &str, weight: &mut u16) {
    let have = crate::fonts::weights(family);
    let used = crate::fonts::resolve(family, *weight).map(|f| f.weight);
    let text = match used {
        Some(u) if u != *weight => format!("{weight} -> {u}"),
        _ => format!("{weight} {}", weight_name(*weight)),
    };
    egui::ComboBox::from_id_salt(("devtool-weight", salt))
        .selected_text(text)
        .width(130.0)
        .show_ui(ui, |ui| {
            for w in have {
                ui.selectable_value(weight, w, format!("{w} {}", weight_name(w)));
            }
        });
}

/// The theme in `text`: a full or partial theme; missing tokens keep their built-in value.
pub fn apply_text(text: &str) -> Result<Theme, String> {
    if text.trim().is_empty() {
        return Err("the text is empty".to_owned());
    }
    Theme::from_json(text)
}

fn matches(path: &str, filter: &str) -> bool {
    filter.is_empty() || path.to_lowercase().contains(filter)
}

/// Whether anything under `path` matches the filter.
fn any_match(path: &str, v: &Value, filter: &str) -> bool {
    if matches(path, filter) {
        return true;
    }
    match v {
        Value::Object(map) => map
            .iter()
            .any(|(k, v)| any_match(&format!("{path}.{k}"), v, filter)),
        _ => false,
    }
}

/// Draws the fields of an object; returns whether one changed. `base` is the same object in the
/// profile: a token that differs from it is marked, and an object that differs has a reset.
fn edit_object(ui: &mut egui::Ui, path: &str, v: &mut Value, base: &Value, filter: &str) -> bool {
    let Value::Object(map) = v else {
        return false;
    };
    let mut changed = false;
    for (key, child) in map.iter_mut() {
        let p = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        if !any_match(&p, child, filter) {
            continue;
        }
        let base_child = base.get(key).unwrap_or(&Value::Null);
        if child.is_object() {
            let differs = *child != *base_child;
            // The same state a `CollapsingHeader` with this id keeps, so the header can carry
            // the reset button.
            let id = ui.make_persistent_id(&p);
            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id,
                false,
            );
            if !filter.is_empty() {
                state.set_open(true);
            }
            let mut reset = false;
            state
                .show_header(ui, |ui| {
                    ui.label(key.as_str());
                    if differs {
                        ui.label(RichText::new("●").color(theme::ACCENT_TEXT()).small());
                        reset = ui
                            .small_button("reset section")
                            .on_hover_text("restore the profile's values in this section")
                            .clicked();
                    }
                })
                .body(|ui| {
                    // Under a matching parent every child shows.
                    let inner = if matches(&p, filter) { "" } else { filter };
                    changed |= edit_object(ui, &p, child, base_child, inner);
                });
            if reset {
                *child = base_child.clone();
                changed = true;
            }
        } else {
            ui.horizontal(|ui| {
                ui.add_sized([130.0, 20.0], egui::Label::new(key.as_str()).truncate());
                changed |= edit_leaf(ui, key, child);
                contrast_note(ui, key, child);
                if reset_mark(ui, *child != *base_child) {
                    *child = base_child.clone();
                    changed = true;
                }
            });
        }
    }
    changed
}

/// The contrast of a text, kind or status colour: the lowest on the six surfaces, as "4.8:1".
/// Below 4.5:1 it is rose; `text_disabled` is faint on purpose and never warns.
fn contrast_note(ui: &mut egui::Ui, key: &str, v: &Value) {
    let carries = key.starts_with("text")
        || key.starts_with("kind_")
        || matches!(key, "accent_text" | "green" | "rose" | "amber");
    if !carries {
        return;
    }
    let Some(Ok(Rgb(c))) = v.as_str().map(Rgb::parse) else {
        return;
    };
    let ratio = theme::min_contrast_on_surfaces(&theme::current(), c);
    let warn = ratio < 4.5 && key != "text_disabled";
    let color = if warn { theme::ROSE() } else { theme::TEXT_3() };
    ui.label(RichText::new(format!("{ratio:.1}:1")).color(color).small())
        .on_hover_text("the lowest contrast on the six surfaces");
}

/// One token: a colour, a face, an integer or a number.
fn edit_leaf(ui: &mut egui::Ui, key: &str, v: &mut Value) -> bool {
    match v {
        Value::String(s) => match Rgb::parse(s) {
            Ok(Rgb(c)) => {
                let mut c: Color32 = c;
                let r = ui.color_edit_button_srgba(&mut c);
                ui.label(RichText::new(s.as_str()).monospace().color(muted(ui)));
                if r.changed() {
                    *s = Rgb(c).to_hex();
                    true
                } else {
                    false
                }
            }
            Err(_) => ui.text_edit_singleline(s).changed(),
        },
        Value::Number(n) if n.is_i64() || n.is_u64() => {
            let mut x = n.as_i64().unwrap_or(0);
            let range = if key == "y" { -128..=127 } else { 0..=255 };
            let r = ui.add(egui::DragValue::new(&mut x).range(range).speed(0.2));
            if r.changed() {
                *v = Value::from(x);
            }
            r.changed()
        }
        Value::Number(n) => {
            let mut x = n.as_f64().unwrap_or(0.0);
            let speed = if x.abs() < 1.0 { 0.005 } else { 0.1 };
            let r = ui.add(
                egui::DragValue::new(&mut x)
                    .range(-50.0..=2000.0)
                    .speed(speed)
                    .max_decimals(3),
            );
            if r.changed() {
                if let Some(n) = serde_json::Number::from_f64(x) {
                    *v = Value::Number(n);
                }
            }
            r.changed()
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Removes a temp directory when the test ends, pass or fail.
    struct Cleanup(PathBuf);

    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A directory under the system temp folder, unique to this test run.
    fn temp_dir(tag: &str) -> Cleanup {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        Cleanup(std::env::temp_dir().join(format!(
            "pulse-profiles-{tag}-{}-{nanos}",
            std::process::id()
        )))
    }

    #[test]
    fn pasted_text_may_be_partial() {
        let t = apply_text(r##"{"sizes": {"row": 30.0}}"##).unwrap();
        assert_eq!(t.sizes.row, 30.0);
        assert_eq!(t.colors, theme::Colors::default());
    }

    #[test]
    fn empty_or_broken_text_is_refused() {
        assert!(apply_text("  ").is_err());
        assert!(apply_text("{").is_err());
    }

    #[test]
    fn every_command_is_named_devtool() {
        assert!(COMMANDS.iter().all(|(n, _)| n.starts_with("devtool ")));
    }

    #[test]
    fn the_filter_finds_nested_tokens() {
        let v = serde_json::to_value(Theme::default()).unwrap();
        assert!(any_match("", &v, "pill"));
        assert!(any_match("radius", &v["radius"], "pill"));
        assert!(!any_match("space", &v["space"], "face"));
    }

    #[test]
    fn default_comes_first_in_the_profile_list() {
        let dir = temp_dir("list");
        std::fs::create_dir_all(&dir.0).unwrap();
        for n in ["zeta", "alpha", "default"] {
            std::fs::write(dir.0.join(format!("{n}.json")), "{}").unwrap();
        }
        std::fs::write(dir.0.join("notes.txt"), "not a profile").unwrap();
        assert_eq!(list_profiles(&dir.0), ["default", "alpha", "zeta"]);
    }

    #[test]
    fn a_saved_profile_loads_back_as_the_same_theme() {
        let dir = temp_dir("round");
        let mut t = Theme::default();
        t.colors.text = Rgb::parse("#ffffff").unwrap();
        t.sizes.row = 30.0;
        save_profile(&dir.0, "night-owl", &t).unwrap();
        let file = std::fs::read_to_string(dir.0.join("night-owl.json")).unwrap();
        assert!(file.contains("\"text\": \"#ffffff\""), "{file}");
        assert!(!file.contains("table_row"), "{file}");
        assert_eq!(load_profile(&dir.0, "night-owl").unwrap(), t);
        assert_eq!(list_profiles(&dir.0), ["default", "night-owl"]);
        assert_eq!(load_profile(&dir.0, "default").unwrap(), Theme::default());
    }

    #[test]
    fn invalid_names_and_default_are_refused() {
        let dir = temp_dir("names");
        for bad in ["", "Bad", "a b", "../x", "default"] {
            assert!(
                save_profile(&dir.0, bad, &Theme::default()).is_err(),
                "{bad:?} was saved"
            );
        }
        assert!(load_profile(&dir.0, "../x").is_err());
        assert!(!dir.0.exists(), "a refused save created the folder");
    }
}
