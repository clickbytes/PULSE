//! DevTool: a theme editor for debug builds. It edits every token of `theme::Theme` live (colours,
//! the face and size of each text role, spacing, heights, corners, shadows), copies the theme as
//! JSON, takes pasted JSON, and saves and reloads `ui/theme.json`.
//!
//! Its commands ("devtool ...") are listed in the header's command search only in a debug build
//! (`cfg!(debug_assertions)`); a release build never shows them and never reads `ui/theme.json`.
//! The editor walks the theme's JSON form, so a new token appears in it without code here.
use std::path::PathBuf;

use eframe::egui::{self, Color32, RichText};
use serde_json::Value;

use crate::fonts::Role;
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

/// Whether this build offers the DevTool.
pub fn enabled() -> bool {
    cfg!(debug_assertions)
}

/// `ui/theme.json` in the source tree.
pub fn theme_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("theme.json")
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
#[derive(Default)]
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
}

impl DevTool {
    fn ok(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), false));
    }

    fn fail(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), true));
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
        .default_width(400.0)
        .default_height(640.0)
        .default_pos(ctx.content_rect().right_top() + egui::vec2(-420.0, 60.0))
        .resizable(true)
        .show(ctx, |ui| editor(ui, d));
    d.open = open;
}

/// The editor's contents.
pub fn editor(ui: &mut egui::Ui, d: &mut DevTool) {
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
            if filter.is_empty() || "type fonts family weight size".contains(&filter) {
                type_panel(ui);
            }
            let mut value = serde_json::to_value(theme::current()).unwrap_or(Value::Null);
            // The type has its own panel above.
            if let Value::Object(map) = &mut value {
                map.remove("fonts");
            }
            if edit_object(ui, "", &mut value, &filter) {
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

/// The type panel: one family for text and one for code, then per role a weight and a size. Every
/// role inherits the family; what makes a caption a caption is its weight, size and tracking.
fn type_panel(ui: &mut egui::Ui) {
    let mut t = theme::current();
    let before = t.fonts.clone();
    let used = crate::fonts::last_installed().used;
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
                    ui.label(RichText::new("role").color(theme::TEXT_3()));
                    ui.label(RichText::new("weight").color(theme::TEXT_3()));
                    ui.label(RichText::new("size").color(theme::TEXT_3()));
                    ui.label(RichText::new("tracking").color(theme::TEXT_3()));
                    ui.end_row();
                    for role in Role::ALL {
                        let file = used
                            .iter()
                            .find(|(r, _)| *r == role)
                            .map(|(_, l)| l.clone())
                            .unwrap_or_default();
                        let family = t.fonts.family_of(role).to_owned();
                        let spec = t.fonts.spec_mut(role);
                        ui.label(RichText::new(role.key()).font(crate::fonts::font(role)))
                            .on_hover_text(format!("drawn with {file}"));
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
                .color(theme::TEXT_3())
                .small(),
            );
        });
    if t.fonts != before {
        theme::set(t);
    }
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

/// Draws the fields of an object; returns whether one changed.
fn edit_object(ui: &mut egui::Ui, path: &str, v: &mut Value, filter: &str) -> bool {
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
        if child.is_object() {
            let mut header = egui::CollapsingHeader::new(key.as_str()).id_salt(&p);
            if !filter.is_empty() {
                header = header.open(Some(true));
            }
            header.show(ui, |ui| {
                // Under a matching parent every child shows.
                let inner = if matches(&p, filter) { "" } else { filter };
                changed |= edit_object(ui, &p, child, inner);
            });
        } else {
            ui.horizontal(|ui| {
                ui.add_sized([130.0, 20.0], egui::Label::new(key.as_str()).truncate());
                changed |= edit_leaf(ui, key, child);
            });
        }
    }
    changed
}

/// One token: a colour, a face, an integer or a number.
fn edit_leaf(ui: &mut egui::Ui, key: &str, v: &mut Value) -> bool {
    match v {
        Value::String(s) => match Rgb::parse(s) {
            Ok(Rgb(c)) => {
                let mut c: Color32 = c;
                let r = ui.color_edit_button_srgba(&mut c);
                ui.label(RichText::new(s.as_str()).monospace().color(theme::TEXT_3()));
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
                    .range(-50.0..=400.0)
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
}
