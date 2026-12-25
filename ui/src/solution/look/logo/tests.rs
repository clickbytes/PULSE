use super::super::common::window;
use super::*;
use egui_kittest::kittest::Queryable;

#[test]
fn the_name_stays_when_only_the_sign_is_drawn() {
    for words in [true, false] {
        let h = window(200.0, move |ui| {
            show(ui, words);
        });
        let rect = h.get_by_label(NAME).rect();
        assert_eq!(rect.height(), HEIGHT);
        assert!(rect.width() <= 120.0);
    }
}
