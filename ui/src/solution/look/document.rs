//! The parts of a page read as a document (`Document.css`, `DocumentTitle.css`, `Section.css`,
//! `Equation.css`, `Figure.css`, `Aside.css`): one column in the middle, sections under each
//! other, and on a wide page an end part beside them. Tables are in `document/table.rs`, the notes
//! and the list of references in `document/lists.rs`.
use super::columns::{split, Width};
use super::common::at_end;
use super::paragraph::{self, paragraph, Piece};
use super::sign::{sign, Sign};
use super::*;
use eframe::egui::{pos2, text::LayoutJob, vec2, Layout, Rect, TextFormat, UiBuilder};

mod lists;
mod table;
pub(in crate::solution) use super::plot::bare;
pub(in crate::solution) use lists::{notes, references, Note, Reference};
#[cfg(test)]
pub(in crate::solution) use table::table;
pub(in crate::solution) use table::table_opening;

#[cfg(test)]
pub(super) mod page;
#[cfg(test)]
mod tests;

/// The size of a line of words and the height of its row.
#[derive(Clone, Copy, Debug)]
pub(in crate::solution) struct Type {
    pub size: f32,
    pub line: f32,
}

impl From<theme::TextSize> for Type {
    fn from(token: theme::TextSize) -> Self {
        Self {
            size: token.size,
            line: token.line,
        }
    }
}

/// Every size of a document, at the built-in text size; `look::scale` moves them all. The values
/// are tokens of the theme (`theme::Page`); `default` takes those of the current theme.
#[derive(Clone, Copy, Debug)]
pub(in crate::solution) struct Style {
    /// The column, the margin around it and the gap between the parts of the page.
    pub column: f32,
    pub margin: f32,
    pub gap: f32,
    /// The column of the end part beside the text, the room between the two, and the width of the
    /// page from which it stands there.
    pub beside: f32,
    pub beside_gap: f32,
    pub beside_from: f32,
    /// Between the paragraphs of a section, and below its head.
    pub block_gap: f32,
    pub head_gap: f32,
    pub reading: Type,
    pub caption: Type,
    pub title: Type,
    pub chapter: Type,
    /// Between the lines of the head of a document, and in a figure.
    pub small_gap: f32,
    /// The least height of a line of the list of references, so that its code can be hit.
    pub cite_row: f32,
    pub number_gap: f32,
    pub sign: f32,
    /// Above and below a formula.
    pub formula_pad: f32,
    /// Above and below a figure, on top of the gap of its section.
    pub figure_margin: f32,
    pub row: f32,
    pub cell_pad: egui::Vec2,
    pub notes_top: f32,
    pub notes_gap: f32,
    pub mark_column: f32,
    pub code_column: f32,
}

impl From<&theme::Page> for Style {
    fn from(page: &theme::Page) -> Self {
        Self {
            column: page.column,
            margin: page.margin,
            gap: page.gap,
            beside: page.beside,
            beside_gap: page.beside_gap,
            beside_from: page.beside_from,
            block_gap: page.block_gap,
            head_gap: page.head_gap,
            reading: page.reading.into(),
            caption: page.body.into(),
            title: page.headline.into(),
            chapter: page.chapter.into(),
            small_gap: page.small_gap,
            cite_row: 0.0,
            number_gap: page.number_gap,
            sign: page.sign,
            formula_pad: page.formula_pad,
            figure_margin: page.figure_margin,
            row: page.row,
            cell_pad: vec2(page.cell_pad_x, page.cell_pad_y),
            notes_top: page.notes_top,
            notes_gap: page.notes_gap,
            mark_column: page.mark_column,
            code_column: page.code_column,
        }
    }
}

impl Default for Style {
    fn default() -> Self {
        theme::with(|theme| Self {
            cite_row: theme.controls.compact,
            ..Self::from(&theme.page)
        })
    }
}

impl Style {
    pub(in crate::solution) fn px(value: f32) -> f32 {
        value * scale()
    }

    /// The running text.
    pub fn text(&self) -> paragraph::Style {
        paragraph::Style {
            size: self.reading.size,
            line_height: self.reading.line,
            column: self.column,
            ..Default::default()
        }
    }

    /// Captions, notes and the list of references.
    pub fn small_text(&self, quiet: bool) -> paragraph::Style {
        paragraph::Style {
            size: self.caption.size,
            line_height: self.caption.line,
            column: self.column,
            quiet,
            ..Default::default()
        }
    }
}

/// The text and, on a wide page, the room beside it: where they start and how wide they are.
struct Sheet {
    /// From the left edge of the page to the text.
    left: f32,
    text: f32,
    /// The room between the two and the width of the end part, where it stands beside the text.
    side: Option<(f32, f32)>,
}

/// From `beside_from` on the text stands where it stands with an end part, whether the page has
/// one or not, so that it does not move from page to page. Narrower pages centre it.
fn sheet(style: &Style, room: f32) -> Sheet {
    let content = room - 2.0 * Style::px(style.margin);
    let gap = Style::px(style.beside_gap);
    let widths = [
        Width::AtMost(Style::px(style.column)),
        Width::Fixed(Style::px(style.beside)),
    ];
    let both = (room >= Style::px(style.beside_from))
        .then(|| split(&widths, gap, content))
        .flatten();
    let (text, side) = match both.as_deref() {
        Some(&[text, side]) => (text, Some((gap, side))),
        _ => (content.clamp(0.0, Style::px(style.column)), None),
    };
    let all = text + side.map_or(0.0, |(gap, side)| gap + side);
    Sheet {
        left: ((room - all) / 2.0).max(0.0).round(),
        text,
        side,
    }
}

/// A column of its own inside the page, `width` wide from `at` down.
fn column(ui: &mut Ui, at: egui::Pos2, width: f32, gap: f32) -> Ui {
    let bottom = ui.max_rect().bottom().max(at.y);
    let area = Rect::from_min_max(at, pos2(at.x + width, bottom));
    let mut column = ui.new_child(
        UiBuilder::new()
            .max_rect(area)
            .layout(Layout::top_down(egui::Align::Min)),
    );
    column.set_width(width);
    column.spacing_mut().item_spacing = vec2(0.0, gap);
    column
}

/// The column of the document in the middle of the room, `add` under each other in it.
#[cfg(test)]
pub(in crate::solution) fn document<R>(
    ui: &mut Ui,
    style: &Style,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let margin = Style::px(style.margin);
    let room = ui.available_width();
    let sheet = sheet(style, room);
    let at = ui.cursor().min + vec2(sheet.left, margin);
    super::breadcrumb::text_starts_at(ui, at.x);
    let mut text = column(ui, at, sheet.text, Style::px(style.gap));
    let inner = add(&mut text);
    let used = text.min_rect().bottom() + margin - ui.cursor().top();
    ui.allocate_space(vec2(room, used.max(0.0)));
    inner
}

/// Where `beside_level` leaves the height for the document that is being drawn.
fn level_id() -> egui::Id {
    egui::Id::unique("document-beside-level")
}

/// Called in the text of `document_with_end`: beside the text, the end part starts level with
/// what comes next, such as the summary. Without this it starts with the text.
pub(in crate::solution) fn beside_level(ui: &Ui) {
    let top = ui.cursor().top();
    ui.data_mut(|data| data.insert_temp(level_id(), top));
}

/// A document with a part that is read after it, such as its references and notes. It stands
/// beside the text when the page is at least `beside_from` wide, and under it when narrower. `end`
/// is drawn after `text`, so it is always the last for the keyboard and the screen reader. Draw it
/// with the style `end` is given; a section there has no number, so pass an empty one.
pub(in crate::solution) fn document_with_end<T, E>(
    ui: &mut Ui,
    style: &Style,
    text: impl FnOnce(&mut Ui) -> T,
    end: impl FnOnce(&mut Ui, &Style) -> E,
) -> (T, E) {
    let margin = Style::px(style.margin);
    let room = ui.available_width();
    let sheet = sheet(style, room);
    let at = ui.cursor().min + vec2(sheet.left, margin);
    super::breadcrumb::text_starts_at(ui, at.x);
    ui.data_mut(|data| data.remove::<f32>(level_id()));
    let mut main = column(ui, at, sheet.text, Style::px(style.gap));
    let first = text(&mut main);
    let level = ui.data_mut(|data| data.remove_temp::<f32>(level_id()));
    let (last, bottom) = match sheet.side {
        None => {
            let last = end(&mut main, style);
            (last, main.min_rect().bottom())
        }
        Some((gap, width)) => {
            // `Aside.css`: a thin line at the left of the column, the words `XL` in from it.
            let inset = Style::px(theme::space::XL()) + 1.0;
            let line = at.x + sheet.text + gap;
            let top = pos2(line + inset, level.unwrap_or(at.y));
            let small = style.beside_text();
            let mut side = column(ui, top, (width - inset).max(0.0), Style::px(small.gap));
            let last = end(&mut side, &small);
            let below = side.min_rect().bottom();
            ui.painter().vline(
                line + 0.5,
                top.y..=below,
                egui::Stroke::new(1.0, theme::LINE()),
            );
            (last, below.max(main.min_rect().bottom()))
        }
    };
    let used = bottom + margin - ui.cursor().top();
    ui.allocate_space(vec2(room, used.max(0.0)));
    (first, last)
}

impl Style {
    /// Beside the text a section has the size of the small text and stands closer to the next.
    fn beside_text(&self) -> Self {
        Self {
            chapter: self.caption,
            head_gap: self.small_gap,
            gap: theme::space::XL(),
            ..*self
        }
    }
}

/// Words that wrap in the room there is, as one node of `role`.
pub(super) fn words(
    ui: &mut Ui,
    words: &str,
    kind: Type,
    strong: bool,
    color: Color32,
    role: egui::Role,
) -> Response {
    let mut job = LayoutJob::single_section(
        paragraph::whole_codes(words).into_owned(),
        TextFormat {
            font_id: font(kind.size, strong),
            line_height: Some(Style::px(kind.line).round()),
            color,
            ..Default::default()
        },
    );
    job.wrap.max_width = ui.available_width().max(0.0);
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, color);
    response.widget_info(|| WidgetInfo::labeled(role, true, words));
    response
}

/// The state of a record in words, with its sign.
pub(in crate::solution) struct State<'a> {
    pub words: &'a str,
    pub ink: Ink,
    pub sign: Sign,
    /// A raised mark after the words and what it says, which a screen reader gets with them.
    pub note: Option<(&'a str, &'a str)>,
}

pub(in crate::solution) struct Title<'a> {
    pub caption: &'a str,
    /// Said after the caption on its line, as words of their own.
    pub after: Option<&'a str>,
    pub title: &'a str,
    pub state: Option<State<'a>>,
}

/// What the document is, its title, its state and at most a few tools at the right of the state.
pub(in crate::solution) fn title<R>(
    ui: &mut Ui,
    style: &Style,
    head: &Title<'_>,
    tools: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, Style::px(style.small_gap));
        // A line of words is as high as its words, not as a control; a row takes the height it
        // starts with from the room around it.
        let control = std::mem::take(&mut ui.spacing_mut().interact_size.y);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = Style::px(style.small_gap);
            for said in std::iter::once(head.caption).chain(head.after) {
                let kind = font(style.caption.size, false);
                let natural = ui
                    .painter()
                    .layout_no_wrap(said.to_owned(), kind, theme::TEXT_3());
                if natural.size().x > ui.available_size_before_wrap().x {
                    ui.end_row();
                }
                words(
                    ui,
                    said,
                    style.caption,
                    false,
                    theme::TEXT_3(),
                    egui::Role::Label,
                );
            }
        });
        ui.spacing_mut().interact_size.y = control;
        words(
            ui,
            head.title,
            style.title,
            true,
            theme::TEXT(),
            egui::Role::Heading,
        );
        state_line(ui, style, head.state.as_ref(), tools)
    })
    .inner
}

/// The size of the mark of a note, as a share of the words it follows (`paragraph::Style`).
const NOTE_SIZE: f32 = 0.68;

fn state_line<R>(
    ui: &mut Ui,
    style: &Style,
    state: Option<&State<'_>>,
    tools: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = ui.available_width();
    // As high as the line of the state; taller tools stand over it (`DocumentTitle.css`).
    let height = match state {
        Some(_) => tall(style.reading.line),
        None => tall(style.row),
    };
    let under = tall(style.row);
    let top = ui.cursor().min;
    let row = Rect::from_min_size(top, vec2(width, height));
    let mut taken = 0.0;
    if let Some(state) = state {
        let side = Style::px(style.sign);
        let gap = Style::px(style.small_gap);
        let galley = ui.painter().layout(
            state.words.to_owned(),
            font(style.reading.size, true),
            state.ink.color(),
            (width - side - gap).max(0.0),
        );
        let middle = top.y + height / 2.0;
        let mark = Rect::from_center_size(pos2(top.x + side / 2.0, middle), vec2(side, side));
        sign(ui, mark, state.sign, state.ink.color());
        let at = pos2(top.x + side + gap, middle - galley.size().y / 2.0);
        taken = side + gap + galley.size().x + gap;
        let area = Rect::from_min_size(at, galley.size());
        ui.painter().galley(at, galley, state.ink.color());
        let id = ui.scope_id().with("state");
        let said = ui.interact(area, id, Sense::hover());
        said.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, state.words));
        if let Some((mark, meaning)) = state.note {
            let raised = ui.painter().layout_no_wrap(
                mark.to_owned(),
                font(style.reading.size * NOTE_SIZE, false),
                theme::TEXT_3(),
            );
            let width = raised.size().x;
            ui.painter()
                .galley(pos2(area.right(), area.top()), raised, theme::TEXT_3());
            taken += width;
            ui.ctx()
                .accesskit_node_builder(id, |node| node.set_description(meaning));
            said.on_hover_text(meaning);
        }
    }
    // The tools go under the state when both do not fit on one line; their width is the one of
    // the frame before.
    let id = ui.scope_id().with("tools-width");
    let known = ui.data(|data| data.get_temp::<f32>(id)).unwrap_or(0.0);
    let below = taken > 0.0 && taken + known > width;
    let area = match below {
        true => Rect::from_min_size(pos2(top.x, row.bottom()), vec2(width, under)),
        false => row,
    };
    let (used, inner) = at_end(ui, area, "tools", |ui| {
        ui.spacing_mut().item_spacing.x = Style::px(style.small_gap);
        tools(ui)
    });
    ui.data_mut(|data| data.insert_temp(id, used));
    ui.allocate_space(vec2(width, if below { height + under } else { height }));
    inner
}

/// A section: its head, close under it the text, `block_gap` between the blocks. An empty
/// `number` draws none.
pub(in crate::solution) fn section<R>(
    ui: &mut Ui,
    style: &Style,
    number: &str,
    title: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.horizontal_top(|ui| {
            if !number.is_empty() {
                words(
                    ui,
                    number,
                    style.chapter,
                    true,
                    theme::TEXT_3(),
                    egui::Role::Label,
                );
                ui.add_space(Style::px(style.number_gap));
            }
            ui.vertical(|ui| {
                words(
                    ui,
                    title,
                    style.chapter,
                    true,
                    theme::TEXT(),
                    egui::Role::Heading,
                )
            });
        });
        ui.add_space(Style::px(style.head_gap));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = Style::px(style.block_gap);
            add(ui)
        })
        .inner
    })
    .inner
}

/// A formula on a line of its own, in the middle, with its number at the right.
pub(in crate::solution) fn equation(ui: &mut Ui, style: &Style, formula: &str, number: &str) {
    let width = ui.available_width();
    let pad = Style::px(style.formula_pad);
    let line = Style::px(style.reading.line).round();
    let lay = |ui: &Ui, words: &str, color: Color32, room: f32| {
        let mut job = LayoutJob::single_section(
            words.to_owned(),
            TextFormat {
                font_id: font(style.reading.size, false),
                line_height: Some(line),
                color,
                ..Default::default()
            },
        );
        job.wrap.max_width = room.max(0.0);
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let shown = format!("({number})");
    let numbered = lay(ui, &shown, theme::TEXT_3(), f32::INFINITY);
    // The formula stays in the middle, so the number takes the same room on both sides.
    let room = width - 2.0 * (numbered.size().x + Style::px(style.small_gap));
    let body = lay(ui, formula, theme::TEXT(), room);
    let (rect, _) = ui.allocate_exact_size(vec2(width, body.size().y + 2.0 * pad), Sense::hover());
    let at = pos2(rect.center().x - body.size().x / 2.0, rect.top() + pad);
    let number_at = pos2(rect.right() - numbered.size().x, rect.top() + pad);
    let id = ui.scope_id().with(("equation", number));
    ui.interact(
        Rect::from_min_size(at, body.size()),
        id.with("formula"),
        Sense::hover(),
    )
    .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, formula));
    ui.interact(
        Rect::from_min_size(number_at, numbered.size()),
        id.with("number"),
        Sense::hover(),
    )
    .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &shown));
    ui.painter().galley(at, body, theme::TEXT());
    ui.painter().galley(number_at, numbered, theme::TEXT_3());
}

/// Where the caption of a figure stands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Caption {
    /// Over a table.
    Above,
    /// Under a drawing.
    Below,
}

pub(in crate::solution) struct Figure<'a> {
    pub label: &'a str,
    pub caption: &'a str,
    /// The mark of a note on the caption.
    pub note: Option<&'a str>,
    pub place: Caption,
}

/// A table or a drawing with its number and a caption that says what one sees.
pub(in crate::solution) fn figure<R>(
    ui: &mut Ui,
    style: &Style,
    figure: &Figure<'_>,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let caption = |ui: &mut Ui| {
        let pieces = [
            Piece::Strong(figure.label),
            Piece::Text(" "),
            Piece::Text(figure.caption),
            Piece::Note(figure.note.unwrap_or_default()),
        ];
        paragraph(ui, &pieces, &style.small_text(true));
    };
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.add_space(Style::px(style.figure_margin));
        if figure.place == Caption::Above {
            caption(ui);
            ui.add_space(Style::px(style.small_gap));
        }
        let inner = add(ui);
        if figure.place == Caption::Below {
            ui.add_space(Style::px(style.small_gap));
            caption(ui);
        }
        ui.add_space(Style::px(style.figure_margin));
        inner
    })
    .inner
}
