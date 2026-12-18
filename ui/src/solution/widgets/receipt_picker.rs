//! An editable archive locator owned by one comparison surface.
use super::*;

#[derive(Default)]
pub(in crate::solution) struct ReceiptPicker {
    selected: Option<String>,
    recent_open: bool,
    restore_recent_focus: bool,
}

impl ReceiptPicker {
    pub(in crate::solution) fn path<'a>(&'a self, setup: &'a str) -> &'a str {
        self.selected.as_deref().unwrap_or(setup).trim()
    }

    pub(in crate::solution) fn has_override(&self) -> bool {
        self.selected.is_some()
    }

    pub(in crate::solution) fn fields(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        setup: &str,
        recent: &[String],
    ) -> bool {
        let label = l.t("Archive path", "Ścieżka archiwum");
        let caption = ui.label(label);
        let mut input = self.selected.as_deref().unwrap_or(setup).to_owned();
        let editor = reveal_focus(
            ui.add(
                egui::TextEdit::singleline(&mut input)
                    .desired_width(f32::INFINITY)
                    .hint_text(label),
            )
            .labelled_by(caption.id),
        );
        let mut changed = editor.changed();
        if changed {
            self.selected = Some(input);
        }
        if self.has_override()
            && reveal_focus(ui.button(l.t("Use Setup path", "Użyj ścieżki z konfiguracji")))
                .clicked()
        {
            self.selected = None;
            changed = true;
            editor.request_focus();
        }

        let effective = self.path(setup);
        if effective.is_empty() {
            ui.weak(l.t("No archive selected", "Nie wybrano archiwum"));
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.weak(l.t("Effective archive", "Używane archiwum"));
                ui.add(egui::Label::new(effective).wrap());
            });
        }
        changed |= self.recent(ui, l, setup, &recent[..recent.len().min(12)]);
        if changed {
            ui.ctx().request_repaint();
        }
        changed
    }

    fn recent(&mut self, ui: &mut Ui, l: Lang, setup: &str, recent: &[String]) -> bool {
        let disclosure = if recent.len() > 2 {
            let label = format!(
                "{} · {}",
                l.t("Recent archives", "Ostatnie archiwa"),
                recent.len()
            );
            let response = ui
                .push_id("recent-archives-toggle", |ui| {
                    reveal_focus(ui.selectable_label(self.recent_open, label))
                })
                .inner;
            if std::mem::take(&mut self.restore_recent_focus) {
                response.request_focus();
                response.scroll_to_me(None);
            }
            if response.clicked() {
                self.recent_open = !self.recent_open;
            }
            if !self.recent_open {
                return false;
            }
            Some(response)
        } else {
            self.recent_open = false;
            self.restore_recent_focus = false;
            None
        };
        let mut changed = false;
        for (index, path) in recent.iter().enumerate() {
            let label = format!("{} · #{}", l.t("Use archive", "Użyj archiwum"), index + 1);
            ui.horizontal_wrapped(|ui| {
                if reveal_focus(ui.selectable_label(self.path(setup) == path.trim(), label))
                    .clicked()
                {
                    self.selected = Some(path.clone());
                    changed = true;
                }
                ui.add(egui::Label::new(path.as_str()).wrap());
            });
        }
        if changed && disclosure.is_some() {
            self.recent_open = false;
            self.restore_recent_focus = true;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    struct Pair {
        first: ReceiptPicker,
        second: ReceiptPicker,
        setup: String,
        recent: Vec<String>,
        first_visible: bool,
    }

    type Window = Harness<'static, Pair>;

    fn window() -> Window {
        Harness::builder()
            .with_size(egui::vec2(350., 650.))
            .with_context_setup(theme::apply)
            .with_accessibility_check(true)
            .build_ui_state(
                |ui, pair| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if pair.first_visible {
                            ui.push_id("first", |ui| {
                                pair.first
                                    .fields(ui, Lang(false), &pair.setup, &pair.recent);
                            });
                        }
                        ui.push_id("second", |ui| {
                            pair.second
                                .fields(ui, Lang(true), &pair.setup, &pair.recent);
                        });
                    });
                },
                Pair {
                    first: ReceiptPicker::default(),
                    second: ReceiptPicker::default(),
                    setup: "  setup-original.json  ".into(),
                    recent: vec![format!(
                        "C:/archives/{}/retained.json",
                        "deep-source-".repeat(12)
                    )],
                    first_visible: true,
                },
            )
    }

    fn edit(h: &mut Window, caption: &str, value: &str) {
        h.query_all_by_label(caption)
            .find(|node| node.accesskit_node().role() == egui::accesskit::Role::TextInput)
            .unwrap()
            .focus();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        if value.is_empty() {
            h.key_press(egui::Key::Backspace);
        } else {
            h.event(egui::Event::Text(value.into()));
        }
        h.run();
    }

    fn press(h: &mut Window, label: &str) {
        h.get_by_label(label).focus();
        h.run();
        assert!(h.get_by_label(label).is_focused());
        h.key_press(egui::Key::Enter);
        h.run();
    }

    #[test]
    fn independent_pickers_respect_blank_override_and_return_to_setup_by_keyboard() {
        let mut h = window();
        edit(&mut h, "Archive path", "");
        assert!(h.state().first.has_override());
        assert_eq!(h.state().first.path(&h.state().setup), "");
        h.get_by_label("No archive selected");
        assert_eq!(
            h.state().second.path(&h.state().setup),
            "setup-original.json"
        );
        h.state_mut().setup = "setup-replacement.json".into();
        h.run();
        assert_eq!(h.state().first.path(&h.state().setup), "");
        assert_eq!(
            h.state().second.path(&h.state().setup),
            "setup-replacement.json"
        );

        press(&mut h, "Use Setup path");
        assert!(!h.state().first.has_override());
        assert!(h
            .query_all_by_label("Archive path")
            .any(|node| node.is_focused()));
        assert_eq!(
            h.state().first.path(&h.state().setup),
            "setup-replacement.json"
        );
    }

    #[test]
    fn long_recent_path_wraps_and_reopening_with_a_new_picker_clears_the_override() {
        let mut h = window();
        press(&mut h, "Use archive · #1");
        let recent = h.state().recent[0].clone();
        assert_eq!(h.state().first.path(&h.state().setup), recent);
        assert_eq!(
            h.state().second.path(&h.state().setup),
            "setup-original.json"
        );
        let paths: Vec<_> = h
            .query_all_by_label(&recent)
            .map(|node| node.rect())
            .collect();
        assert!(paths.iter().filter(|rect| rect.height() > 25.).count() >= 2);
        assert!(paths.iter().all(|rect| rect.max.x <= 350.));

        h.state_mut().first_visible = false;
        h.run();
        let state = h.state_mut();
        state.first = ReceiptPicker::default();
        state.first_visible = true;
        h.run();
        let field = h
            .query_all_by_label("Archive path")
            .find(|node| node.accesskit_node().role() == egui::accesskit::Role::TextInput)
            .unwrap();
        assert_eq!(field.value().as_deref(), Some("  setup-original.json  "));
        assert!(!h.state().first.has_override());
        assert!(h.query_by_label("Use Setup path").is_none());
    }

    #[test]
    fn long_recent_list_folds_after_keyboard_selection_and_tab_reaches_run() {
        let mut h = Harness::builder()
            .with_size(egui::vec2(380., 560.))
            .with_context_setup(theme::apply)
            .with_accessibility_check(true)
            .build_ui_state(
                |ui, pair: &mut Pair| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.push_id("first", |ui| {
                            pair.first
                                .fields(ui, Lang(false), &pair.setup, &pair.recent);
                        });
                        reveal_focus(ui.button("Run comparison"));
                        ui.push_id("second", |ui| {
                            pair.second
                                .fields(ui, Lang(true), &pair.setup, &pair.recent);
                        });
                    });
                },
                Pair {
                    first: ReceiptPicker::default(),
                    second: ReceiptPicker::default(),
                    setup: "default.json".into(),
                    recent: (1..=12)
                        .map(|index| {
                            format!(
                                "C:/archives/{}/snapshot-{index:02}.json",
                                "long-folder-".repeat(12)
                            )
                        })
                        .collect(),
                    first_visible: true,
                },
            );
        let disclosure = "Recent archives · 12";
        assert!(h.query_by_label("Use archive · #1").is_none());
        assert!(h.get_by_label("Run comparison").rect().max.y <= 560.);
        press(&mut h, disclosure);
        assert!(h.get_by_label("Use archive · #12").rect().max.y > 560.);
        assert!(h.query_by_label("Użyj archiwum · #1").is_none());
        press(&mut h, "Use archive · #12");
        assert_eq!(h.state().first.path(&h.state().setup), h.state().recent[11]);
        assert_eq!(h.state().second.path(&h.state().setup), "default.json");
        assert!(h.query_by_label("Use archive · #12").is_none());
        let focused = h.get_by_label(disclosure);
        assert!(focused.is_focused());
        assert!(focused.rect().min.y >= 0. && focused.rect().max.y <= 560.);
        h.key_press(egui::Key::Tab);
        h.run();
        assert!(h.get_by_label("Run comparison").is_focused());

        press(&mut h, disclosure);
        assert!(h.query_by_label("Use archive · #1").is_some());
        h.state_mut().first = ReceiptPicker::default();
        h.run();
        assert!(h.query_by_label("Use archive · #1").is_none());
    }
}
