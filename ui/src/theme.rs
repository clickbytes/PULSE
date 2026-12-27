//! Look: the colour, type, spacing, size, corner and shadow tokens. Every one of them in the crate
//! comes from here.
//!
//! The tokens live in one [`Theme`] value. Its `Default` is the look of the window; a debug build
//! may replace it at run time (`set`, the DevTool theme editor, `ui/theme.json`). Code reads a token
//! through its accessor (`TEXT()`, `space::S()`, `radius::PILL()`), so an edit shows on the next
//! frame. The accessors keep the upper-case names the constants had.
#![allow(non_snake_case)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, RwLock};

use eframe::egui::{self, Color32, CornerRadius, FontId, TextStyle};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fonts::Role;

/// A colour written as `#rrggbb` in JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub Color32);

impl Rgb {
    const fn new(r: u8, g: u8, b: u8) -> Rgb {
        Rgb(Color32::from_rgb(r, g, b))
    }

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0.r(), self.0.g(), self.0.b())
    }

    pub fn parse(s: &str) -> Result<Rgb, String> {
        let h = s.strip_prefix('#').unwrap_or(s);
        if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("{s:?} is not a #rrggbb colour"));
        }
        let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
        Ok(Rgb::new(byte(0), byte(2), byte(4)))
    }
}

impl Serialize for Rgb {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Rgb, D::Error> {
        let s = String::deserialize(d)?;
        Rgb::parse(&s).map_err(serde::de::Error::custom)
    }
}

/// Every colour token.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Colors {
    // Surfaces: four layers (chrome, panel, raised, overlay) on one hue, separated by hairlines.
    pub chrome: Rgb,
    pub panel: Rgb,
    pub raised: Rgb,
    pub overlay: Rgb,
    pub hover: Rgb,
    pub selected: Rgb,
    pub line: Rgb,
    pub line_strong: Rgb,
    // Text levels.
    pub text: Rgb,
    pub text_2: Rgb,
    pub text_3: Rgb,
    pub text_disabled: Rgb,
    // Accent: violet means interaction only.
    pub accent: Rgb,
    pub accent_text: Rgb,
    pub accent_soft: Rgb,
    // Status colours: used for statuses and nothing else.
    pub green: Rgb,
    pub rose: Rgb,
    pub amber: Rgb,
    /// Calculated by PULSE, changed, a hint.
    pub blue: Rgb,
    // Record kinds, on the icon only; iterations use `text_3`.
    pub kind_claims: Rgb,
    pub kind_questions: Rgb,
    pub kind_tasks: Rgb,
    pub kind_sources: Rgb,
    pub kind_decisions: Rgb,
    pub kind_conflicts: Rgb,
    pub kind_experiment: Rgb,
    pub kind_run: Rgb,
    pub kind_data: Rgb,
    pub kind_result: Rgb,
    pub kind_project: Rgb,
}

impl Default for Colors {
    fn default() -> Colors {
        Colors {
            chrome: Rgb::new(0x17, 0x18, 0x1e),
            panel: Rgb::new(0x18, 0x19, 0x20),
            raised: Rgb::new(0x1f, 0x21, 0x2a),
            overlay: Rgb::new(0x25, 0x27, 0x33),
            hover: Rgb::new(0x2a, 0x2c, 0x37),
            selected: Rgb::new(0x38, 0x33, 0x51),
            line: Rgb::new(0x34, 0x36, 0x40),
            line_strong: Rgb::new(0x4a, 0x4d, 0x62),
            text: Rgb::new(0xe4, 0xe6, 0xef),
            text_2: Rgb::new(0xc9, 0xcd, 0xe0),
            text_3: Rgb::new(0xa1, 0xa7, 0xb9),
            text_disabled: Rgb::new(0x8c, 0x91, 0xa6),
            accent: Rgb::new(0x6d, 0x4f, 0xd2),
            accent_text: Rgb::new(0xb9, 0xa7, 0xff),
            accent_soft: Rgb::new(0x38, 0x31, 0x51),
            green: Rgb::new(0x57, 0xde, 0xba),
            rose: Rgb::new(0xff, 0x82, 0x99),
            amber: Rgb::new(0xff, 0xc4, 0x76),
            blue: Rgb::new(0x79, 0xba, 0xff),
            kind_claims: Rgb::new(0xb6, 0x9a, 0xfa),
            kind_questions: Rgb::new(0xc7, 0x98, 0xff),
            kind_tasks: Rgb::new(0x77, 0xcf, 0xcf),
            kind_sources: Rgb::new(0xff, 0xbd, 0x75),
            kind_decisions: Rgb::new(0xde, 0xb6, 0x7f),
            kind_conflicts: Rgb::new(0xff, 0x87, 0x9f),
            kind_experiment: Rgb::new(0xff, 0xbc, 0x70),
            kind_run: Rgb::new(0xff, 0xb9, 0x6a),
            kind_data: Rgb::new(0x7c, 0xbc, 0xff),
            kind_result: Rgb::new(0x55, 0xda, 0xbb),
            kind_project: Rgb::new(0x9d, 0xac, 0xf9),
        }
    }
}

/// One text role: its weight in the theme's family, size and extra letter spacing. `face`, when
/// set, overrides the family for this role alone: a bundled face name (`fonts::BUNDLED`) or a path
/// to a `.ttf`/`.otf`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FontSpec {
    /// 100 (thin) to 900 (black); the nearest weight the family has is used.
    pub weight: u16,
    pub size: f32,
    /// Extra space between letters, in points. Drawn by the roles set as a layout job (captions,
    /// the logo); other roles ignore it.
    pub letter_spacing: f32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub face: String,
}

impl Default for FontSpec {
    fn default() -> FontSpec {
        FontSpec::new(400, 13.0)
    }
}

impl FontSpec {
    fn new(weight: u16, size: f32) -> FontSpec {
        FontSpec {
            weight,
            size,
            letter_spacing: 0.0,
            face: String::new(),
        }
    }

    fn tracked(mut self, letter_spacing: f32) -> FontSpec {
        self.letter_spacing = letter_spacing;
        self
    }
}

/// The type: one family for all text and one for code, then per role a weight and a size; the
/// vertical nudge of the faces and the paragraph leading.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Fonts {
    /// The family every text role is drawn in (its name inside the font files, e.g. "Inter",
    /// "IBM Plex Sans", "Segoe UI").
    pub family: String,
    /// The family of the mono role.
    pub mono_family: String,
    /// Running text, rows, labels (egui's proportional family).
    pub body: FontSpec,
    /// Hints and muted detail text.
    pub small: FontSpec,
    /// Pills, badges, chips.
    pub pill: FontSpec,
    /// Buttons and tab titles.
    pub button: FontSpec,
    /// Emphasised body text (the primary button).
    pub strong: FontSpec,
    /// Record ids everywhere.
    pub id: FontSpec,
    /// Tracked uppercase section captions.
    pub caption: FontSpec,
    /// The Inspector's record title, dialog titles.
    pub title: FontSpec,
    /// The PULSE word in the header.
    pub logo: FontSpec,
    /// Hashes, commits, paths, code (egui's monospace family).
    pub mono: FontSpec,
    /// Shifts proportional glyphs down by this share of their size (Inter sits high in egui's box).
    pub y_offset: f32,
    /// The same for the monospace faces.
    pub mono_y_offset: f32,
    /// Line height of running text, as a factor of the font size.
    pub leading: f32,
}

impl Default for Fonts {
    fn default() -> Fonts {
        Fonts {
            family: "Inter".to_owned(),
            mono_family: "JetBrains Mono NL".to_owned(),
            body: FontSpec::new(400, 13.0),
            small: FontSpec::new(400, 12.0),
            pill: FontSpec::new(400, 12.0),
            button: FontSpec::new(400, 13.0),
            strong: FontSpec::new(500, 13.0),
            id: FontSpec::new(500, 13.0),
            caption: FontSpec::new(400, 11.0).tracked(0.5),
            title: FontSpec::new(500, 16.0),
            logo: FontSpec::new(500, 16.0).tracked(2.0),
            mono: FontSpec::new(400, 13.0),
            y_offset: 0.06,
            mono_y_offset: 0.04,
            leading: 1.5,
        }
    }
}

impl Fonts {
    /// The family a role is drawn in (before its own `face` override).
    pub fn family_of(&self, role: Role) -> &str {
        if role == Role::Mono {
            &self.mono_family
        } else {
            &self.family
        }
    }

    pub fn spec_mut(&mut self, role: Role) -> &mut FontSpec {
        match role {
            Role::Body => &mut self.body,
            Role::Small => &mut self.small,
            Role::Pill => &mut self.pill,
            Role::Button => &mut self.button,
            Role::Strong => &mut self.strong,
            Role::Id => &mut self.id,
            Role::Caption => &mut self.caption,
            Role::Title => &mut self.title,
            Role::Logo => &mut self.logo,
            Role::Mono => &mut self.mono,
        }
    }

    pub fn spec(&self, role: Role) -> &FontSpec {
        match role {
            Role::Body => &self.body,
            Role::Small => &self.small,
            Role::Pill => &self.pill,
            Role::Button => &self.button,
            Role::Strong => &self.strong,
            Role::Id => &self.id,
            Role::Caption => &self.caption,
            Role::Title => &self.title,
            Role::Logo => &self.logo,
            Role::Mono => &self.mono,
        }
    }
}

/// The spacing scale (docs/THEME-COMPARE.md section 3): every margin and gap is one of these.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Space {
    pub xs: f32,
    pub s: f32,
    pub m: f32,
    pub l: f32,
    pub xl: f32,
}

impl Default for Space {
    fn default() -> Space {
        Space {
            xs: 4.0,
            s: 8.0,
            m: 12.0,
            l: 16.0,
            xl: 24.0,
        }
    }
}

/// Heights and paddings of the repeated pieces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sizes {
    /// Rows of trees, lists and suggestions.
    pub row: f32,
    /// Rows of the queue table.
    pub table_row: f32,
    /// Section bands ("PROJECTS", "RECORDS").
    pub band: f32,
    /// Space above a section band.
    pub band_gap: f32,
    /// Inner margin of every panel.
    pub panel_pad: f32,
    /// The dock's tab strip.
    pub tab_bar: f32,
    /// Status pills and value chips.
    pub pill_height: f32,
    /// Count badges.
    pub badge_height: f32,
    /// The primary (full-width) button.
    pub button_height: f32,
    /// egui's minimum height of an interactive widget.
    pub interact_height: f32,
    /// The header's search field.
    pub field_height: f32,
}

impl Default for Sizes {
    fn default() -> Sizes {
        Sizes {
            row: 28.0,
            table_row: 31.0,
            band: 31.0,
            band_gap: 8.0,
            panel_pad: 12.0,
            tab_bar: 34.0,
            pill_height: 18.0,
            badge_height: 18.0,
            button_height: 35.0,
            interact_height: 24.0,
            field_height: 28.0,
        }
    }
}

/// Corner radii, in points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Radius {
    /// Buttons, fields, banners, hovered rows in popups.
    pub widget: u8,
    pub pill: u8,
    pub badge: u8,
    /// Value chips ("data").
    pub chip: u8,
    /// Cards and boxes inside panels.
    pub card: u8,
    /// The suggestion popup.
    pub popup: u8,
    /// Dialogs and windows.
    pub window: u8,
}

impl Default for Radius {
    fn default() -> Radius {
        Radius {
            widget: 4,
            pill: 4,
            badge: 4,
            chip: 3,
            card: 6,
            popup: 5,
            window: 6,
        }
    }
}

/// One drop shadow.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShadowSpec {
    pub y: i8,
    pub blur: u8,
    pub spread: u8,
    /// Opacity of the black shadow, 0 to 255.
    pub alpha: u8,
}

impl Default for ShadowSpec {
    fn default() -> ShadowSpec {
        ShadowSpec {
            y: 6,
            blur: 18,
            spread: 0,
            alpha: 110,
        }
    }
}

impl ShadowSpec {
    fn egui(&self) -> egui::Shadow {
        egui::Shadow {
            offset: [0, self.y],
            blur: self.blur,
            spread: self.spread,
            color: Color32::from_black_alpha(self.alpha),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Shadows {
    pub window: ShadowSpec,
    pub popup: ShadowSpec,
}

impl Default for Shadows {
    fn default() -> Shadows {
        Shadows {
            window: ShadowSpec {
                y: 16,
                blur: 48,
                spread: 0,
                alpha: 150,
            },
            popup: ShadowSpec::default(),
        }
    }
}

/// The least heights of what is clicked, in points (decision D55), read by the parts in `look`.
/// Each default is what the window draws in that place without a theme of its own, and
/// `ui/themes/readable.json` holds the values of the readable theme. `compact`, `control` and the
/// document's parts are still to be read.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Controls {
    /// In bars, panels and dense rows. By default as high as `sizes.row` and `sizes.field_height`.
    pub compact: f32,
    /// On a page. By default as high as `sizes.button_height`.
    pub control: f32,
    /// A row of two lines. By default 0: such a row is as high as its words.
    pub item: f32,
    /// The least width and height of anything clicked; its drawing may be smaller. By default
    /// as `sizes.interact_height`.
    pub target: f32,
    /// A button with a ground, and the room over and under its words.
    pub button: f32,
    pub button_pad: f32,
    /// A button that reads as a link, and the room over and under its words.
    pub link: f32,
    pub link_pad: f32,
    /// A part of a switch between a few words, and of the smaller switch in the head of a panel;
    /// the room over and under the words; the rim of the switch around its parts, in whole points.
    pub segment: f32,
    pub segment_head: f32,
    pub segment_pad: f32,
    pub segment_frame: f32,
    pub segment_head_frame: f32,
    /// A row of a tree and of the list of problems, and a row of the list of checks, at the
    /// built-in text size.
    pub list_row: f32,
    pub check_row: f32,
    /// The head of a part that folds, the tab of an open page and the line at the foot.
    pub pane_head: f32,
    pub editor_tab: f32,
    pub status: f32,
    /// The line under a chosen word. 0: a switch and a second button are violet. Above 0 they are
    /// grey and the chosen word has this line, so that colour is not the only sign.
    pub choice_line: f32,
    /// The most a button, a link or a switch stands high in a dense place: a panel, a bar, a
    /// quick look, a line of a list (`look::dense`).
    pub dense: f32,
    /// The least height of egui's own buttons, drop-downs and fields where it is more than
    /// `sizes.interact_height`; a dense place holds it to `dense`. 0: no more than that.
    pub field: f32,
    /// A small icon button in the head of a panel or a group of pages, and one in the top bar.
    pub tool: f32,
    pub bar_tool: f32,
    /// The box that opens the commands, in the top bar.
    pub command: f32,
    /// A tab of the bottom panel.
    pub panel_tab: f32,
    /// The ground of the status bar: 0 the accent; 1 the quiet grey of the window (`chrome`), with
    /// its words in the second text colour.
    pub status_quiet: f32,
    /// The width of the column of icons at the left, with their words. A word that does not fit
    /// it takes a shorter label.
    pub activity: f32,
}

impl Default for Controls {
    fn default() -> Controls {
        Controls {
            compact: 28.0,
            control: 35.0,
            item: 0.0,
            target: 24.0,
            button: 31.0,
            button_pad: 7.0,
            link: 27.0,
            link_pad: 5.0,
            segment: 25.0,
            segment_head: 21.0,
            segment_pad: 4.0,
            segment_frame: 3.0,
            segment_head_frame: 2.0,
            list_row: 24.0,
            check_row: 22.0,
            pane_head: 22.0,
            editor_tab: 35.0,
            status: 22.0,
            choice_line: 0.0,
            dense: 31.0,
            field: 0.0,
            tool: 22.0,
            bar_tool: 26.0,
            command: 24.0,
            panel_tab: 35.0,
            status_quiet: 0.0,
            activity: 64.0,
        }
    }
}

/// The room inside the four edges of a box, in whole points up to 127.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Inset {
    pub left: u8,
    pub right: u8,
    pub top: u8,
    pub bottom: u8,
}

impl Inset {
    const fn new(left: u8, right: u8, top: u8, bottom: u8) -> Inset {
        Inset {
            left,
            right,
            top,
            bottom,
        }
    }

    pub fn margin(self) -> egui::Margin {
        let side = |v: u8| i8::try_from(v).unwrap_or(i8::MAX);
        egui::Margin {
            left: side(self.left),
            right: side(self.right),
            top: side(self.top),
            bottom: side(self.bottom),
        }
    }
}

/// The insets of things that stand under each other and of the bodies of the panels
/// (`look::stack`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Stack {
    /// All four edges of a page, and of a page in a window at least `wide_from` wide.
    pub page: u8,
    pub wide_page: u8,
    pub wide_from: f32,
    pub feed: Inset,
    /// The name and the choices over a list.
    pub head: Inset,
    /// A sentence between a head and its list.
    pub note: Inset,
    /// The body of the right panel, and the gap between what stands in it.
    pub side: Inset,
    pub side_gap: f32,
    /// What a part that folds shows while it is open, and the gap between those.
    pub fold: Inset,
    pub fold_gap: f32,
    /// Sentences in the body of the bottom panel.
    pub words: Inset,
}

impl Default for Stack {
    fn default() -> Stack {
        Stack {
            page: 18,
            wide_page: 23,
            wide_from: 1450.0,
            feed: Inset::new(18, 18, 12, 12),
            head: Inset::new(20, 12, 0, 8),
            note: Inset::new(20, 12, 4, 4),
            side: Inset::new(16, 16, 6, 16),
            side_gap: 6.0,
            fold: Inset::new(12, 12, 5, 9),
            fold_gap: 3.0,
            words: Inset::new(12, 12, 3, 3),
        }
    }
}

/// The size of a line of words and the height of its row.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TextSize {
    pub size: f32,
    pub line: f32,
}

impl TextSize {
    const fn new(size: f32, line: f32) -> TextSize {
        TextSize { size, line }
    }
}

impl Default for TextSize {
    fn default() -> TextSize {
        TextSize::new(13.0, 20.0)
    }
}

/// The measures of a page read as a document (`look::document`), at the built-in text size: a
/// larger or smaller `fonts.body.size` moves them all by the same share.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Page {
    /// The column of running text, the margin around it and the gap between the parts of the page.
    pub column: f32,
    pub margin: f32,
    pub gap: f32,
    /// The column of references and notes beside the text, the room between the two, and the
    /// width of the page from which it stands there. Not drawn yet.
    pub beside: f32,
    pub beside_gap: f32,
    pub beside_from: f32,
    /// Between the paragraphs of a section, and below its head.
    pub block_gap: f32,
    pub head_gap: f32,
    /// Between the lines of the head of a document, and in a figure.
    pub small_gap: f32,
    /// Between the number of a section and its title.
    pub number_gap: f32,
    /// The side of the sign in front of the state.
    pub sign: f32,
    /// Above and below a formula.
    pub formula_pad: f32,
    /// Above and below a figure, on top of the gap of its section.
    pub figure_margin: f32,
    /// The least height of a row of a table and of the line of the state.
    pub row: f32,
    /// The room in a cell of a table, at its side and above and below.
    pub cell_pad_x: f32,
    pub cell_pad_y: f32,
    /// Below the line over the notes, and between the notes.
    pub notes_top: f32,
    pub notes_gap: f32,
    /// The columns of the marks of the notes and of the codes of the references.
    pub mark_column: f32,
    pub code_column: f32,
    /// Captions, tables, notes and references.
    pub body: TextSize,
    /// The running text of the document.
    pub reading: TextSize,
    /// The title of a section.
    pub chapter: TextSize,
    /// The title of the document.
    pub headline: TextSize,
}

impl Default for Page {
    fn default() -> Page {
        Page {
            column: 600.0,
            margin: 32.0,
            gap: 32.0,
            beside: 280.0,
            beside_gap: 48.0,
            beside_from: 1200.0,
            block_gap: 16.0,
            head_gap: 8.0,
            small_gap: 8.0,
            number_gap: 12.0,
            sign: 16.0,
            formula_pad: 4.0,
            figure_margin: 8.0,
            row: 32.0,
            cell_pad_x: 12.0,
            cell_pad_y: 4.0,
            notes_top: 12.0,
            notes_gap: 4.0,
            mark_column: 16.0,
            code_column: 72.0,
            body: TextSize::new(13.0, 20.0),
            reading: TextSize::new(17.0, 26.0),
            chapter: TextSize::new(20.0, 28.0),
            headline: TextSize::new(24.0, 32.0),
        }
    }
}

/// How the small marks of the window speak: origins, states, numbers and record text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Marks {
    /// Badges and numbers are grey, a state keeps the colour of its sign and words but has no
    /// tinted ground, and record text in a list is in ordinary small letters, not in code
    /// letters. Off by default.
    pub quiet: bool,
}

/// All tokens. JSON may give any subset: missing fields keep their default, unknown ones are an
/// error (a typo should not pass silently).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Theme {
    pub colors: Colors,
    pub fonts: Fonts,
    pub space: Space,
    pub sizes: Sizes,
    pub controls: Controls,
    pub stack: Stack,
    pub page: Page,
    pub radius: Radius,
    pub shadows: Shadows,
    pub marks: Marks,
}

impl Theme {
    /// A theme from JSON. Any key the text leaves out keeps the built-in value, at every depth (a
    /// partial font role keeps its own size, not the size a bare `FontSpec` would have).
    pub fn from_json(text: &str) -> Result<Theme, String> {
        let given: Value = serde_json::from_str(text).map_err(|e| format!("theme JSON: {e}"))?;
        let mut merged = serde_json::to_value(Theme::default()).unwrap_or(Value::Null);
        overlay(&mut merged, given);
        serde_json::from_value(merged).map_err(|e| format!("theme JSON: {e}"))
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// The JSON of the tokens that differ from `base`: an object keeps only its differing children,
    /// and nothing differing gives `{}`. A profile file is this, taken against the built-in theme.
    pub fn diff_json(&self, base: &Theme) -> String {
        let value = serde_json::to_value(self).unwrap_or(Value::Null);
        let base = serde_json::to_value(base).unwrap_or(Value::Null);
        let diff = json_diff(&value, &base).unwrap_or_else(|| Value::Object(Default::default()));
        serde_json::to_string_pretty(&diff).unwrap_or_default()
    }
}

/// Writes `over` onto `base`: objects merge key by key, anything else replaces.
fn overlay(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(b), Value::Object(o)) => {
            for (k, v) in o {
                overlay(b.entry(k).or_insert(Value::Null), v);
            }
        }
        (base, over) => *base = over,
    }
}

/// The part of `v` that differs from `base`, or `None` when nothing does.
fn json_diff(v: &Value, base: &Value) -> Option<Value> {
    match (v, base) {
        (Value::Object(a), Value::Object(b)) => {
            let map: serde_json::Map<String, Value> = a
                .iter()
                .filter_map(|(k, x)| match b.get(k) {
                    Some(y) => json_diff(x, y).map(|d| (k.clone(), d)),
                    None => Some((k.clone(), x.clone())),
                })
                .collect();
            (!map.is_empty()).then_some(Value::Object(map))
        }
        _ => (v != base).then(|| v.clone()),
    }
}

static CURRENT: LazyLock<RwLock<Theme>> = LazyLock::new(|| RwLock::new(Theme::default()));
/// Bumped by every `set`; `apply` re-styles a context whose last generation differs.
static GENERATION: AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
thread_local! {
    static OF_THIS_TEST: std::cell::RefCell<Option<Theme>> = const { std::cell::RefCell::new(None) };
}

/// Runs `test` with `theme` as the current one on this thread only, so that tests that run at the
/// same time keep theirs.
#[cfg(test)]
pub(crate) fn with_local<R>(theme: Theme, test: impl FnOnce() -> R) -> R {
    OF_THIS_TEST.set(Some(theme));
    let out = test();
    OF_THIS_TEST.set(None);
    out
}

/// The built-in theme with the layout of `themes/readable.json`.
#[cfg(test)]
pub(crate) fn readable() -> Theme {
    Theme::from_json(include_str!("../themes/readable.json")).expect("readable.json")
}

/// Reads the current theme.
pub fn with<R>(f: impl FnOnce(&Theme) -> R) -> R {
    #[cfg(test)]
    if let Some(theme) = OF_THIS_TEST.with_borrow(Clone::clone) {
        return f(&theme);
    }
    let guard = CURRENT.read().unwrap_or_else(|e| e.into_inner());
    f(&guard)
}

/// A copy of the current theme.
pub fn current() -> Theme {
    with(Theme::clone)
}

/// Replaces the current theme; every context re-styles on its next frame.
pub fn set(theme: Theme) {
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = theme;
    GENERATION.fetch_add(1, Ordering::SeqCst);
}

macro_rules! color_tokens {
    ($($name:ident => $field:ident),* $(,)?) => {
        $(
            #[inline]
            pub fn $name() -> Color32 {
                with(|t| t.colors.$field.0)
            }
        )*
    };
}

color_tokens! {
    CHROME => chrome,
    PANEL => panel,
    RAISED => raised,
    OVERLAY => overlay,
    HOVER => hover,
    SELECTED => selected,
    LINE => line,
    LINE_STRONG => line_strong,
    TEXT => text,
    TEXT_2 => text_2,
    TEXT_3 => text_3,
    TEXT_DISABLED => text_disabled,
    ACCENT => accent,
    ACCENT_TEXT => accent_text,
    ACCENT_SOFT => accent_soft,
    GREEN => green,
    ROSE => rose,
    AMBER => amber,
    BLUE => blue,
    KIND_CLAIMS => kind_claims,
    KIND_QUESTIONS => kind_questions,
    KIND_TASKS => kind_tasks,
    KIND_SOURCES => kind_sources,
    KIND_DECISIONS => kind_decisions,
    KIND_CONFLICTS => kind_conflicts,
    KIND_EXPERIMENT => kind_experiment,
    KIND_RUN => kind_run,
    KIND_DATA => kind_data,
    KIND_RESULT => kind_result,
    KIND_PROJECT => kind_project,
}

/// The colour of a status pill (its fill is a dark tint of it, its text a paler one).
pub fn status_color(status: &str) -> Color32 {
    match status {
        "open" => TEXT_3(),
        "proposed" => AMBER(),
        "reported" | "accepted" | "done" | "closed" => GREEN(),
        "withdrawn" | "rejected" | "retracted" | "contested" => ROSE(),
        _ => TEXT_3(),
    }
}

/// The colour of a record kind (plural or singular word). Kinds only the graph uses take the
/// colour of their family.
pub fn kind_color(kind: &str) -> Color32 {
    match kind {
        "claims" | "claim" | "registry claim" | "hypotheses" | "hypothesis" => KIND_CLAIMS(),
        "questions" | "question" => KIND_QUESTIONS(),
        "tasks" | "task" => KIND_TASKS(),
        "sources" | "source" | "datasets" | "dataset" | "findings" | "finding" => KIND_SOURCES(),
        "decisions" | "decision" | "experiments" | "experiment" => KIND_DECISIONS(),
        "conflicts" | "conflict" => KIND_CONFLICTS(),
        "absent" => ROSE(),
        _ => TEXT_3(),
    }
}

/// Draws the palette: every token with its name, for the `palette` snapshot test.
#[doc(hidden)]
pub fn palette_gallery(ui: &mut egui::Ui) {
    apply(ui.ctx());
    let surfaces = [
        ("CHROME", CHROME()),
        ("PANEL", PANEL()),
        ("RAISED", RAISED()),
        ("OVERLAY", OVERLAY()),
        ("HOVER", HOVER()),
        ("SELECTED", SELECTED()),
    ];
    let paint_text = |ui: &egui::Ui, at: egui::Pos2, text: &str, font: FontId, color: Color32| {
        ui.painter()
            .text(at, egui::Align2::LEFT_CENTER, text, font, color)
    };
    ui.painter()
        .rect_filled(ui.max_rect(), CornerRadius::ZERO, PANEL());
    ui.add_space(space::S());
    ui.label(caption("SURFACES AND TEXT"));
    for (name, fill) in surfaces {
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
        let y = rect.center().y;
        let mut x = rect.left() + space::S();
        paint_text(
            ui,
            egui::pos2(x, y),
            name,
            crate::fonts::font(Role::Pill),
            TEXT(),
        );
        x += 80.0;
        for (label, color) in [
            ("TEXT", TEXT()),
            ("TEXT_2", TEXT_2()),
            ("TEXT_3", TEXT_3()),
            ("DISABLED", TEXT_DISABLED()),
        ] {
            let r = paint_text(
                ui,
                egui::pos2(x, y),
                label,
                FontId::proportional(size::BODY()),
                color,
            );
            x += r.width() + space::M();
        }
    }
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 18.0), egui::Sense::hover());
    let mut x = rect.left() + space::S();
    for (name, color) in [("LINE", LINE()), ("LINE_STRONG", LINE_STRONG())] {
        let sw = egui::Rect::from_min_size(egui::pos2(x, rect.top() + 6.0), egui::vec2(48.0, 2.0));
        ui.painter().rect_filled(sw, CornerRadius::ZERO, color);
        let r = paint_text(
            ui,
            egui::pos2(x + 54.0, rect.center().y),
            name,
            crate::fonts::font(Role::Small),
            TEXT_3(),
        );
        x += 54.0 + r.width() + space::L();
    }
    ui.add_space(space::S());
    ui.label(caption("ACCENT"));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::hover());
    let mut x = rect.left() + space::S();
    for (name, fill, fg) in [
        ("ACCENT", ACCENT(), TEXT()),
        ("ACCENT_SOFT", ACCENT_SOFT(), ACCENT_TEXT()),
        ("SELECTED", SELECTED(), ACCENT_TEXT()),
    ] {
        let r = egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(112.0, 26.0));
        ui.painter()
            .rect_filled(r, CornerRadius::same(radius::WIDGET()), fill);
        paint_text(
            ui,
            egui::pos2(x + 8.0, rect.center().y),
            name,
            crate::fonts::font(Role::Button),
            fg,
        );
        x += 120.0;
    }
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), egui::Sense::hover());
    paint_text(
        ui,
        egui::pos2(rect.left() + space::S(), rect.center().y),
        "ACCENT_TEXT: links, focus line, active rail icon",
        FontId::proportional(size::BODY()),
        ACCENT_TEXT(),
    );
    ui.add_space(space::S());
    ui.label(caption("STATUS"));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::hover());
    let mut x = rect.left() + space::S();
    for status in ["open", "proposed", "reported", "rejected"] {
        let color = status_color(status);
        let galley =
            ui.painter()
                .layout_no_wrap(status.to_owned(), crate::fonts::font(Role::Pill), color);
        let pill = egui::Rect::from_min_size(
            egui::pos2(x, rect.top() + 2.0),
            galley.size() + egui::vec2(16.0, 4.0),
        );
        ui.painter().rect_filled(
            pill,
            CornerRadius::same(radius::PILL()),
            color.gamma_multiply(0.2),
        );
        ui.painter()
            .galley(pill.center() - galley.size() / 2.0, galley, color);
        x = pill.right() + space::S();
    }
    ui.add_space(space::S());
    ui.label(caption("KINDS (ICON COLOUR)"));
    for chunk in [
        ["claims", "questions", "tasks"],
        ["sources", "decisions", "conflicts"],
    ] {
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), egui::Sense::hover());
        let mut x = rect.left() + space::S();
        for kind in chunk {
            ui.painter()
                .circle_filled(egui::pos2(x + 6.0, rect.center().y), 6.0, kind_color(kind));
            let r = paint_text(
                ui,
                egui::pos2(x + 18.0, rect.center().y),
                kind,
                FontId::proportional(size::BODY()),
                TEXT(),
            );
            x += 18.0 + r.width() + space::L();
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
        FontId::proportional(size::BODY()),
        TEXT(),
    );
    ui.add_space(space::S());
    ui.label(caption("TYPE SCALE"));
    for role in Role::ALL {
        let spec = with(|t| t.fonts.spec(role).clone());
        let text = format!("{} {} {}", role.key(), spec.size, spec.weight);
        ui.label(
            egui::RichText::new(text)
                .font(crate::fonts::font(role))
                .color(TEXT()),
        );
    }
}

/// Draws the component gallery (docs/THEME.md T7), for the `gallery` snapshot test.
#[doc(hidden)]
pub fn gallery(ui: &mut egui::Ui) {
    apply(ui.ctx());
    crate::widgets::gallery(ui);
}

/// Styles `ctx` from the current theme: once, and again after every `set`.
pub fn apply(ctx: &egui::Context) {
    let flag = egui::Id::unique("pulse-themed");
    let generation = GENERATION.load(Ordering::SeqCst);
    let last = ctx.data(|d| d.get_temp::<u64>(flag));
    if last == Some(generation) {
        return;
    }
    if last.is_none() {
        // SVG icons (the rail) load through egui_extras.
        egui_extras::install_image_loaders(ctx);
        // A character no font has draws a box; it never panics (kittest would otherwise panic).
        ctx.set_missing_glyph_policy(egui::epaint::text::MissingGlyphPolicy::Tofu);
    }
    ctx.data_mut(|d| d.insert_temp(flag, generation));
    let t = current();
    crate::fonts::install(ctx, &t.fonts);
    let c = &t.colors;
    let mut v = egui::Visuals::dark();
    v.panel_fill = c.panel.0;
    v.window_fill = c.overlay.0;
    v.window_stroke = egui::Stroke::new(1.0, c.line_strong.0);
    v.window_corner_radius = CornerRadius::same(t.radius.window);
    v.window_shadow = t.shadows.window.egui();
    v.popup_shadow = t.shadows.popup.egui();
    v.extreme_bg_color = c.raised.0;
    v.faint_bg_color = c.raised.0;
    // Widgets: flat fills on the tinted greys, a violet press, pale text.
    v.widgets.inactive.bg_fill = c.raised.0;
    v.widgets.inactive.weak_bg_fill = c.raised.0;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, c.line_strong.0);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, c.text.0);
    v.widgets.hovered.bg_fill = c.hover.0;
    v.widgets.hovered.weak_bg_fill = c.hover.0;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, c.line_strong.0);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, c.text.0);
    v.widgets.active.bg_fill = c.selected.0;
    v.widgets.active.weak_bg_fill = c.selected.0;
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0, c.accent_text.0);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0, c.text.0);
    v.widgets.open.weak_bg_fill = c.raised.0;
    v.selection.bg_fill = c.selected.0;
    v.selection.stroke = egui::Stroke::new(1.0, c.text.0);
    v.hyperlink_color = c.accent_text.0;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, c.line.0);
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, c.text.0);
    let r = CornerRadius::same(t.radius.widget);
    v.widgets.noninteractive.corner_radius = r;
    v.widgets.inactive.corner_radius = r;
    v.widgets.hovered.corner_radius = r;
    v.widgets.active.corner_radius = r;
    v.widgets.open.corner_radius = r;
    ctx.set_visuals(v);
    let sp = &t.space;
    let f = &t.fonts;
    let font = |role: Role| FontId::new(f.spec(role).size, crate::fonts::family(role));
    ctx.all_styles_mut(|s| {
        // One spacing scale (`space`) and one type scale (`fonts`) for every panel.
        s.spacing.item_spacing = egui::vec2(sp.s, sp.xs + 2.0);
        s.spacing.button_padding = egui::vec2(sp.m - 2.0, sp.xs);
        s.spacing.interact_size.y = t.sizes.interact_height.max(t.controls.field);
        s.spacing.icon_spacing = sp.xs + 2.0;
        s.spacing.window_margin = egui::Margin::same(sp.l as i8);
        s.spacing.menu_margin = egui::Margin::same(sp.s as i8);
        s.text_styles.insert(TextStyle::Body, font(Role::Body));
        s.text_styles.insert(TextStyle::Monospace, font(Role::Mono));
        s.text_styles.insert(TextStyle::Button, font(Role::Button));
        s.text_styles.insert(TextStyle::Small, font(Role::Small));
        s.text_styles.insert(TextStyle::Heading, font(Role::Title));
    });
}

/// The spacing scale (docs/THEME-COMPARE.md section 3): every margin and gap is one of these.
pub mod space {
    use super::with;
    pub fn XS() -> f32 {
        with(|t| t.space.xs)
    }
    pub fn S() -> f32 {
        with(|t| t.space.s)
    }
    pub fn M() -> f32 {
        with(|t| t.space.m)
    }
    pub fn L() -> f32 {
        with(|t| t.space.l)
    }
    pub fn XL() -> f32 {
        with(|t| t.space.xl)
    }
}

/// The type scale and the repeated heights, in points.
pub mod size {
    use super::with;
    /// Tracked uppercase captions.
    pub fn CAPTION() -> f32 {
        with(|t| t.fonts.caption.size)
    }
    /// Hints and detail text.
    pub fn SMALL() -> f32 {
        with(|t| t.fonts.small.size)
    }
    /// Text, rows, buttons.
    pub fn BODY() -> f32 {
        with(|t| t.fonts.body.size)
    }
    /// The Inspector's record title, dialog titles.
    pub fn TITLE() -> f32 {
        with(|t| t.fonts.title.size)
    }
    /// Count badges: their box height.
    pub fn BADGE_HEIGHT() -> f32 {
        with(|t| t.sizes.badge_height)
    }
    /// Line height of running text, as a factor of the font size.
    pub fn LEADING() -> f32 {
        with(|t| t.fonts.leading)
    }
    /// Rows of trees, lists and suggestions.
    pub fn ROW() -> f32 {
        with(|t| t.sizes.row)
    }
    /// Rows of the queue table.
    pub fn TABLE_ROW() -> f32 {
        with(|t| t.sizes.table_row)
    }
    pub fn BAND() -> f32 {
        with(|t| t.sizes.band)
    }
    pub fn BAND_GAP() -> f32 {
        with(|t| t.sizes.band_gap)
    }
    /// Inner margin of every panel.
    pub fn PAD() -> f32 {
        with(|t| t.sizes.panel_pad)
    }
    pub fn TAB_BAR() -> f32 {
        with(|t| t.sizes.tab_bar)
    }
    pub fn PILL_HEIGHT() -> f32 {
        with(|t| t.sizes.pill_height)
    }
    pub fn BUTTON_HEIGHT() -> f32 {
        with(|t| t.sizes.button_height)
    }
    pub fn FIELD_HEIGHT() -> f32 {
        with(|t| t.sizes.field_height)
    }
}

/// Corner radii.
pub mod radius {
    use super::with;
    pub fn WIDGET() -> u8 {
        with(|t| t.radius.widget)
    }
    pub fn PILL() -> u8 {
        with(|t| t.radius.pill)
    }
    pub fn BADGE() -> u8 {
        with(|t| t.radius.badge)
    }
    pub fn CHIP() -> u8 {
        with(|t| t.radius.chip)
    }
    pub fn CARD() -> u8 {
        with(|t| t.radius.card)
    }
    pub fn POPUP() -> u8 {
        with(|t| t.radius.popup)
    }
}

/// Running text (a statement, a body, a description): body size at the theme's leading, wrapped
/// to the available width, in `color`. egui's default leading is about 1.2, which reads cramped.
pub fn paragraph(text: &str, color: Color32) -> egui::WidgetText {
    leaded(text, color, size::LEADING())
}

/// `paragraph` with its own line height factor.
pub fn leaded(text: &str, color: Color32, leading: f32) -> egui::WidgetText {
    let mut job = egui::text::LayoutJob::default();
    let font_id = crate::fonts::font(Role::Body);
    let line_height = Some(font_id.size * leading);
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id,
            color,
            line_height,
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
    d.separator.color_idle = LINE();
    d.separator.color_hovered = ACCENT_TEXT();
    d.separator.color_dragged = ACCENT_TEXT();
    d.tab_bar.bg_fill = CHROME();
    d.tab_bar.height = size::TAB_BAR();
    d.tab_bar.hline_color = LINE();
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
    d.tab.inactive = tab(CHROME(), TEXT_3());
    d.tab.inactive_with_kb_focus = tab(CHROME(), TEXT_3());
    d.tab.hovered = tab(HOVER(), TEXT());
    d.tab.active = tab(PANEL(), TEXT_2());
    d.tab.active_with_kb_focus = tab(PANEL(), TEXT_2());
    // The shell paints the focused tab's violet top rule; keep dock's own focus distinct by
    // using the brighter text only there. This also keeps an active-but-unfocused tab legible.
    d.tab.focused = tab(PANEL(), TEXT());
    d.tab.focused_with_kb_focus = tab(PANEL(), TEXT());
    d.tab.hline_below_active_tab_name = false;
    d.tab.tab_body.bg_fill = PANEL();
    d.tab.tab_body.stroke = egui::Stroke::NONE;
    d.tab.tab_body.corner_radius = CornerRadius::ZERO;
    d.tab.tab_body.inner_margin = egui::Margin::ZERO;
    d.buttons.close_tab_color = TEXT_3();
    d.buttons.close_tab_active_color = TEXT();
    d.buttons.close_tab_bg_fill = HOVER();
    d.overlay.selection_color = ACCENT_TEXT().gamma_multiply(0.35);
    d
}

/// A section caption as in the prototype ("RESEARCH EXPLORER"): the caption role (small, medium,
/// tracked), in the caption colour. The text is drawn as given, so its accessible name stays the
/// same.
pub fn caption(text: &str) -> egui::WidgetText {
    let mut job = egui::text::LayoutJob::default();
    let tracking = with(|t| t.fonts.caption.letter_spacing);
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: crate::fonts::font(Role::Caption),
            color: TEXT_2(),
            extra_letter_spacing: tracking,
            ..Default::default()
        },
    );
    job.into()
}

/// A heading inside a panel: the title face at `size`, in the strong text colour.
pub fn heading(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text)
        .font(crate::fonts::sized(Role::Title, size))
        .color(TEXT())
}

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

/// The WCAG contrast ratio of two colours, from 1 (none) to 21 (black on white).
pub fn contrast(a: Color32, b: Color32) -> f64 {
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The lowest contrast of `c` on the six surfaces of `theme` (chrome to selected).
pub fn min_contrast_on_surfaces(theme: &Theme, c: Color32) -> f64 {
    let s = &theme.colors;
    [s.chrome, s.panel, s.raised, s.overlay, s.hover, s.selected]
        .iter()
        .map(|surface| contrast(c, surface.0))
        .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_readable_on_every_surface() {
        let c = Colors::default();
        let surfaces = [
            ("CHROME", c.chrome),
            ("PANEL", c.panel),
            ("RAISED", c.raised),
            ("OVERLAY", c.overlay),
            ("HOVER", c.hover),
            ("SELECTED", c.selected),
        ];
        for (sn, s) in surfaces {
            for (tn, t) in [("TEXT", c.text), ("TEXT_2", c.text_2), ("TEXT_3", c.text_3)] {
                let r = contrast(t.0, s.0);
                assert!(r >= 4.5, "{tn} on {sn}: {r:.2}");
            }
        }
    }

    #[test]
    fn status_and_kind_colours_are_readable_on_the_panel() {
        let c = Colors::default();
        let all = [
            ("GREEN", c.green),
            ("ROSE", c.rose),
            ("AMBER", c.amber),
            ("BLUE", c.blue),
            ("KIND_CLAIMS", c.kind_claims),
            ("KIND_QUESTIONS", c.kind_questions),
            ("KIND_TASKS", c.kind_tasks),
            ("KIND_SOURCES", c.kind_sources),
            ("KIND_DECISIONS", c.kind_decisions),
            ("KIND_CONFLICTS", c.kind_conflicts),
            ("KIND_EXPERIMENT", c.kind_experiment),
            ("KIND_RUN", c.kind_run),
            ("KIND_DATA", c.kind_data),
            ("KIND_RESULT", c.kind_result),
            ("KIND_PROJECT", c.kind_project),
            ("ACCENT_TEXT", c.accent_text),
        ];
        for (n, col) in all {
            let r = contrast(col.0, c.panel.0);
            assert!(r >= 4.5, "{n} on PANEL: {r:.2}");
        }
    }

    #[test]
    fn the_default_theme_survives_a_json_round_trip() {
        let t = Theme::default();
        assert_eq!(Theme::from_json(&t.to_json()).unwrap(), t);
    }

    #[test]
    fn partial_json_overrides_only_what_it_names() {
        let t = Theme::from_json(r##"{"colors": {"text": "#ffffff"}, "radius": {"pill": 9}}"##)
            .unwrap();
        assert_eq!(t.colors.text, Rgb::new(0xff, 0xff, 0xff));
        assert_eq!(t.radius.pill, 9);
        assert_eq!(t.colors.panel, Colors::default().panel);
        assert_eq!(t.fonts, Fonts::default());
    }

    #[test]
    fn bad_json_is_refused_with_a_reason() {
        let e = Theme::from_json(r##"{"colors": {"text": "white"}}"##).unwrap_err();
        assert!(e.contains("#rrggbb"), "{e}");
        let e = Theme::from_json(r#"{"radius": {"pil": 9}}"#).unwrap_err();
        assert!(e.contains("pil"), "{e}");
    }

    #[test]
    fn a_default_theme_diff_is_empty() {
        assert_eq!(Theme::default().diff_json(&Theme::default()), "{}");
    }

    #[test]
    fn the_diff_keeps_only_what_differs() {
        let mut t = Theme::default();
        t.radius.pill = 9;
        let text = t.diff_json(&Theme::default());
        assert_eq!(text, "{\n  \"radius\": {\n    \"pill\": 9\n  }\n}");
        assert_eq!(Theme::from_json(&text).unwrap(), t);
    }

    #[test]
    fn a_partial_font_role_keeps_its_own_size() {
        // A bare FontSpec would default to 13 points; the caption keeps its 11.
        let t = Theme::from_json(r#"{"fonts": {"caption": {"weight": 600}}}"#).unwrap();
        assert_eq!(t.fonts.caption.weight, 600);
        assert_eq!(t.fonts.caption.size, 11.0);
        assert_eq!(t.fonts.caption.letter_spacing, 0.5);
    }

    #[test]
    fn every_profile_is_a_partial_theme_that_differs_from_the_default() {
        let dir = crate::devtool::profiles_dir();
        let mut seen = 0;
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let t = Theme::from_json(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_ne!(t, Theme::default(), "{}", path.display());
            let back = Theme::from_json(&t.diff_json(&Theme::default())).unwrap();
            assert_eq!(back, t, "{}", path.display());
            seen += 1;
        }
        assert!(seen >= 6, "only {seen} profiles in {}", dir.display());
    }

    fn readable_json() -> String {
        std::fs::read_to_string(crate::devtool::profiles_dir().join("readable.json")).unwrap()
    }

    /// Every colour of the window and the colour of the mockup it stands for. The mockup has no
    /// colour of tasks and of decisions: a task is of "everything else", a decision of the claims.
    const COLOURS_OF_THE_MOCKUP: [(&str, &str); 30] = [
        ("chrome", "chrome"),
        ("panel", "panel"),
        ("raised", "raised"),
        ("overlay", "overlay"),
        ("hover", "hover"),
        ("selected", "selected"),
        ("line", "line"),
        ("line_strong", "line_strong"),
        ("text", "text"),
        ("text_2", "text_2"),
        ("text_3", "text_3"),
        ("text_disabled", "text_disabled"),
        ("accent", "accent"),
        ("accent_text", "accent_text"),
        ("accent_soft", "accent_soft"),
        ("green", "green"),
        ("rose", "rose"),
        ("amber", "amber"),
        ("blue", "blue"),
        ("kind_claims", "kind_claim"),
        ("kind_questions", "kind_question"),
        ("kind_tasks", "kind_other"),
        ("kind_sources", "kind_other"),
        ("kind_decisions", "kind_claim"),
        ("kind_conflicts", "kind_conflict"),
        ("kind_experiment", "kind_experiment"),
        ("kind_run", "kind_run"),
        ("kind_data", "kind_data"),
        ("kind_result", "kind_result"),
        ("kind_project", "kind_project"),
    ];

    fn mockup_tokens() -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../design/mockup/workbench/theme/tokens.json");
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn the_readable_theme_has_the_colours_of_the_mockup_and_changes_nothing_else_unasked() {
        let t = Theme::from_json(&readable_json()).unwrap();
        let c = t.controls;
        assert_eq!(
            [c.compact, c.control, c.item, c.target],
            [28.0, 36.0, 44.0, 24.0]
        );
        let p = t.page;
        assert_eq!(p.column, 712.0);
        assert_eq!([p.margin, p.gap], [32.0, 32.0]);
        assert_eq!(
            [p.beside, p.beside_gap, p.beside_from],
            [280.0, 48.0, 1200.0]
        );
        assert_eq!(p.reading, TextSize::new(17.0, 26.0));
        assert_eq!(p.chapter, TextSize::new(20.0, 28.0));
        assert_eq!(p.headline, TextSize::new(24.0, 32.0));

        let tokens = mockup_tokens();
        let ours = serde_json::to_value(&t.colors).unwrap();
        // No colour of the window is left out of the list.
        assert_eq!(ours.as_object().unwrap().len(), COLOURS_OF_THE_MOCKUP.len());
        for (field, token) in COLOURS_OF_THE_MOCKUP {
            let want = tokens["colors"][token]["value"].as_str();
            assert!(want.is_some(), "tokens.json has no colour {token}");
            assert_eq!(ours[field].as_str(), want, "{field} against {token}");
        }

        // The type differs only in the sizes of the mockup, the weight of its captions and
        // their tracking: families, faces, nudges and leading are those of the built-in theme.
        let mut fonts = Fonts::default();
        fonts.small.size = 12.0;
        fonts.caption.weight = 500;
        fonts.caption.size = 12.0;
        fonts.caption.letter_spacing = 0.6;
        fonts.title.size = 17.0;
        fonts.mono.size = 12.0;
        assert_eq!(t.fonts, fonts);

        // Corners, shadows, spacing and the other heights stay as they are.
        let rest = Theme {
            colors: Colors::default(),
            fonts: Fonts::default(),
            controls: Controls::default(),
            stack: Stack::default(),
            page: Page::default(),
            marks: Marks::default(),
            ..t
        };
        assert_eq!(rest, Theme::default());
        assert!(t.marks.quiet);
    }

    #[test]
    fn the_text_of_the_readable_theme_is_readable_on_every_ground() {
        let t = Theme::from_json(&readable_json()).unwrap();
        let c = &t.colors;
        for (name, ink, least) in [
            ("text", c.text, 7.0),
            ("text_2", c.text_2, 4.5),
            ("text_3", c.text_3, 4.5),
            ("accent_text", c.accent_text, 4.5),
        ] {
            let lowest = min_contrast_on_surfaces(&t, ink.0);
            assert!(lowest >= least, "{name} at {lowest:.2}:1");
        }
        for (name, ink) in [
            ("text_disabled", c.text_disabled),
            ("green", c.green),
            ("rose", c.rose),
            ("amber", c.amber),
            ("blue", c.blue),
            ("kind_claims", c.kind_claims),
            ("kind_conflicts", c.kind_conflicts),
        ] {
            let least = if name == "text_disabled" { 3.0 } else { 4.5 };
            let r = contrast(ink.0, c.panel.0);
            assert!(r >= least, "{name} on panel: {r:.2}:1");
        }
        // The words of the primary button.
        let r = contrast(c.text.0, c.accent.0);
        assert!(r >= 4.5, "text on accent: {r:.2}:1");
        // Quiet marks: a state without a ground stands on any surface, a number on a grey one.
        for (name, ink) in [("green", c.green), ("rose", c.rose), ("amber", c.amber)] {
            let lowest = min_contrast_on_surfaces(&t, ink.0);
            assert!(lowest >= 4.5, "{name} at {lowest:.2}:1");
        }
        for (name, ink, ground) in [
            ("text_2 on a badge", c.text_2, c.overlay),
            ("text_3 on a badge", c.text_3, c.overlay),
            ("text_2 on a number", c.text_2, c.line),
            ("text on a number on an icon", c.text, c.line_strong),
        ] {
            let r = contrast(ink.0, ground.0);
            assert!(r >= 4.5, "{name}: {r:.2}:1");
        }
    }

    #[test]
    fn every_gap_of_the_readable_theme_is_on_the_scale() {
        let t = Theme::from_json(&readable_json()).unwrap();
        let s = &t.space;
        // Nothing, the spacing scale, and 32 as the margin of a page and between its sections.
        let scale = [0.0, s.xs, s.s, s.m, s.l, s.xl, 32.0];
        let k = t.stack;
        let mut gaps = vec![
            ("stack.page", f32::from(k.page)),
            ("stack.wide_page", f32::from(k.wide_page)),
            ("stack.side_gap", k.side_gap),
            ("stack.fold_gap", k.fold_gap),
        ];
        for (name, i) in [
            ("stack.feed", k.feed),
            ("stack.head", k.head),
            ("stack.note", k.note),
            ("stack.side", k.side),
            ("stack.fold", k.fold),
            ("stack.words", k.words),
        ] {
            gaps.extend([i.left, i.right, i.top, i.bottom].map(|v| (name, f32::from(v))));
        }
        // `beside_gap` is not here: the gutter between two columns is 48 (D55).
        let p = t.page;
        gaps.extend([
            ("page.margin", p.margin),
            ("page.gap", p.gap),
            ("page.block_gap", p.block_gap),
            ("page.head_gap", p.head_gap),
            ("page.small_gap", p.small_gap),
            ("page.number_gap", p.number_gap),
            ("page.formula_pad", p.formula_pad),
            ("page.figure_margin", p.figure_margin),
            ("page.cell_pad_x", p.cell_pad_x),
            ("page.cell_pad_y", p.cell_pad_y),
            ("page.notes_top", p.notes_top),
            ("page.notes_gap", p.notes_gap),
        ]);
        for (name, gap) in gaps {
            assert!(scale.contains(&gap), "{name} is {gap}");
        }
    }

    #[test]
    fn the_readable_theme_agrees_with_the_tokens_of_the_mockup() {
        let tokens = mockup_tokens();
        let theme: Value =
            serde_json::to_value(Theme::from_json(&readable_json()).unwrap()).unwrap();
        // `page.gap` is not here: the mockup's token is the gap of a list of sections (24), while
        // its document puts `page.margin` between its parts, as the window does.
        let mut pairs: Vec<(String, String)> = [
            ("page/column", "page/reading"),
            ("page/margin", "page/margin"),
            ("page/gap", "page/margin"),
            ("page/beside", "page/beside"),
            ("page/beside_gap", "page/beside_gap"),
            ("page/beside_from", "page/beside_from"),
            ("page/row", "rows/table"),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .to_vec();
        for name in ["compact", "control", "item", "target"] {
            pairs.push((format!("controls/{name}"), format!("controls/{name}")));
        }
        for role in ["body", "reading", "chapter", "headline"] {
            for part in ["size", "line"] {
                pairs.push((format!("page/{role}/{part}"), format!("type/{role}/{part}")));
            }
        }
        for name in ["xs", "s", "m", "l", "xl"] {
            pairs.push((format!("space/{name}"), format!("space/{name}")));
        }
        // The roles of the window's type that have a counterpart: the window's title is the
        // head of a section of the mockup.
        for (ours, theirs) in [
            ("body", "body"),
            ("small", "small"),
            ("caption", "caption"),
            ("title", "section"),
            ("mono", "mono"),
        ] {
            pairs.push((format!("fonts/{ours}/size"), format!("type/{theirs}/size")));
        }
        pairs.push(("fonts/caption/weight".into(), "type/caption/weight".into()));
        for (ours, theirs) in pairs {
            let get = |v: &Value, at: &str| v.pointer(&format!("/{at}")).and_then(Value::as_f64);
            let want = get(&tokens, &theirs);
            assert!(want.is_some(), "tokens.json has no {theirs}");
            assert_eq!(get(&theme, &ours), want, "{ours} against {theirs}");
        }
    }

    #[test]
    fn high_contrast_text_3_reaches_7_to_1_on_every_surface() {
        let path = crate::devtool::profiles_dir().join("high-contrast.json");
        let t = Theme::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        let r = min_contrast_on_surfaces(&t, t.colors.text_3.0);
        assert!(r >= 7.0, "TEXT_3 at {r:.2}:1");
    }
}
