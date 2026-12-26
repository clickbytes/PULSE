//! Opening and switching projects: the start screen without a repository, else the Open dialog,
//! also over the research window.
mod card;

use super::Cx;
use crate::solution::{is_manifest, look, widgets::Lang};
use crate::{theme, Model};
use eframe::egui::{self, Event, Id, Key, Modifiers, Ui};
use std::path::Path;
use std::time::Duration;

/// Everything shown here is kept in `Model`, which the keys of the list share.
#[derive(Default)]
pub(super) struct State {}

/// What a choice in the card did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Chosen {
    /// A repository is now open.
    Opened,
    /// A lab, or the research window, was asked for.
    Lab,
    /// The close button in the head.
    Closed,
}

/// The widest the start screen's card is.
const CARD: f32 = 720.0;

/// The frame in which the research window was drawn with the new face on.
fn face() -> Id {
    Id::unique("repo-projects-face")
}

/// The research window's menu asked for the list of projects.
fn asked() -> Id {
    Id::unique("repo-projects-asked")
}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    // A lab chosen here leaves this face; the dialog must not wait for the way back.
    if cx.m.solution.active {
        cx.m.open_dialog = false;
        return;
    }
    if cx.m.session.is_none() {
        start(ui, cx.m, cx.l);
    } else if cx.m.open_dialog && !cx.m.help_open {
        // The help window would lie under the dialog's backdrop, so it takes the dialog's place.
        dialog(ui.ctx(), cx.m, cx.l, false);
    }
}

fn start(ui: &mut Ui, m: &mut Model, l: Lang) {
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(theme::CHROME()))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("repo-start")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space((ui.available_height() * 0.12).max(24.0));
                    let room = ui.available_width();
                    let width = room.min(CARD);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.add_space((room - width) / 2.0);
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            egui::Frame::new()
                                .fill(theme::PANEL())
                                .stroke(egui::Stroke::new(1.0, theme::LINE_STRONG()))
                                .corner_radius(6)
                                .show(ui, |ui| card::show(ui, m, l, false, false));
                        });
                    });
                });
        });
}

fn dialog(ctx: &egui::Context, m: &mut Model, l: Lang, over_lab: bool) -> Option<Chosen> {
    let height = (ctx.content_rect().height() - 100.0).max(160.0);
    let response = look::dialog::search(ctx, Id::unique("repo-projects"), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("repo-projects-dialog")
            .max_height(height)
            .show(ui, |ui| card::show(ui, m, l, over_lab, true))
            .inner
    });
    // A click outside closes it, as it closes the dialogs of the lab.
    let close = response.should_close();
    let chosen = response.inner;
    if close || matches!(chosen, Some(Chosen::Lab | Chosen::Closed)) {
        m.open_dialog = false;
    }
    if chosen == Some(Chosen::Closed) {
        surrender(ctx);
    }
    chosen
}

/// The research window's "Projects". False leaves it to the caller: the new face is off.
pub(crate) fn ask_projects(ctx: &egui::Context) -> bool {
    let frame = ctx.cumulative_frame_nr();
    let on = ctx.data(|d| d.get_temp::<u64>(face())) == Some(frame);
    if on {
        ctx.data_mut(|d| d.insert_temp(asked(), true));
        // The menu's own line must not keep Enter from the list.
        surrender(ctx);
    }
    on
}

pub(crate) fn projects_asked(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.remove_temp::<bool>(asked()))
        .unwrap_or(false)
}

/// The keys of the dialog over the research window, read before that window reads its own.
pub(crate) fn over_lab_keys(ctx: &egui::Context, m: &mut Model) {
    let frame = ctx.cumulative_frame_nr();
    let before = ctx.data(|d| d.get_temp::<u64>(face()));
    ctx.data_mut(|d| d.insert_temp(face(), frame));
    // The research window has just come up: a dialog left open by the other face goes.
    if !before.is_some_and(|at| at + 1 >= frame) {
        m.open_dialog = false;
    }
    // AltGr+O types a letter and arrives as Ctrl+Alt+O. In a text field Ctrl+O itself still
    // opens the list, as in the old window.
    let plain = ctx.input(|i| {
        i.events.iter().any(|event| {
            matches!(event, Event::Key { key: Key::O, modifiers, pressed: true, .. }
                if modifiers.command && !modifiers.alt)
        })
    });
    if plain && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::O)) {
        m.open_dialog = true;
        m.focus_open = true;
        m.rescan_projects();
        // A control of the research window must not keep Enter from the list.
        surrender(ctx);
    }
    if !m.open_dialog {
        return;
    }
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        m.open_dialog = false;
        surrender(ctx);
        return;
    }
    let typed_lab = m.path_field_focused && is_manifest(Path::new(m.open_text.trim()));
    let enter = ctx.input(|i| i.key_pressed(Key::Enter));
    crate::keys::project_list_keys(ctx, m);
    if enter && typed_lab {
        m.open_dialog = false;
    } else if !m.open_dialog {
        m.solution.active = false;
        ctx.request_repaint();
    }
    // The window behind gets no shortcut while the dialog is over it (SH1-5).
    ctx.input_mut(|i| {
        i.events.retain(|event| {
            !matches!(event, Event::Key { key, modifiers, pressed: true, .. }
                if shortcut(*key, *modifiers))
        })
    });
}

fn surrender(ctx: &egui::Context) {
    ctx.memory_mut(|mem| {
        if let Some(id) = mem.focused() {
            mem.surrender_focus(id);
        }
    });
}

/// A function key or a chord that is not one of a text field's own.
fn shortcut(key: Key, modifiers: Modifiers) -> bool {
    let function = matches!(
        key,
        Key::F1
            | Key::F2
            | Key::F3
            | Key::F4
            | Key::F5
            | Key::F6
            | Key::F7
            | Key::F8
            | Key::F9
            | Key::F10
            | Key::F11
            | Key::F12
    );
    let editing = matches!(
        key,
        Key::A
            | Key::C
            | Key::V
            | Key::X
            | Key::Y
            | Key::Z
            | Key::ArrowLeft
            | Key::ArrowRight
            | Key::Backspace
            | Key::Delete
            | Key::Home
            | Key::End
    );
    // Alt with an arrow is the research window's Back and Forward.
    function
        || (modifiers.alt && !modifiers.command)
        || ((modifiers.command || modifiers.alt) && !editing)
}

/// The dialog over the research window, drawn after it so that it lies on top.
pub(crate) fn over_lab(ctx: &egui::Context, m: &mut Model) {
    // The research window's frame does not refresh the model, so the scan is taken here.
    m.poll_scan();
    if m.pending_scan.is_some() {
        ctx.request_repaint_after(Duration::from_millis(16));
    }
    if !m.open_dialog {
        return;
    }
    let l = Lang(m.solution.prefs.pl);
    if dialog(ctx, m, l, true) == Some(Chosen::Opened) {
        m.solution.active = false;
        ctx.request_repaint();
    }
}
