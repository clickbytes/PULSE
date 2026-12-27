//! A line of words at the left and controls at the right, which wraps when the two do not fit.
use super::*;
use eframe::egui::{vec2, Align, Id, Layout, Rect, UiBuilder, Vec2};

/// Room in which nothing wraps while a side is measured.
const UNBOUNDED: f32 = 100_000.0;

/// `words` at the left and `controls` at the right edge, on one line when the two fit at their
/// natural widths, with the theme's gap between items; otherwise `controls` go under the words,
/// start at the left edge and wrap among themselves. Returns what `words` returns. The words
/// come first for the keyboard. Both sides have to be as wide as what they hold: a side that
/// fills the room it is given always takes two lines.
///
/// Each closure runs twice in a frame: first to be measured, then to be drawn. The measuring run
/// is a sizing pass that is invisible and disabled, so it paints nothing, takes no focus, is not
/// in the accessibility tree and no response in it is clicked or changed. Act on a response and
/// the action happens once; anything a closure does without asking a response happens twice, and
/// what it writes outside is what the second run wrote. Ids made from the `Ui` differ between
/// the runs; a control with a fixed `Id::new` would be there twice, so give it none.
pub(in crate::solution) fn bar<R>(
    ui: &mut Ui,
    mut words: impl FnMut(&mut Ui) -> R,
    mut controls: impl FnMut(&mut Ui),
) -> R {
    // The same ids for the controls on one line and on two, so that focus survives a resize.
    let drawn = ui.next_auto_id().with("bar-controls");
    let width = ui.available_width();
    let needed_by_words = measure(ui, "bar-words", Layout::top_down(Align::Min), |ui| {
        words(ui);
    });
    let across = Layout::left_to_right(Align::Min);
    let needed = measure(ui, "bar-measure", across, &mut controls).x;
    let gap = ui.spacing().item_spacing.x;
    if needed <= 0.0 || needed_by_words.x + gap + needed <= width {
        ui.horizontal_top(|ui| {
            let out = ui.vertical(&mut words).inner;
            // whole points, so that rounding never leaves the controls less than they need
            ui.add_space((ui.available_width() - needed).floor().max(0.0));
            wrapped(ui, drawn, &mut controls);
            out
        })
        .inner
    } else {
        let out = ui.vertical(&mut words).inner;
        wrapped(ui, drawn, &mut controls);
        out
    }
}

/// The size `add` takes when nothing holds it back. See `bar` for how this run behaves.
fn measure(ui: &mut Ui, salt: &str, layout: Layout, add: impl FnOnce(&mut Ui)) -> Vec2 {
    let room = Rect::from_min_size(ui.cursor().min, vec2(UNBOUNDED, UNBOUNDED));
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(salt)
            .max_rect(room)
            .layout(layout)
            .sizing_pass()
            .invisible(),
    );
    add(&mut child);
    child.min_rect().size()
}

fn wrapped(ui: &mut Ui, id: Id, controls: &mut impl FnMut(&mut Ui)) {
    ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
        ui.horizontal_wrapped(controls);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Key;
    use egui_kittest::{kittest::Queryable, Harness};
    use std::cell::Cell;

    const WIDTHS: [f32; 3] = [1100.0, 712.0, 300.0];
    const WORDS: &str = "Results of the grid comparison";
    const CONTROLS: [&str; 3] = ["Open formula", "Show the data", "Compare the versions"];

    /// A link among the words, then three buttons; `clicks` counts the clicks on any of them.
    fn drawn<'a>(width: f32, clicks: &'a Cell<usize>) -> Harness<'a> {
        Harness::builder()
            .with_size(vec2(width, 400.0))
            .with_context_setup(theme::apply)
            .build_ui(move |ui| {
                let count = |response: Response| {
                    if response.clicked() {
                        clicks.set(clicks.get() + 1);
                    }
                };
                bar(
                    ui,
                    |ui| {
                        ui.add(egui::Label::new(text(WORDS, 19.0, true)).wrap());
                        count(button(ui, "Source", ButtonStyle::Link));
                    },
                    |ui| {
                        for words in CONTROLS {
                            count(button(ui, words, ButtonStyle::Soft));
                        }
                    },
                );
            })
    }

    #[test]
    fn nothing_leaves_the_width_and_the_first_frame_is_final() {
        for width in WIDTHS {
            let clicks = Cell::new(0);
            let mut h = drawn(width, &clicks);
            h.step();
            let rects = |h: &Harness<'_>| {
                [WORDS, "Source"]
                    .iter()
                    .chain(&CONTROLS)
                    .map(|label| h.get_by_label(label).rect())
                    .collect::<Vec<_>>()
            };
            let first = rects(&h);
            h.run();
            assert_eq!(first, rects(&h), "{width}");
            for rect in &first {
                assert!(
                    rect.left() >= 0.0 && rect.right() <= width,
                    "{width} {rect:?}"
                );
            }
            let (words, button) = (first[0], first[2]);
            if width >= 712.0 {
                // one line: the last control ends at the right edge of the room
                assert!(button.top() < words.bottom(), "{width}");
                let end = first[4].right();
                let edge = width - first[0].left();
                assert!((edge - end).abs() <= 1.5, "{width} {end} {edge}");
            } else {
                assert!(button.top() >= first[1].bottom(), "{width}");
                assert_eq!(button.left(), words.left(), "{width}");
                assert!(first[4].top() > button.top(), "{width}: the controls wrap");
            }
        }
    }

    #[test]
    fn the_keyboard_goes_through_the_words_and_then_the_controls() {
        for width in WIDTHS {
            let clicks = Cell::new(0);
            let mut h = drawn(width, &clicks);
            h.run();
            for label in std::iter::once("Source").chain(CONTROLS) {
                h.key_press(Key::Tab);
                h.run();
                assert!(h.get_by_label(label).is_focused(), "{width} {label}");
            }
        }
    }

    #[test]
    fn a_click_lands_once() {
        for width in WIDTHS {
            let clicks = Cell::new(0);
            let mut h = drawn(width, &clicks);
            h.run();
            for (done, label) in ["Source", CONTROLS[0], CONTROLS[2]].iter().enumerate() {
                h.get_by_label(label).click();
                h.run();
                assert_eq!(clicks.get(), done + 1, "{width} {label}");
            }
            h.get_by_label(CONTROLS[1]).focus();
            h.run();
            h.key_press(Key::Enter);
            h.run();
            assert_eq!(clicks.get(), 4, "{width}");
        }
    }
}
