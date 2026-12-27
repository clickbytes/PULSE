//! Key bindings the window owns.
use super::*;

impl PulseApp {
    /// Key bindings of `pulse::command::CATALOG` that the window owns.
    pub(crate) fn handle_keys(&mut self, ctx: &egui::Context, out: &mut Vec<Command>) {
        let record_focus = self.last_dock_focus.record.clone();
        let repo_face = self.repo_frame.on;
        let m = &mut self.model;
        // While the project dialog is over an open repository, the keys of the panels behind it
        // are not acted on (REVIEW-SHELL1 SH1-5); F1, Ctrl+O and Esc still work.
        let over = m.open_dialog && m.session.is_some();
        // The open suggestions list takes the arrows and Enter before anything else.
        suggest::keys(ctx, m);
        ctx.input_mut(|i| {
            if over {
                return;
            }
            if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Num0) {
                out.push(Command::ResetLayout);
            }
            if i.consume_key(Modifiers::COMMAND, Key::K) {
                m.suggest_filter_before
                    .get_or_insert_with(|| m.ui.filter.text.clone());
                m.focus_filter = true;
            }
            if i.consume_key(Modifiers::COMMAND, Key::R) {
                m.picker_open = true;
                m.focus_rev = true;
            }
            if i.consume_key(Modifiers::COMMAND, Key::S) {
                out.push(Command::Capture);
            }
            // Only over the docked panels: on the start card there is nothing to close or toggle,
            // and a held request would fire after the next open (REVIEW-SHELL2 SH2-3). Requests
            // are a queue now, so each held Ctrl+W would close one more tab.
            if m.session.is_some() && i.consume_key(Modifiers::COMMAND, Key::W) {
                m.request(PanelAction::CloseFocused);
            }
            if m.session.is_some() && i.consume_key(Modifiers::COMMAND, Key::B) {
                m.request(PanelAction::ToggleRegion(Region::Left));
            }
            if m.session.is_some() && i.consume_key(Modifiers::COMMAND, Key::J) {
                m.request(PanelAction::ToggleRegion(Region::Bottom));
            }
            if i.consume_key(Modifiers::NONE, Key::F5) {
                m.request(PanelAction::Refresh);
            }
        });
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::F1) {
                m.help_open = !m.help_open;
            }
            if i.consume_key(Modifiers::COMMAND, Key::O) {
                m.open_dialog = true;
                m.focus_open = true;
                m.rescan_projects();
            }
        });
        // The DevTool (debug builds only): F12 opens or closes its window, F11 swaps A and B.
        // In the repository face F12 is "Open selected", so the window takes Ctrl+F12 there.
        if crate::devtool::enabled() {
            let devtool_key = if repo_face {
                Modifiers::COMMAND
            } else {
                Modifiers::NONE
            };
            let (window, swap) = ctx.input_mut(|i| {
                (
                    i.consume_key(devtool_key, Key::F12),
                    i.consume_key(Modifiers::NONE, Key::F11),
                )
            });
            if window {
                m.devtool.open = !m.devtool.open;
            }
            if swap {
                m.devtool.swap_ab();
            }
        }
        let overlay_was_open = m.open_dialog || m.picker_open || m.help_open || m.search_open;
        let text_field_has_focus = ctx.text_edit_focused();
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            m.picker_open = false;
            m.help_open = false;
            m.open_dialog = false;
            m.search_open = false;
            if !overlay_was_open && !text_field_has_focus && m.focus == Tab::Relations {
                if let Some(id) = m.graph_return.clone() {
                    m.request(PanelAction::FocusRecord(id));
                }
            }
            crate::suggest::restore_filter(m, out);
            ctx.memory_mut(|mem| {
                if let Some(id) = mem.focused() {
                    mem.surrender_focus(id);
                }
            });
        }
        // The project dialog (docs/SHELL.md) takes the arrows and Enter, also while its filter
        // field has focus; the panels behind it get no keys.
        if m.session.is_none() || m.open_dialog {
            project_list_keys(ctx, m);
            return;
        }
        // The dialogs of the new face keep Tab and Enter for themselves; no panel key acts behind
        // them.
        if repo_face && (m.search_open || m.picker_open) {
            return;
        }
        // Only a text field keeps the keys. Another focused widget (egui moves focus on Tab and
        // the arrows) is dropped: panel focus is ours, see `Model::focus`.
        if ctx.text_edit_focused() {
            return;
        }
        let shift_enter = ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Enter));
        if shift_enter
            && !m.open_dialog
            && !m.picker_open
            && !m.help_open
            && matches!(m.focus, Tab::Queue | Tab::Inspector)
            && record_focus.is_none()
        {
            if let Some(id) = m.ui.selected.clone() {
                m.request(PanelAction::OpenRecord(id));
            }
        }
        ctx.memory_mut(|mem| {
            if let Some(id) = mem.focused() {
                mem.surrender_focus(id);
            }
        });
        if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Questionmark)) {
            m.help_open = !m.help_open;
        }
        let focus = m.focus;
        let panel_overlay_open = m.open_dialog || m.picker_open || m.help_open;
        let mut cycle: i32 = 0;
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::SHIFT, Key::Tab) {
                cycle = -1;
            } else if i.consume_key(Modifiers::NONE, Key::Tab) {
                cycle = 1;
            }
            let next = i.consume_key(Modifiers::NONE, Key::J)
                || i.consume_key(Modifiers::NONE, Key::ArrowDown);
            let prev = i.consume_key(Modifiers::NONE, Key::K)
                || i.consume_key(Modifiers::NONE, Key::ArrowUp);
            let home = i.consume_key(Modifiers::NONE, Key::Home);
            let end = i.consume_key(Modifiers::NONE, Key::End);
            let enter = i.consume_key(Modifiers::NONE, Key::Enter);
            match focus {
                Tab::Queue => {
                    let rows: Vec<String> = match m.queue_view() {
                        Some(Ok(q)) => q.rows.iter().map(|r| r.id.clone()).collect(),
                        _ => vec![],
                    };
                    if next {
                        out.push(Command::SelectNext);
                    }
                    if prev {
                        out.push(Command::SelectPrev);
                    }
                    if home {
                        out.extend(rows.first().cloned().map(Command::Select));
                    }
                    if end {
                        out.extend(rows.last().cloned().map(Command::Select));
                    }
                }
                Tab::Evidence => {
                    if next {
                        m.move_ev_cursor(EvStep::Next);
                    }
                    if prev {
                        m.move_ev_cursor(EvStep::Prev);
                    }
                    if home {
                        m.move_ev_cursor(EvStep::Home);
                    }
                    if end {
                        m.move_ev_cursor(EvStep::End);
                    }
                    if enter && !panel_overlay_open {
                        let ids = m.support_ids();
                        if let Some(id) = m.ev_cursor.and_then(|c| ids.get(c)) {
                            out.push(Command::Select(id.clone()));
                        }
                    }
                }
                Tab::Inspector => {
                    // Enter on a loaded record document opens its exact Relations target. This is
                    // intentionally unavailable from the selection preview, which has buttons.
                    if enter && !panel_overlay_open {
                        if let Some(id) = record_focus.as_deref() {
                            let present = matches!(m.records.get(id), Some((r, Ok(i))) if r == &m.ui.revision && i.id == id && i.presence == pulse::view::Presence::Present);
                            if present {
                                m.request(PanelAction::ShowRelations(id.to_owned()));
                            }
                        }
                    }
                }
                Tab::Explorer | Tab::History | Tab::Relations => {}
            }
            if i.consume_key(Modifiers::NONE, Key::A) {
                out.push(Command::ToggleAuthorFilter);
            }
            if i.consume_key(Modifiers::NONE, Key::E) {
                out.push(Command::ToggleReadyFilter);
            }
        });
        if cycle != 0 {
            let at = PANEL_ORDER.iter().position(|t| *t == focus).unwrap_or(0) as i32;
            let to = (at + cycle).rem_euclid(PANEL_ORDER.len() as i32) as usize;
            self.focus_tab(PANEL_ORDER[to]);
        }
    }
}

/// The arrows, Enter and Delete of the project list, also over the research window.
pub(crate) fn project_list_keys(ctx: &egui::Context, m: &mut Model) {
    // Enter belongs to a focused button (REVIEW-SHELL1 SH1-3); the dialog takes it only
    // from its two text fields or when nothing has focus.
    let other_focus = ctx.memory(|mem| mem.focused().is_some())
        && !m.path_field_focused
        && !m.filter_field_focused;
    let typing = m.path_field_focused || m.filter_field_focused;
    let (down, up, enter, delete) = ctx.input_mut(|i| {
        (
            i.consume_key(Modifiers::NONE, Key::ArrowDown),
            i.consume_key(Modifiers::NONE, Key::ArrowUp),
            !other_focus && i.consume_key(Modifiers::NONE, Key::Enter),
            !typing && !other_focus && i.consume_key(Modifiers::NONE, Key::Delete),
        )
    });
    // Delete removes the selected pinned project from the list (SH1-2).
    if delete {
        let pinned = m
            .visible_projects()
            .get(m.project_sel)
            .filter(|e| {
                matches!(
                    e.origin,
                    pulse::projects::Origin::Pinned | pulse::projects::Origin::Both(_)
                )
            })
            .map(|e| e.path.clone());
        if let Some(p) = pinned {
            m.remove_project(&p);
        }
    }
    let n = m.visible_projects().len();
    m.project_scroll |= down || up;
    // An arrow moves from the path field to the list.
    if (down || up) && m.path_field_focused {
        m.path_field_focused = false;
        ctx.memory_mut(|mem| {
            if let Some(id) = mem.focused() {
                mem.surrender_focus(id);
            }
        });
    }
    if down && n > 0 {
        m.project_sel = (m.project_sel + 1).min(n - 1);
    }
    if up {
        m.project_sel = m.project_sel.saturating_sub(1);
    }
    if enter && m.path_field_focused && !m.open_text.trim().is_empty() {
        let t = m.open_text.clone();
        m.open_repo(&t);
    } else if enter {
        m.open_selected_project();
    }
}
