//! `.segmented`: a choice between a few words that stand next to each other.
use super::row::room;
use super::*;
use eframe::egui::{pos2, vec2, Margin};

const SIZE: f32 = 12.0;
const HEIGHT: f32 = 25.0;
const PAD: f32 = 10.0;
const FRAME: i8 = 3;
const OUTER: u8 = 8;
const INNER: u8 = 4;

struct Shape {
    size: f32,
    height: f32,
    pad: f32,
    frame: i8,
}

const PAGE: Shape = Shape {
    size: SIZE,
    height: HEIGHT,
    pad: PAD,
    frame: FRAME,
};
/// `.panel-head .segmented`: smaller, so that the tabs beside it keep their room.
const HEAD: Shape = Shape {
    size: 11.0,
    height: 21.0,
    pad: 8.0,
    frame: 2,
};

/// Returns the option that was just chosen.
pub(in crate::solution) fn segmented(ui: &mut Ui, options: &[&str], on: usize) -> Option<usize> {
    draw(ui, &PAGE, options, on)
}

/// The same choice in the head of a panel.
pub(in crate::solution) fn segmented_in_head(
    ui: &mut Ui,
    options: &[&str],
    on: usize,
) -> Option<usize> {
    draw(ui, &HEAD, options, on)
}

fn draw(ui: &mut Ui, shape: &Shape, options: &[&str], on: usize) -> Option<usize> {
    let mut chosen = None;
    let frame = egui::Frame::new()
        .fill(theme::OVERLAY())
        .corner_radius(CornerRadius::same(OUTER))
        .inner_margin(Margin::same(shape.frame));
    frame.show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for (index, words) in options.iter().enumerate() {
                if option(ui, shape, words, index == on).clicked() {
                    chosen = Some(index);
                }
            }
        });
    });
    chosen
}

fn option(ui: &mut Ui, shape: &Shape, words: &str, on: bool) -> Response {
    let pad = shape.pad;
    let wrap = (room(ui) - 2.0 * pad).max(0.0);
    let galley = ui.painter().layout(
        words.to_owned(),
        font(shape.size, false),
        Color32::PLACEHOLDER,
        wrap,
    );
    let size = vec2(
        galley.size().x + 2.0 * pad,
        (galley.size().y + 8.0).max(shape.height),
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let (ground, ink) = if on {
        (
            mix(theme::TEXT(), theme::ACCENT_SOFT(), 0.12),
            theme::TEXT(),
        )
    } else if response.hovered() {
        (theme::HOVER(), theme::TEXT())
    } else {
        (Color32::TRANSPARENT, theme::TEXT_3())
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(INNER), ground);
    let at = pos2(rect.left() + pad, rect.center().y - galley.size().y * 0.5);
    ui.painter().galley(at, galley, ink);
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), on, words));
    ring(ui, &response, INNER);
    crate::widgets::reveal_focus(response)
}

#[cfg(test)]
mod tests {
    use super::super::common::window;
    use super::*;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_chosen_word_says_so() {
        let h = window(300.0, |ui| {
            segmented(ui, &["What changed", "Original data", "Change log"], 0);
        });
        let chosen = |words: &str| h.get_by_label(words).accesskit_node().toggled();
        assert_eq!(chosen("What changed"), Some(egui::accesskit::Toggled::True));
        assert_eq!(chosen("Change log"), Some(egui::accesskit::Toggled::False));
        assert_eq!(h.get_by_label("Change log").rect().height(), HEIGHT);
    }
}
