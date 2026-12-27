//! The end of a document: its notes (`Notes.css`) and the records it names (`References.css`).
use super::super::paragraph::linked;
use super::*;
use eframe::egui::Stroke;

pub(in crate::solution) struct Note<'a> {
    pub mark: &'a str,
    pub words: &'a str,
}

pub(in crate::solution) struct Reference<'a> {
    pub code: &'a str,
    pub name: &'a str,
    pub about: &'a str,
    pub target: &'a str,
    /// What the record is, for the pointer and a screen reader.
    pub hover: &'a str,
}

/// A narrow column of `left`, the rest for `right`.
fn pair<A, B>(
    ui: &mut Ui,
    column: f32,
    left: impl FnOnce(&mut Ui) -> A,
    right: impl FnOnce(&mut Ui) -> B,
) -> (A, B) {
    let width = ui.available_width();
    let column = column.min(width);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let side = |ui: &mut Ui, width: f32| {
            let at = ui.cursor().min;
            ui.new_child(
                UiBuilder::new()
                    .max_rect(Rect::from_min_size(at, vec2(width, f32::INFINITY)))
                    .layout(Layout::top_down(egui::Align::Min)),
            )
        };
        let mut first = side(ui, column);
        let a = left(&mut first);
        ui.allocate_space(vec2(column, first.min_rect().height()));
        let mut second = side(ui, width - column);
        let b = right(&mut second);
        ui.allocate_space(vec2(width - column, second.min_rect().height()));
        (a, b)
    })
    .inner
}

pub(in crate::solution) fn notes(ui: &mut Ui, style: &Style, items: &[Note<'_>]) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, Style::px(style.notes_gap));
        let at = ui.cursor().min;
        ui.painter().hline(
            at.x..=at.x + ui.available_width(),
            at.y + 0.5,
            Stroke::new(1.0, theme::LINE()),
        );
        ui.add_space(Style::px(style.notes_top));
        let text = style.small_text(true);
        for note in items {
            pair(
                ui,
                Style::px(style.mark_column),
                |ui| paragraph(ui, &[Piece::Text(note.mark)], &text).is_some(),
                |ui| paragraph(ui, &[Piece::Text(note.words)], &text).is_some(),
            );
        }
    });
}

/// Returns for each item the link on its code, so that the caller can open it and hang a card on
/// it. An item with an empty `target` has a plain code and gives `None`.
pub(in crate::solution) fn references(
    ui: &mut Ui,
    style: &Style,
    items: &[Reference<'_>],
) -> Vec<Option<Response>> {
    let mut links = Vec::with_capacity(items.len());
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, Style::px(style.small_gap));
        let text = style.small_text(false);
        // Both columns start lower by the same, so that the line of a short entry is in the
        // middle of its least height (`References.css`).
        let least = Style::px(style.cite_row);
        let drop = ((least - Style::px(style.caption.line)) / 2.0)
            .max(0.0)
            .round();
        // The code stands alone, so its link is as high as anything that is clicked.
        let mut tall_code = text;
        tall_code.line_height = theme::with(|theme| theme.controls.target).max(text.line_height);
        let code_drop = ((least - Style::px(tall_code.line_height)) / 2.0).max(0.0);
        for item in items {
            let code = match item.target {
                "" => [Piece::Text(item.code)],
                target => [Piece::Reference {
                    label: item.code,
                    target,
                    hover: item.hover,
                }],
            };
            let about = [
                Piece::Strong(item.name),
                Piece::Text(" "),
                Piece::Text(item.about),
            ];
            let top = ui.cursor().top();
            let (picked, _) = pair(
                ui,
                Style::px(style.code_column),
                |ui| {
                    ui.add_space(code_drop);
                    linked(ui, &code, &tall_code).pop().map(|(_, link)| link)
                },
                |ui| {
                    ui.add_space(drop);
                    paragraph(ui, &about, &text).is_some()
                },
            );
            let used = ui.min_rect().bottom() - top;
            if used < least {
                ui.add_space(least - used);
            }
            links.push(picked);
        }
    });
    links
}
