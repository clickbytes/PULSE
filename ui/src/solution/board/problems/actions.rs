//! "What you can do": the list in a popup over the page, its entries, and the name that is recorded.
use super::super::review_queue;
use super::view::PanelState;
use super::*;
use crate::solution::look::quick_fix;

const PANEL: Panel = Panel::Problems;
const ACTOR: &str = "workbench-actor";

/// The actions in a window of their own, over the page: never cut off by the panel.
pub(super) fn actions_popup(
    b: &mut Board<'_>,
    ui: &mut Ui,
    row: &Row,
    state: &mut PanelState,
    button: &egui::Response,
) {
    if button.clicked() {
        state.menu = !state.menu;
    }
    // Taken, so that the same press does not also close the preview behind the menu.
    if state.menu
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
    {
        state.menu = false;
        button.request_focus();
    }
    if !state.menu {
        return;
    }
    let screen = ui.ctx().content_rect();
    let width = quick_fix::WIDTH.min(screen.width() - 32.0);
    let mut open = true;
    egui::Popup::from_response(button)
        .id(egui::Id::unique("workbench-problem-actions"))
        .align(egui::RectAlign::TOP_END)
        .frame(egui::Frame::NONE)
        .open_bool(&mut open)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(width);
            // An area starts out 400 high; the whole list should be in sight where it fits.
            let height = (screen.height() - 140.0).max(160.0);
            egui::ScrollArea::vertical()
                .max_height(height)
                .min_scrolled_height(height)
                .show(ui, |ui| draw_actions(b, ui, row, state));
        });
    if !open {
        state.menu = false;
    }
    let opened = b.page_out.as_ref().map(|(page, _)| page.clone());
    if let Some(page) = opened {
        state.menu = false;
        state.opened = Some((row.id.clone(), page));
    }
}

fn draw_actions(b: &mut Board<'_>, ui: &mut Ui, row: &Row, state: &mut PanelState) {
    let l = b.l;
    let title = l.t("What you can do", "Co można zrobić");
    quick_fix::frame(ui, title, |ui| {
        if row.actions.is_empty() {
            quick_fix::note(
                ui,
                l.t(
                    "Nothing can be done about this from here",
                    "Stąd nie da się nic z tym zrobić",
                ),
            );
        }
        for (index, offer) in row.actions.iter().enumerate() {
            if index > 0 {
                quick_fix::separator(ui);
            }
            ui.push_id((index, offer.id), |ui| draw_offer(b, ui, row, offer, state));
        }
    });
}

fn draw_offer(b: &mut Board<'_>, ui: &mut Ui, row: &Row, offer: &Offer, state: &mut PanelState) {
    let l = b.l;
    let entry = |ui: &mut Ui, enabled, open| {
        quick_fix::item(ui, &offer.label, &offer.effect, enabled, open)
    };
    match &offer.act {
        Ok(Act::Open(page)) => {
            let response = entry(ui, true, false);
            b.utility_follow(response, PANEL, page.clone());
        }
        Ok(Act::Setup(target)) => {
            if entry(ui, true, false).clicked() {
                b.detail_action = Some((target.clone(), explorer::Action::Setup));
            }
        }
        Ok(Act::Draft(point)) => {
            if entry(ui, true, false).clicked() {
                match point.freeze(b.w) {
                    Ok(sample) => b.draft_sample = Some(sample),
                    Err(error) => state.error = Some((row.id.clone(), error.to_string())),
                }
            }
        }
        Ok(Act::OldResult(task)) => {
            let id = ui.make_persistent_id(("disclosure", task));
            let mut open = ui.data(|data| data.get_temp::<bool>(id).unwrap_or_default());
            if entry(ui, true, open).clicked() {
                open = !open;
                ui.data_mut(|data| data.insert_temp(id, open));
            }
            if open {
                if let Some(task) = b.tasks.and_then(|tasks| tasks.get(task)) {
                    old_results::record(ui, l, task);
                }
            }
        }
        Ok(Act::Queue(point)) => {
            let name = name_field(ui, l, b.requester);
            let ready = !name.trim().is_empty() && !b.busy;
            if b.busy {
                quick_fix::note(ui, review_queue::busy_note(l));
            }
            if entry(ui, ready, false).clicked() {
                match point.freeze(b.w) {
                    Ok(target) => {
                        state.error = None;
                        b.store_action = Some(pulse::verification::Action::Queue {
                            target: Box::new(target),
                            requested_by: name.trim().into(),
                        });
                        state.head = Some(row.family);
                    }
                    Err(error) => state.error = Some((row.id.clone(), error.to_string())),
                }
            }
            if name.trim().is_empty() {
                quick_fix::note(
                    ui,
                    l.t(
                        "Type your name: a check records who asked for it",
                        "Wpisz imię: sprawdzenie zapisuje, kto o nie poprosił",
                    ),
                );
            }
        }
        Err(reason) => {
            entry(ui, false, false);
            quick_fix::note(ui, reason);
        }
    }
}

/// One name for every action that records who asked. The one from the local checks view stands
/// until another is typed here.
pub(in crate::solution::board) fn name_field(ui: &mut Ui, l: Lang, requester: &str) -> String {
    let id = egui::Id::unique(ACTOR);
    let mut name: String = ui
        .data(|data| data.get_temp(id))
        .unwrap_or_else(|| requester.to_owned());
    let label = ui.label(l.t("Your name", "Twoje imię"));
    let field = ui
        .add(egui::TextEdit::singleline(&mut name))
        .labelled_by(label.id);
    if widgets::reveal_focus(field).changed() {
        ui.data_mut(|data| data.insert_temp(id, name.clone()));
    }
    name
}
