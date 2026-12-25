use super::*;
use egui_kittest::{kittest::Queryable, Harness};

#[test]
fn an_exponent_is_its_own_run_and_the_name_is_the_text_as_written() {
    assert_eq!(
        runs("exp^(s) − 1"),
        [("exp", false), ("s", true), (" − 1", false)]
    );
    assert_eq!(runs("a^(b"), [("a^(b", false)]);
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(240., 200.))
        .build_ui(|ui| {
            formula(ui, "Δ = 100 × (observed / exp^(s) − 1)");
        });
    h.run();
    let rect = h.get_by_label("Δ = 100 × (observed / exp^(s) − 1)").rect();
    assert!(rect.width() <= 240.0);
    assert!(rect.height() >= 2.0 * PADDING);
}
