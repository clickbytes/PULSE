//! One wrapped paragraph of running text with references inside the sentence, for pages read like a
//! document. The whole paragraph is one `LayoutJob`, so lines break as text does and every piece
//! stands on one baseline; the references are hit areas laid over their own glyphs.
use super::*;
use eframe::egui::{
    pos2,
    text::{LayoutJob, TextFormat},
    Align, Galley, Id, Rect,
};
use std::{borrow::Cow, ops::Range};

#[cfg(test)]
mod tests;

/// Sizes at the built-in text size; `look::scale` moves them as it moves the other parts.
#[derive(Clone, Copy, Debug)]
pub(in crate::solution) struct Style {
    pub size: f32,
    pub line_height: f32,
    /// The widest a line may be; a narrower room wins.
    pub column: f32,
    /// The size of a note mark, as a share of the text.
    pub note_size: f32,
    /// The share of the line height a note mark is set in, which decides how far it is raised.
    pub note_line: f32,
    /// A caption or a note: the words are the quieter ink, the strong ones the usual one.
    pub quiet: bool,
}

/// The values to try (`docs/UX-RESEARCH-PL.md`, section 5).
impl Default for Style {
    fn default() -> Self {
        Self {
            size: 17.0,
            line_height: 26.0,
            column: 600.0,
            note_size: 0.68,
            note_line: 0.7,
            quiet: false,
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
    let links = linked(ui, pieces, style);
    links
        .into_iter()
        .rfind(|(_, link)| link.clicked())
        .map(|(target, _)| target)
}

/// Draws the paragraph and returns every reference in it with its link, in order: for a caller
/// that needs the id of the link, or hangs a card on it.
pub(in crate::solution) fn linked<'a>(
    ui: &mut Ui,
    pieces: &[Piece<'a>],
    style: &Style,
) -> Vec<(&'a str, Response)> {
    let job = job(pieces, style, ui.available_width());
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let (rect, whole) = ui.allocate_exact_size(galley.size(), Sense::hover());
    // The words are put together only when something asks for them, with their plain hyphens.
    whole.widget_info(|| {
        // A note mark is set apart, ` [a]`, so that it is not read as part of the word before
        // it and still says which sentence the note is about.
        let words: String = pieces
            .iter()
            .map(|piece| match piece {
                Piece::Note("") => String::new(),
                Piece::Note(mark) => format!(" [{mark}]"),
                piece => piece.words().to_owned(),
            })
            .collect();
        WidgetInfo::labeled(egui::Role::Label, true, words)
    });
    ui.painter().galley(rect.min, galley.clone(), theme::TEXT());

    let mut links = Vec::new();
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
        if let Some(link) = reference(ui, id, &galley, rect.min, chars, label, hover) {
            links.push((target, link));
        }
    }
    links
}

/// `words` with the hyphen of a record code (`F-057`, `RUN-041`) made non-breaking, so that a row
/// never ends inside one. One `char` for one `char`; the accessible names keep the plain hyphen.
pub(super) fn whole_codes(words: &str) -> Cow<'_, str> {
    let bytes = words.as_bytes();
    let code = |at: usize| {
        at > 0
            && bytes[at - 1].is_ascii_uppercase()
            && bytes.get(at + 1).is_some_and(u8::is_ascii_digit)
    };
    if !words.match_indices('-').any(|(at, _)| code(at)) {
        return Cow::Borrowed(words);
    }
    words
        .char_indices()
        .map(|(at, c)| if c == '-' && code(at) { '\u{2011}' } else { c })
        .collect::<String>()
        .into()
}

fn job(pieces: &[Piece<'_>], style: &Style, room: f32) -> LayoutJob {
    let scale = scale();
    let line = (style.line_height * scale).round();
    let mut job = LayoutJob::default();
    job.wrap.max_width = room.min(style.column * scale).max(0.0);
    let (ink, strong_ink) = match style.quiet {
        true => (theme::TEXT_3(), theme::TEXT_2()),
        false => (theme::TEXT_2(), theme::TEXT()),
    };
    for piece in pieces {
        let (size, strong, color) = match piece {
            Piece::Text(_) => (style.size, false, ink),
            Piece::Strong(_) => (style.size, true, strong_ink),
            Piece::Reference { .. } => (style.size, false, theme::ACCENT_TEXT()),
            Piece::Note(_) => (style.size * style.note_size, false, theme::TEXT_3()),
        };
        let mut format = TextFormat {
            font_id: font(size, strong),
            line_height: Some(line),
            color,
            ..Default::default()
        };
        if matches!(piece, Piece::Note(_)) {
            // A lower line of its own, set at the top of the row, raises the letter.
            format.line_height = Some((line * style.note_line).round());
            format.valign = Align::TOP;
        }
        job.append(&whole_codes(piece.words()), 0.0, format);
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

/// The hit areas, the ring and the accessibility node of one reference.
fn reference(
    ui: &Ui,
    id: Id,
    galley: &Galley,
    origin: egui::Pos2,
    chars: Range<usize>,
    label: &str,
    hover: &str,
) -> Option<Response> {
    let rects = || runs(galley, chars.clone()).map(|run| run.translate(origin.to_vec2()));
    let mut rows = rects();
    let first = rows.next()?;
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
    let response =
        crate::widgets::reveal_focus(response).on_hover_cursor(egui::CursorIcon::PointingHand);
    if !hover.is_empty() {
        // The keyboard sees what the pointer sees.
        if response.has_focus() && !response.hovered() {
            response.show_tooltip_text(hover);
        }
        return Some(response.on_hover_text(hover));
    }
    Some(response)
}
