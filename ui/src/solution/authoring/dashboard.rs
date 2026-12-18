//! Edit the portable dashboard order in an isolated form draft.
use super::*;
use model::Dashboard;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Up(Widget),
    Down(Widget),
    Hide(Widget),
    Show(Widget),
    Reset,
}

pub(super) fn show(ui: &mut Ui, l: Lang, draft: &mut Dashboard, focus_editor: &mut bool) {
    let focus_id = ui.make_persistent_id("dashboard-focus");
    let focus = ui
        .data_mut(|d| d.remove_temp::<Option<Action>>(focus_id).flatten())
        .or_else(|| std::mem::take(focus_editor).then(|| initial_focus(draft)));
    let mut action = None;
    ui.label(if draft.is_default() {
        l.t("Default dashboard", "Domyślny pulpit")
    } else {
        l.t("Custom dashboard", "Własny pulpit")
    });
    let ordered = draft.ordered();
    widgets::paired(ui, |ui, column| {
        if column == 0 {
            ui.strong(l.t("Shown widgets in order", "Kolejność widocznych widżetów"));
            for (index, &widget) in ordered.iter().enumerate() {
                ui.push_id(widget as u8, |ui| {
                    let name = l.title(widget);
                    ui.label(format!("{} · {name}", index + 1));
                    ui.horizontal_wrapped(|ui| {
                        for (enabled, text, cmd) in [
                            (
                                index > 0,
                                l.t("Move up", "Przesuń wyżej"),
                                Action::Up(widget),
                            ),
                            (
                                index + 1 < ordered.len(),
                                l.t("Move down", "Przesuń niżej"),
                                Action::Down(widget),
                            ),
                            (
                                ordered.len() > 1,
                                l.t("Hide", "Ukryj"),
                                Action::Hide(widget),
                            ),
                        ] {
                            let name = format!("{text} · {name}");
                            if control(ui, enabled, text, &name, focus == Some(cmd)) {
                                action = Some(cmd);
                            }
                        }
                    });
                });
            }
            if ordered.len() == 1 {
                ui.weak(l.t(
                    "Keep at least one widget.",
                    "Pozostaw co najmniej jeden widżet.",
                ));
            }
        } else {
            ui.strong(l.t("Hidden widgets", "Ukryte widżety"));
            for widget in Widget::ALL.into_iter().filter(|w| !ordered.contains(w)) {
                ui.push_id(widget as u8, |ui| {
                    let name = format!("{} · {}", l.t("Show", "Pokaż"), l.title(widget));
                    let cmd = Action::Show(widget);
                    if control(ui, true, &name, &name, focus == Some(cmd)) {
                        action = Some(cmd);
                    }
                });
            }
            if ordered.len() == Widget::ALL.len() {
                ui.weak(l.t("All widgets shown", "Wszystkie widżety są widoczne"));
            }
        }
    });
    let label = l.t("Use default dashboard", "Użyj domyślnego pulpitu");
    if control(
        ui,
        !draft.is_default(),
        label,
        label,
        focus == Some(Action::Reset),
    ) {
        action = Some(Action::Reset);
    }
    if let Some(next) = action.and_then(|action| apply(draft, action)) {
        ui.data_mut(|d| d.insert_temp(focus_id, Some(next)));
        ui.ctx().request_repaint();
    }
}

fn control(ui: &mut Ui, enabled: bool, text: &str, accessible: &str, focus: bool) -> bool {
    let response =
        reveal_focus(ui.add_enabled(enabled, egui::Button::new(text))).accessible_name(accessible);
    if focus && enabled {
        response.request_focus();
        response.scroll_to_me(None);
    }
    response.clicked()
}

fn initial_focus(draft: &Dashboard) -> Action {
    if draft.ordered().len() > 1 {
        Action::Down(draft.ordered()[0])
    } else {
        Action::Reset
    }
}

fn apply(draft: &mut Dashboard, action: Action) -> Option<Action> {
    match action {
        Action::Up(widget) | Action::Down(widget) => {
            let up = matches!(action, Action::Up(_));
            draft.move_by(widget, if up { -1 } else { 1 }).ok()?;
            let order = draft.ordered();
            if up && order.first() == Some(&widget) {
                Some(Action::Down(widget))
            } else if !up && order.last() == Some(&widget) {
                Some(Action::Up(widget))
            } else {
                Some(action)
            }
        }
        Action::Hide(widget) => {
            draft.set_visible(widget, false).ok()?;
            Some(Action::Show(widget))
        }
        Action::Show(widget) => {
            draft.set_visible(widget, true).ok()?;
            Some(Action::Hide(widget))
        }
        Action::Reset => {
            draft.reset();
            Some(initial_focus(draft))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    type Window = Harness<'static, (Dashboard, bool)>;

    fn window(width: f32, l: Lang, order: Vec<Widget>) -> Window {
        let mut manifest = crate::solution::testkit::workspace().manifest;
        manifest.widgets = order;
        Harness::builder()
            .with_size(egui::vec2(width, 720.))
            .with_context_setup(theme::apply)
            .with_accessibility_check(true)
            .build_ui_state(
                move |ui, (draft, focus)| {
                    egui::ScrollArea::vertical().show(ui, |ui| show(ui, l, draft, focus));
                },
                (Dashboard::new(&manifest), true),
            )
    }

    fn press(h: &mut Window, caption: &str) {
        h.get_by_label(caption).focus();
        h.run();
        assert!(h.get_by_label(caption).is_focused());
        h.key_press(egui::Key::Enter);
        h.run();
    }

    #[test]
    fn narrow_keyboard_restores_focus_at_reorder_and_visibility_boundaries() {
        let mut h = window(
            420.,
            Lang(true),
            vec![Widget::Overview, Widget::Measurements],
        );
        h.run();
        let down = "Przesuń niżej · Przegląd badania";
        assert!(h.get_by_label(down).is_focused());
        press(&mut h, down);
        assert_eq!(
            h.state().0.ordered(),
            [Widget::Measurements, Widget::Overview]
        );
        assert!(h
            .get_by_label("Przesuń wyżej · Przegląd badania")
            .is_focused());
        assert!(h.get_by_label(down).accesskit_node().is_disabled());

        press(&mut h, "Ukryj · Przegląd badania");
        assert!(h.get_by_label("Pokaż · Przegląd badania").is_focused());
        assert!(h
            .get_by_label("Ukryj · Pomiary")
            .accesskit_node()
            .is_disabled());
        press(&mut h, "Pokaż · Przegląd badania");
        assert_eq!(
            h.state().0.ordered(),
            [Widget::Measurements, Widget::Overview]
        );
        assert!(h.get_by_label("Ukryj · Przegląd badania").is_focused());
    }

    #[test]
    fn wide_reset_distinguishes_explicit_all_from_default_order() {
        let mut h = window(1170., Lang(false), Widget::ALL.to_vec());
        let ordered = h.get_by_label("Shown widgets in order").rect();
        let hidden = h.get_by_label("Hidden widgets").rect();
        assert!(ordered.max.x < hidden.min.x);
        h.get_by_label("Custom dashboard");
        h.get_by_label("All widgets shown");
        press(&mut h, "Use default dashboard");
        assert!(h.state().0.is_default());
        assert_eq!(h.state().0.ordered(), Widget::ALL);
        h.get_by_label("Default dashboard");
        assert!(h.get_by_label("Move down · Research overview").is_focused());
        assert!(h
            .get_by_label("Use default dashboard")
            .accesskit_node()
            .is_disabled());
    }
}
