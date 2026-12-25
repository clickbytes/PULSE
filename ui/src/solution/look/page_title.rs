//! The title on top of a page: plain words on most pages, `.page-title` (a band) on Start.
use super::*;
use eframe::egui::Margin;

const PAD_X: i8 = 18;
const PAD_Y: i8 = 11;
const SIZE: f32 = 19.0;
const CAPTION: f32 = 10.0;
const TRACKING: f32 = 1.1;
/// From this width the tools stand beside the title, in this much room.
const BESIDE: f32 = 700.0;
const TOOLS: f32 = 340.0;

/// `caption` may be empty. Returns the response of the title.
pub(in crate::solution) fn page_title(
    ui: &mut Ui,
    caption: &str,
    title: &str,
    tools: impl FnOnce(&mut Ui),
) -> Response {
    let out = egui::Frame::new()
        .inner_margin(Margin::symmetric(0, 4))
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.set_min_width(width);
            if width >= BESIDE {
                ui.horizontal_top(|ui| {
                    let response = ui
                        .vertical(|ui| {
                            ui.set_width(width - TOOLS);
                            words(ui, caption, title)
                        })
                        .inner;
                    ui.horizontal_wrapped(tools);
                    response
                })
                .inner
            } else {
                let response = ui.vertical(|ui| words(ui, caption, title)).inner;
                ui.horizontal_wrapped(tools);
                response
            }
        });
    out.inner
}

/// The same words on a raised band, `under` them inside it, and a line under the band.
pub(in crate::solution) fn page_band(
    ui: &mut Ui,
    caption: &str,
    title: &str,
    under: impl FnOnce(&mut Ui),
) -> Response {
    let out = egui::Frame::new()
        .fill(theme::RAISED())
        .inner_margin(Margin::symmetric(PAD_X, PAD_Y))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let response = words(ui, caption, title);
            under(ui);
            response
        });
    line_below(ui, out.response.rect);
    out.inner
}

fn words(ui: &mut Ui, caption: &str, title: &str) -> Response {
    if !caption.is_empty() {
        capitals(ui, caption, CAPTION, TRACKING, theme::TEXT_3());
    }
    ui.add(egui::Label::new(text(title, SIZE, true).color(theme::TEXT())).wrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn the_title_wraps_inside_the_band() {
        for width in [240.0, 900.0] {
            let long = "Claim C-017 ".repeat(20);
            let words = long.clone();
            let mut h = Harness::builder()
                .with_size(egui::vec2(width, 400.0))
                .with_context_setup(theme::apply)
                .build_ui(move |ui| {
                    page_title(ui, "Claim", &words, |ui| {
                        let _ = ui.button("Back");
                    });
                });
            h.run();
            assert!(h.get_by_label(&long).rect().right() <= width);
            assert!(h.get_by_label("Back").rect().right() <= width);
            h.get_by_label("Claim");
        }
    }
}
