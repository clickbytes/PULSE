//! `.token`: the code of a thing, such as C-017; a link when it opens the thing.
use super::common::{one_line, put};
use super::row::room;
use super::*;
use eframe::egui::vec2;

const HEIGHT: f32 = 22.0;
const PAD: f32 = 7.0;
const RADIUS: u8 = 4;
const SIZE: f32 = 11.0;
const TRACKING: f32 = 0.4;

pub(in crate::solution) fn token(ui: &mut Ui, code: &str, ink: Ink) -> Response {
    draw(ui, code, ink, false)
}

pub(in crate::solution) fn token_link(ui: &mut Ui, code: &str, ink: Ink) -> Response {
    draw(ui, code, ink, true)
}

fn draw(ui: &mut Ui, code: &str, ink: Ink, link: bool) -> Response {
    let width = room(ui) - 2.0 * PAD;
    let galley = one_line(ui, code, mono(SIZE), ink.color(), TRACKING, width);
    let size = vec2(galley.size().x + 2.0 * PAD, HEIGHT);
    let sense = if link { Sense::click() } else { Sense::hover() };
    let (rect, mut response) = ui.allocate_exact_size(size, sense);
    let ground = if link && response.hovered() {
        theme::HOVER()
    } else {
        theme::OVERLAY()
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(RADIUS), ground);
    let elided = galley.elided;
    put(ui, rect.left() + PAD, rect.center().y, galley);
    let role = if link {
        egui::Role::Link
    } else {
        egui::Role::Label
    };
    response.widget_info(|| WidgetInfo::labeled(role, ui.is_enabled(), code));
    if elided {
        response = response.on_hover_text(code);
    }
    if link {
        ring(ui, &response, RADIUS);
        response =
            crate::widgets::reveal_focus(response).on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn a_code_that_opens_something_is_a_link() {
        let long = "C-".repeat(80);
        let code = long.clone();
        let mut h = Harness::builder()
            .with_size(vec2(240.0, 200.0))
            .with_context_setup(theme::apply)
            .build_ui(move |ui| {
                token_link(ui, "C-017", Ink::Claim);
                token(ui, &code, Ink::Text);
            });
        h.run();
        let node = h.get_by_role_and_label(egui::accesskit::Role::Link, "C-017");
        assert_eq!(node.rect().height(), HEIGHT);
        assert!(h.get_by_label(&long).rect().right() <= 240.0);
    }
}
