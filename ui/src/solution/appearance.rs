//! The look of the window, chosen on the settings page.
use super::widgets::{self, card, Lang};
use super::Studio;
use crate::{theme, themes};
use eframe::egui::Ui;

impl Studio {
    /// As saved; `themes::find` says which theme that is.
    pub(crate) fn theme_id(&self) -> &str {
        &self.prefs.theme
    }

    /// `ui/theme.json` is drawn instead of the chosen theme.
    pub(crate) fn theme_comes_from_file(&mut self, file: bool) {
        self.theme_from_file = file;
    }

    pub(super) fn appearance(&mut self, ui: &mut Ui, l: Lang) {
        card(ui, l.t("Appearance", "Wygląd"), |ui| {
            let chosen = themes::find(&self.prefs.theme).id;
            ui.horizontal_wrapped(|ui| {
                // Far more than between a circle and its label, so each pair reads as one.
                ui.spacing_mut().item_spacing.x = theme::space::XL();
                for built_in in &themes::BUILT_IN {
                    let name = l.t(built_in.en, built_in.pl);
                    let radio = ui.radio(built_in.id == chosen, name);
                    let radio = widgets::reveal_focus(radio);
                    if radio.clicked() && built_in.id != chosen {
                        self.prefs.theme = built_in.id.to_owned();
                        if !self.theme_from_file {
                            built_in.show();
                            ui.ctx().request_repaint();
                        }
                    }
                }
            });
            if self.theme_from_file {
                ui.weak(l.t(
                    "ui/theme.json is in use. Your choice is saved and shows at a start without that file.",
                    "Działa plik ui/theme.json. Wybór jest zapisany i będzie widoczny po uruchomieniu bez tego pliku.",
                ));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn a_choice_stands_well_apart_from_the_next() {
        let mut frames = 0;
        let mut h = Harness::new_ui_state(
            move |ui, studio: &mut Studio| {
                crate::theme::apply(ui.ctx());
                frames += 1;
                if frames > 1 {
                    studio.appearance(ui, Lang(false));
                } else {
                    ui.ctx().request_repaint();
                }
            },
            Studio::default(),
        );
        h.run();
        let first = h.get_by_label("Readable").rect();
        let second = h.get_by_label("Violet").rect();
        let inside = crate::theme::with(|t| t.space.xs) + 2.0;
        assert!(
            second.left() - first.right() >= 3.0 * inside,
            "{first:?} {second:?}"
        );
    }

    // A file in use, so that the choice does not reach the theme the other tests draw with.
    // Switching the theme itself is tested in `tests/themes.rs`, a process of its own.
    #[test]
    fn with_a_theme_file_the_choice_is_saved_and_the_setting_says_why_nothing_changes() {
        for (pl, violet, says) in [
            (false, "Violet", "ui/theme.json is in use"),
            (true, "Fioletowy", "Działa plik ui/theme.json"),
        ] {
            let mut studio = Studio {
                theme_from_file: true,
                ..Studio::default()
            };
            let mut frames = 0;
            let mut h = Harness::new_ui_state(
                move |ui, studio: &mut Studio| {
                    // The fonts of the theme are there from the second frame.
                    crate::theme::apply(ui.ctx());
                    frames += 1;
                    if frames > 1 {
                        studio.appearance(ui, Lang(pl));
                    } else {
                        ui.ctx().request_repaint();
                    }
                },
                studio,
            );
            h.run();
            h.get_by_label_contains(says);
            h.get_by_label(violet).click();
            h.run();
            studio = std::mem::take(h.state_mut());
            assert_eq!(studio.theme_id(), "violet");
            assert_eq!(studio.saved_value()["theme"], "violet");
        }
    }
}
