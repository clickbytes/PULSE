use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn a_short_path_has_the_height_of_the_line_and_a_long_one_wraps_inside_the_window() {
    let long = "SEED + SYNAPSE › SEED › Claim C-017 › version 2 › compare ".repeat(4);
    let name = long.clone();
    let h = window(200., move |ui| {
        show(ui, "SEED + SYNAPSE › SEED", None);
        show(ui, &long, None);
    });
    let short = h.get_by_label("SEED + SYNAPSE › SEED").rect();
    assert!((short.height() - HEIGHT).abs() < 0.5);
    let wrapped = h.get_by_label(&name).rect();
    assert!(wrapped.height() > HEIGHT && wrapped.right() <= 200.0 + 0.5);
}

/// Where the words `text` are painted in the frame that is shown.
fn painted_at(h: &egui_kittest::Harness<'_>, text: &str) -> f32 {
    h.output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => Some(shape.pos.x),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text} is not painted"))
}

#[test]
fn over_a_document_the_path_starts_where_its_text_does_from_the_first_frame() {
    use super::super::document::{document, Style};
    for theme in [theme::Theme::default(), theme::readable()] {
        theme::with_local(theme, || {
            for (width, wide) in [(300.0, false), (1400.0, true)] {
                // One step of the harness is one frame of the window.
                let h = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(width, 320.0))
                    .with_max_steps(1)
                    .with_context_setup(theme::apply)
                    .build_ui(|ui| {
                        over(ui, Some("Lab › Claim"), |ui| {
                            document(ui, &Style::default(), |ui| {
                                ui.label("The text");
                            });
                        });
                    });
                let path = painted_at(&h, "Lab › Claim");
                let text = painted_at(&h, "The text");
                assert!((path - text).abs() < 1.0, "{width}: {path} {text}");
                assert_eq!(path > 100.0, wide, "{width}: {path}");
            }
        });
    }
}

#[test]
fn over_another_page_the_path_stands_at_the_margin() {
    let h = window(1400.0, |ui| {
        over(ui, Some("Lab › Files"), |ui| {
            ui.label("A list");
        });
    });
    assert!(painted_at(&h, "Lab › Files") < 30.0);
}
