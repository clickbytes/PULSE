//! One wrapped paragraph of running text with references inside the sentence, for pages read like a
//! document. The whole paragraph is one `LayoutJob`, so lines break as text does and every piece
//! stands on one baseline; the references are hit areas laid over their own glyphs.
use super::*;
use eframe::egui::{
    pos2,
    text::{LayoutJob, TextFormat},
    Align, Galley, Id, Rect,
};
use std::ops::Range;

#[cfg(test)]
mod tests;

/// The share of the line height a note mark is set in, which decides how far it is raised.
const NOTE_LINE: f32 = 0.7;
/// The size of a note mark, as a share of the text.
const NOTE_SIZE: f32 = 0.68;

/// Sizes at the built-in text size; `look::scale` moves them as it moves the other parts.
#[derive(Clone, Copy, Debug)]
pub(in crate::solution) struct Style {
    pub size: f32,
    pub line_height: f32,
    /// The widest a line may be; a narrower room wins.
    pub column: f32,
}

/// The values to try (`docs/UX-RESEARCH-PL.md`, section 5).
impl Default for Style {
    fn default() -> Self {
        Self {
            size: 17.0,
            line_height: 26.0,
            column: 600.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(in crate::solution) enum Piece<'a> {
    Text(&'a str),
    Strong(&'a str),
    /// A record named inside the sentence. It is a link: `target` comes back when it is opened.
    Reference {
        label: &'a str,
        target: &'a str,
        hover: &'a str,
    },
    /// A small raised letter.
    Note(&'a str),
}

impl<'a> Piece<'a> {
    fn words(self) -> &'a str {
        match self {
            Self::Text(words) | Self::Strong(words) | Self::Note(words) => words,
            Self::Reference { label, .. } => label,
        }
    }
}

/// Draws the paragraph and returns the target of the reference opened in this frame, by a click,
/// by Enter or Space on the focused reference, or by a screen reader.
pub(in crate::solution) fn paragraph<'a>(
    ui: &mut Ui,
    pieces: &[Piece<'a>],
    style: &Style,
) -> Option<&'a str> {
    let job = job(pieces, style, ui.available_width());
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let (rect, whole) = ui.allocate_exact_size(galley.size(), Sense::hover());
    // The text is taken from the galley only when something asks for it.
    whole.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, galley.text()));
    ui.painter().galley(rect.min, galley.clone(), theme::TEXT());

    let mut opened = None;
    // Glyphs are one for each `char`, so a piece is found by counting chars.
    let mut start = 0;
    for (index, piece) in pieces.iter().enumerate() {
        let chars = start..start + piece.words().chars().count();
        start = chars.end;
        let Piece::Reference {
            label,
            target,
            hover,
        } = *piece
        else {
            continue;
        };
        let id = whole.id.with(("reference", index));
        if reference(ui, id, &galley, rect.min, chars, label, hover) {
            opened = Some(target);
        }
    }
    opened
}

fn job(pieces: &[Piece<'_>], style: &Style, room: f32) -> LayoutJob {
    let scale = scale();
    let line = (style.line_height * scale).round();
    let mut job = LayoutJob::default();
    job.wrap.max_width = room.min(style.column * scale).max(0.0);
    for piece in pieces {
        let (size, strong, color) = match piece {
            Piece::Text(_) => (style.size, false, theme::TEXT()),
            Piece::Strong(_) => (style.size, true, theme::TEXT()),
            Piece::Reference { .. } => (style.size, false, theme::ACCENT_TEXT()),
            Piece::Note(_) => (style.size * NOTE_SIZE, false, theme::TEXT_3()),
        };
        let mut format = TextFormat {
            font_id: font(size, strong),
            line_height: Some(line),
            color,
            ..Default::default()
        };
        if matches!(piece, Piece::Note(_)) {
            // A lower line of its own, set at the top of the row, raises the letter.
            format.line_height = Some((line * NOTE_LINE).round());
            format.valign = Align::TOP;
        }
        job.append(piece.words(), 0.0, format);
    }
    job
}

/// What the `chars` of the galley cover, one rectangle for each row they are on, with the galley at
/// its own origin. Spaces at the ends of a row are left out.
fn runs(galley: &Galley, chars: Range<usize>) -> impl Iterator<Item = Rect> + '_ {
    let mut before = 0;
    galley.rows.iter().filter_map(move |row| {
        let first = before;
        before += row.char_count_including_newline().0;
        let from = chars.start.saturating_sub(first).min(row.glyphs.len());
        let to = chars.end.saturating_sub(first).min(row.glyphs.len());
        let mut ink = row.glyphs[from..to]
            .iter()
            .filter(|glyph| !glyph.chr.is_whitespace());
        let head = ink.next()?;
        let right = ink.next_back().unwrap_or(head).max_x();
        Some(Rect::from_min_max(
            pos2(row.pos.x + head.pos.x, row.pos.y),
            pos2(row.pos.x + right, row.pos.y + row.size.y),
        ))
    })
}

/// The hit areas, the ring and the accessibility node of one reference. True when it is opened.
fn reference(
    ui: &Ui,
    id: Id,
    galley: &Galley,
    origin: egui::Pos2,
    chars: Range<usize>,
    label: &str,
    hover: &str,
) -> bool {
    let rects = || runs(galley, chars.clone()).map(|run| run.translate(origin.to_vec2()));
    let mut rows = rects();
    let Some(first) = rows.next() else {
        return false;
    };
    // The first row takes the keyboard; the rows it wraps onto take only the pointer, so Tab stops
    // once on each reference.
    let mut response = ui.interact(first, id, Sense::click());
    for (row, rect) in rows.enumerate() {
        response |= ui.interact(rect, id.with(row), Sense::CLICK);
    }
    // The node is the first area's; its bounds are those of all rows.
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Link, ui.is_enabled(), label));
    if !hover.is_empty() {
        ui.ctx()
            .accesskit_node_builder(id, |node| node.set_description(hover));
    }
    for rect in rects() {
        if response.hovered() {
            ui.painter().hline(
                rect.x_range(),
                rect.bottom() - 4.0 * scale(),
                Stroke::new(1.0, theme::ACCENT_TEXT()),
            );
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.expand2(egui::vec2(2.0, 0.0)),
                CornerRadius::same(3),
                Stroke::new(1.0, theme::ACCENT_TEXT()),
                egui::StrokeKind::Inside,
            );
        }
    }
    let clicked = response.clicked();
    let response =
        crate::widgets::reveal_focus(response).on_hover_cursor(egui::CursorIcon::PointingHand);
    if !hover.is_empty() {
        // The keyboard sees what the pointer sees.
        if response.has_focus() && !response.hovered() {
            response.show_tooltip_text(hover);
        }
        response.on_hover_text(hover);
    }
    clicked
}
