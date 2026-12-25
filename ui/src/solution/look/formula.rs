//! One formula on its own line; `^(…)` is set as an exponent (`Formula.css`, `Formula.js`).
use super::*;
use eframe::egui::{text::LayoutJob, Align, TextFormat};

#[cfg(test)]
mod tests;

const PADDING: f32 = 18.0;
const SIZE: f32 = 28.0;
const EXPONENT: f32 = 18.0;

/// The runs of a formula, each with whether it is an exponent.
fn runs(words: &str) -> Vec<(&str, bool)> {
    let mut found = Vec::new();
    let mut rest = words;
    while let Some(start) = rest.find("^(") {
        let inside = &rest[start + 2..];
        let Some(end) = inside.find(')') else {
            break;
        };
        found.push((&rest[..start], false));
        found.push((&inside[..end], true));
        rest = &inside[end + 1..];
    }
    found.push((rest, false));
    found.retain(|(run, _)| !run.is_empty());
    found
}

pub(in crate::solution) fn formula(ui: &mut Ui, words: &str) -> Response {
    let mut job = LayoutJob::default();
    for (run, raised) in runs(words) {
        job.append(
            run,
            0.0,
            TextFormat {
                font_id: font(if raised { EXPONENT } else { SIZE }, false),
                color: theme::ACCENT_TEXT(),
                italics: true,
                valign: if raised { Align::TOP } else { Align::BOTTOM },
                ..Default::default()
            },
        );
    }
    job.wrap.max_width = (ui.available_width() - 2.0 * PADDING).max(0.0);
    job.halign = Align::Center;
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let size = egui::vec2(ui.available_width(), galley.size().y + 2.0 * PADDING);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let at = egui::pos2(rect.center().x, rect.top() + PADDING);
    ui.painter().galley(at, galley, theme::ACCENT_TEXT());
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, words));
    response
}
