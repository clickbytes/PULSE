//! `.segmented`: a choice between a few words that stand next to each other.
use super::button::{choice_line, click_area, grey_choices, placed, ring_on};
use super::row::room;
use super::*;
use eframe::egui::{pos2, vec2, Margin};

const SIZE: f32 = 12.0;
const PAD: f32 = 10.0;
const OUTER: u8 = 8;
const INNER: u8 = 4;

struct Shape {
    size: f32,
    height: f32,
    pad: f32,
    frame: f32,
}

fn page() -> Shape {
    theme::with(|t| Shape {
        size: SIZE,
        height: t.controls.segment,
        pad: PAD,
        frame: t.controls.segment_frame,
    })
}

/// `.panel-head .segmented`: smaller, so that the tabs beside it keep their room.
fn head() -> Shape {
    theme::with(|t| Shape {
        size: 11.0,
        height: t.controls.segment_head,
        pad: 8.0,
        frame: t.controls.segment_head_frame,
    })
}

/// Returns the option that was just chosen.
pub(in crate::solution) fn segmented(ui: &mut Ui, options: &[&str], on: usize) -> Option<usize> {
    draw(ui, &page(), options, on)
}

/// The same choice in the head of a panel.
pub(in crate::solution) fn segmented_in_head(
    ui: &mut Ui,
    options: &[&str],
    on: usize,
) -> Option<usize> {
    draw(ui, &head(), options, on)
}

fn draw(ui: &mut Ui, shape: &Shape, options: &[&str], on: usize) -> Option<usize> {
    let mut chosen = None;
    let frame = egui::Frame::new()
        .fill(theme::OVERLAY())
        .corner_radius(CornerRadius::same(OUTER))
        .inner_margin(Margin::same(shape.frame as i8));
    frame.show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            // A click area may reach into the rim, but not into a second row of words.
            let words_width: f32 = options
                .iter()
                .map(|words| {
                    let galley = ui.painter().layout_no_wrap(
                        (*words).to_owned(),
                        font(shape.size, false),
                        Color32::PLACEHOLDER,
                    );
                    galley.size().x + 2.0 * shape.pad
                })
                .sum();
            let one_row = words_width <= ui.available_width();
            let reach = if one_row { shape.frame } else { 0.0 };
            for (index, words) in options.iter().enumerate() {
                if option(ui, shape, words, index == on, reach).clicked() {
                    chosen = Some(index);
                }
            }
        });
    });
    chosen
}

fn option(ui: &mut Ui, shape: &Shape, words: &str, on: bool, reach: f32) -> Response {
    let pad = shape.pad;
    let wrap = (room(ui) - 2.0 * pad).max(0.0);
    let galley = ui.painter().layout(
        words.to_owned(),
        font(shape.size, false),
        Color32::PLACEHOLDER,
        wrap,
    );
    let (least, inset) = theme::with(|t| (t.controls.target, t.controls.segment_pad));
    let size = vec2(
        (galley.size().x + 2.0 * pad).max(least),
        (galley.size().y + 2.0 * inset).max(placed(ui, shape.height)),
    );
    let (id, rect) = ui.allocate_space(size);
    let response = ui.interact(click_area(rect, vec2(0.0, reach)), id, Sense::click());
    let grey = grey_choices();
    let (ground, ink) = if on && grey {
        let share = if response.hovered() { 0.12 } else { 0.0 };
        let ground = mix(theme::TEXT(), theme::LINE_STRONG(), share);
        (ground, theme::TEXT())
    } else if on {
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
    if on {
        choice_line(ui, rect, INNER);
    }
    let at = pos2(rect.left() + pad, rect.center().y - galley.size().y * 0.5);
    ui.painter().galley(at, galley, ink);
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), on, words));
    ring_on(ui, &response, rect, INNER);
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
        assert_eq!(h.get_by_label("Change log").rect().height(), 25.0);
    }

    #[test]
    fn the_parts_take_their_height_from_the_theme_and_keep_apart() {
        for (theme, on_page, in_head) in [
            (theme::Theme::default(), 25.0, 24.0),
            (theme::readable(), 36.0, 28.0),
        ] {
            theme::with_local(theme, || {
                let h = window(300.0, |ui| {
                    segmented(ui, &["By topic", "Files"], 0);
                    segmented_in_head(ui, &["All", "This project"], 0);
                });
                let rect = |words| h.get_by_label(words).rect();
                assert_eq!(rect("Files").height(), on_page);
                // Drawn 21 high by default; the click area reaches into the rim.
                assert_eq!(rect("All").height(), in_head);
                assert!(rect("By topic").right() <= rect("Files").left() + 0.01);
                assert!(rect("Files").bottom() < rect("All").top());
            });
        }
    }
}
