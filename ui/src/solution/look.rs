//! The parts the workbench is drawn from. One file here is one widget of the mockup
//! (`design/mockup/workbench/viewer/widgets/*.css`) with the same sizes and colours. A part knows only
//! what it is given: no loaded data, no navigation, no page names.
pub(super) mod activity_bar;
mod badge;
pub(super) mod bar;
pub(super) mod breadcrumb;
mod button;
mod card;
pub(super) mod check_item;
pub(super) mod columns;
pub(super) mod command_center;
mod common;
mod count;
pub(super) mod dialog;
pub(super) mod diff;
// Like `paragraph`: the parts of a page read as a document, not drawn by the program yet.
#[allow(dead_code, unused_imports)]
pub(super) mod document;
pub(super) mod editor_group;
pub(super) mod editor_tab;
mod empty;
mod formula;
mod graph;
mod hairline;
pub(super) mod hover_card;
mod key_value;
mod label;
#[cfg(test)]
mod layout_rules;
pub(super) mod legend;
pub(super) mod logo;
mod notice;
mod origin;
mod page_title;
pub(super) mod palette_list;
pub(super) mod panel;
// Nothing in the program draws it yet: the pages read as documents are still to be decided on.
#[allow(dead_code)]
pub(super) mod paragraph;
pub(super) mod peek;
mod pill;
mod plot;
pub(super) mod problem_row;
pub(super) mod quick_fix;
pub(super) mod result_row;
pub(super) mod row;
pub(super) mod row_parts;
mod segmented;
pub(super) mod shade;
pub(super) mod side_panel;
pub(super) mod sign;
pub(super) mod stack;
mod stat;
pub(super) mod status_bar;
// The mockup's `Table`. Nothing draws it since Check results became a list of lines, as in the
// mockup; the page of a data set is the next place that needs it.
#[allow(dead_code)]
pub(super) mod table;
pub(super) mod timeline;
pub(super) mod title_bar;
mod token;
pub(super) mod tree;
pub(super) mod trust_item;
pub(super) mod view_pane;
pub(super) mod workbench;
use super::*;
use crate::fonts::{self, Role};
use eframe::egui::{Color32, CornerRadius, FontId, Response, RichText, Sense, Stroke, WidgetInfo};
pub(super) use {
    badge::badge_on_icon,
    button::{button, button_with_icon, dense, reach, toggle_button, ButtonStyle},
    card::{card, card_with_tools},
    empty::empty,
    formula::formula,
    graph::{graph, Edge, Graph, Node, Picked, Side},
    hairline::hairline,
    key_value::key_value,
    label::label,
    notice::{notice, notice_with},
    origin::{origin, Origin},
    page_title::{page_band, page_title},
    pill::pill,
    plot::{plot, Plot, Series},
    segmented::{segmented, segmented_in_head},
    stat::stat,
    token::{token, token_link},
};

/// The colour a sign, a pill or a row speaks in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Ink {
    Text,
    Muted,
    Accent,
    Green,
    Rose,
    Amber,
    Blue,
    Claim,
    Question,
    Experiment,
    Run,
    Data,
    Finding,
    Conflict,
    Project,
    Other,
}

impl Ink {
    pub fn color(self) -> Color32 {
        match self {
            Self::Text => theme::TEXT(),
            Self::Muted => theme::TEXT_3(),
            Self::Accent => theme::ACCENT_TEXT(),
            Self::Green => theme::GREEN(),
            Self::Rose => theme::ROSE(),
            Self::Amber => theme::AMBER(),
            Self::Blue => theme::BLUE(),
            Self::Claim => theme::KIND_CLAIMS(),
            Self::Question => theme::KIND_QUESTIONS(),
            Self::Experiment => theme::KIND_EXPERIMENT(),
            Self::Run => theme::KIND_RUN(),
            Self::Data => theme::KIND_DATA(),
            Self::Finding => theme::KIND_RESULT(),
            Self::Conflict => theme::KIND_CONFLICTS(),
            Self::Project => theme::KIND_PROJECT(),
            Self::Other => theme::KIND_SOURCES(),
        }
    }

    /// The quiet ground under this ink (`.tinted`).
    pub fn ground(self) -> Color32 {
        mix(self.color(), theme::PANEL(), 0.16)
    }

    /// The border of a quiet ground (`.tinted`).
    pub fn edge(self) -> Stroke {
        Stroke::new(1.0, mix(self.color(), theme::PANEL(), 0.38))
    }
}

/// The theme asks for grey marks and plain record text.
pub(super) fn quiet() -> bool {
    theme::with(|theme| theme.marks.quiet)
}

/// The words of a badge, a state or a caption in `ink`. In quiet marks only a state keeps its
/// colour: violet is left to links, the selection and the main button.
pub(super) fn mark_words(ink: Ink) -> Color32 {
    match ink {
        Ink::Accent | Ink::Blue if quiet() => theme::TEXT_2(),
        _ => ink.color(),
    }
}

/// The ground and the edge of a badge that says where something comes from.
pub(super) fn badge_frame(ink: Ink) -> (Color32, Stroke) {
    if quiet() {
        (theme::OVERLAY(), Stroke::new(1.0, theme::LINE()))
    } else {
        (ink.ground(), ink.edge())
    }
}

/// The ground and the edge of a state: in quiet marks its colour stays on the words alone.
pub(super) fn state_frame(ink: Ink) -> (Color32, Stroke) {
    if quiet() {
        (Color32::TRANSPARENT, Stroke::new(1.0, theme::LINE_STRONG()))
    } else {
        (ink.ground(), ink.edge())
    }
}

/// Record text beside the words of a row: code letters, or ordinary small ones in quiet marks.
pub(super) fn record_font(size: f32) -> FontId {
    if quiet() {
        font(12.0, false)
    } else {
        mono(size)
    }
}

/// `share` of `ink` over `ground`, as the mockup's `color-mix`.
pub(super) fn mix(ink: Color32, ground: Color32, share: f32) -> Color32 {
    ground.lerp_to_gamma(ink, share)
}

/// Text of a given size: regular, or medium when `strong` (the mockup's weights from 550 up).
pub(super) fn text(words: impl Into<String>, size: f32, strong: bool) -> RichText {
    RichText::new(words).font(font(size, strong))
}

pub(super) fn font(size: f32, strong: bool) -> FontId {
    fonts::sized(
        if strong { Role::Title } else { Role::Body },
        size * scale(),
    )
}

pub(super) fn mono(size: f32) -> FontId {
    fonts::sized(Role::Mono, size * scale())
}

/// The parts are drawn at the mockup's sizes; a theme with larger or smaller body text moves them
/// all by the same share. Rows of one line grow with it (`tall`).
fn scale() -> f32 {
    static BUILT_IN: std::sync::LazyLock<f32> =
        std::sync::LazyLock::new(|| theme::Fonts::default().body.size);
    theme::with(|theme| theme.fonts.body.size) / *BUILT_IN
}

/// The height of a row of one line of words, at the theme's text size.
pub(super) fn tall(height: f32) -> f32 {
    (height * scale()).round()
}

/// Small tracked capitals on one line. The accessible name keeps the words as written.
pub(super) fn capitals(
    ui: &mut Ui,
    words: &str,
    size: f32,
    tracking: f32,
    color: Color32,
) -> Response {
    let galley = capitals_galley(ui, words, size, tracking, color, ui.available_width());
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, color);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, words));
    response
}

pub(super) fn capitals_galley(
    ui: &Ui,
    words: &str,
    size: f32,
    tracking: f32,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        words.to_uppercase(),
        egui::TextFormat {
            font_id: font(size, true),
            extra_letter_spacing: tracking,
            color,
            ..Default::default()
        },
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

/// A thin line across the whole width of `rect`, at its bottom.
pub(super) fn line_below(ui: &Ui, rect: egui::Rect) {
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, theme::LINE()),
    );
}

/// The ring of the keyboard, inside the part (`outline-offset: -1px`).
pub(super) fn ring(ui: &Ui, response: &Response, radius: u8) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect,
            CornerRadius::same(radius),
            Stroke::new(1.0, theme::ACCENT_TEXT()),
            egui::StrokeKind::Inside,
        );
    }
}
