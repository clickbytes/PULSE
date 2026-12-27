//! `.row`: things next to each other, and the width a part may take in one.
use super::*;
use eframe::egui::{vec2, Align, Layout, Margin};

const LINE_PAD: i8 = 10;
const LINE_GAP: f32 = 8.0;
const STRIP_GAP: f32 = 6.0;
const TOOLS_GAP: f32 = 10.0;

/// The widest a part may be: the whole row in a wrapping row, what is left in any other.
pub(super) fn room(ui: &Ui) -> f32 {
    if ui.layout().main_wrap() {
        ui.max_rect().width()
    } else {
        ui.available_width()
    }
}

/// `right` sits at the right edge; `left` takes the rest and wraps. Put badges and counts in
/// `right`: it is drawn first, so it also comes first for the keyboard.
fn edges(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    let width = vec2(ui.available_width(), 0.0);
    ui.allocate_ui_with_layout(width, Layout::right_to_left(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.x = LINE_GAP;
        right(ui);
        let wrapped = Layout::left_to_right(Align::Min).with_main_wrap(true);
        ui.with_layout(wrapped, left);
    });
}

fn band(
    ui: &mut Ui,
    frame: egui::Frame,
    left: impl FnOnce(&mut Ui),
    right: impl FnOnce(&mut Ui),
) -> Response {
    let out = frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        // The lines of a list are dense.
        dense(ui, |ui| edges(ui, left, right));
    });
    line_below(ui, out.response.rect);
    out.response
}

/// `.row.line`: a row of a list, with a hairline under it.
pub(in crate::solution) fn line(
    ui: &mut Ui,
    left: impl FnOnce(&mut Ui),
    right: impl FnOnce(&mut Ui),
) -> Response {
    let frame = egui::Frame::new().inner_margin(Margin::symmetric(0, LINE_PAD));
    band(ui, frame, left, right)
}

fn wrapped<R>(ui: &mut Ui, gap: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        add(ui)
    })
    .inner
}

/// `.row.strip`: codes, pills and short words.
pub(in crate::solution) fn strip<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    wrapped(ui, STRIP_GAP, add)
}

/// `.row.strip` with a `Spacer` before its last part: `end` stands at the right edge of the
/// first line and the rest wraps beside it.
#[allow(dead_code)] // No page ends a strip so now.
pub(in crate::solution) fn strip_with_end(
    ui: &mut Ui,
    add: impl FnOnce(&mut Ui),
    end: impl FnOnce(&mut Ui),
) {
    // As `horizontal_wrapped` does it: a line as tall as a control, so that words and pills are
    // centred on it instead of hanging from its top.
    let line = ui.spacing().interact_size.y;
    let size = vec2(ui.available_width(), line);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = STRIP_GAP;
        end(ui);
        let rest = vec2(ui.available_width(), line);
        let wrapped = Layout::left_to_right(Align::Center).with_main_wrap(true);
        ui.allocate_ui_with_layout(rest, wrapped, add);
    });
}

/// `.row.tools`: buttons side by side.
pub(in crate::solution) fn tools<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    wrapped(ui, TOOLS_GAP, add)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn the_right_side_stays_at_the_edge_and_long_text_wraps() {
        let long = "word ".repeat(40);
        let words = long.clone();
        let mut h = Harness::builder()
            .with_size(vec2(240.0, 400.0))
            .with_context_setup(theme::apply)
            .build_ui(move |ui| {
                line(
                    ui,
                    |ui| {
                        ui.label(&words);
                    },
                    |ui| {
                        ui.label("badge");
                    },
                );
            });
        h.run();
        let badge = h.get_by_label("badge").rect();
        let text = h.get_by_label(&long).rect();
        assert!(badge.right() <= 240.0 && badge.right() > 200.0, "{badge:?}");
        assert!(text.right() <= badge.left() + 0.5, "{text:?} {badge:?}");
        assert!(text.height() > badge.height());
    }
}
