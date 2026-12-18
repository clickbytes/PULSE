//! The caller owns identity, labels and data. A page owns only its transient cursor.
use super::reveal_focus;
use eframe::egui::{self, Ui};

const PAGE_SIZE: usize = 40;

pub(crate) fn show_item(ui: &Ui, key: impl egui::AsIdSalt, rank: usize) {
    let id = ui.make_persistent_id(key);
    ui.data_mut(|d| d.insert_temp(id, rank / PAGE_SIZE));
}

#[derive(Clone, Copy)]
struct Anchor {
    frame: u64,
    cursor: egui::Id,
    rank: Option<usize>,
}

/// Recenter on a new selection, a changed view or return to this surface.
/// A user can still page away from an unchanged selection.
pub(crate) fn follow_selection(
    ui: &Ui,
    anchor: impl egui::AsIdSalt,
    key: impl egui::AsIdSalt,
    rank: Option<usize>,
) {
    let id = ui.make_persistent_id(anchor);
    let cursor = ui.make_persistent_id(key);
    let frame = ui.ctx().cumulative_frame_nr();
    ui.data_mut(|d| {
        let changed = d.get_temp::<Anchor>(id).is_none_or(|last| {
            last.cursor != cursor || last.rank != rank || frame.saturating_sub(last.frame) > 1
        });
        if let Some(rank) = rank.filter(|_| changed) {
            d.insert_temp(cursor, rank / PAGE_SIZE);
        }
        d.insert_temp(
            id,
            Anchor {
                frame,
                cursor,
                rank,
            },
        );
    });
}

pub(crate) fn page_with_labels(
    ui: &mut Ui,
    key: impl egui::AsIdSalt,
    len: usize,
    previous: &str,
    next: &str,
) -> std::ops::Range<usize> {
    let id = ui.make_persistent_id(key);
    if len <= PAGE_SIZE {
        ui.data_mut(|d| d.remove::<usize>(id));
        return 0..len;
    }
    let pages = len.div_ceil(PAGE_SIZE);
    let mut at = ui
        .data(|d| d.get_temp::<usize>(id))
        .unwrap_or_default()
        .min(pages - 1);
    ui.push_id(id, |ui| {
        ui.horizontal_wrapped(|ui| {
            let back = reveal_focus(ui.add_enabled(at > 0, egui::Button::new(previous)));
            ui.label(format!("{} / {pages}", at + 1));
            let forward = reveal_focus(ui.add_enabled(at + 1 < pages, egui::Button::new(next)));
            if back.clicked() {
                at -= 1;
                if at == 0 && back.has_focus() {
                    forward.request_focus();
                }
            } else if forward.clicked() {
                at += 1;
                if at + 1 == pages && forward.has_focus() {
                    back.request_focus();
                }
            }
        });
    });
    ui.data_mut(|d| d.insert_temp(id, at));
    let start = at * PAGE_SIZE;
    start..start.saturating_add(PAGE_SIZE).min(len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};
    #[test]
    fn keyboard_follows_boundary_and_independent_cursors_survive_manual_navigation() {
        let mut h = Harness::builder()
            .with_size(egui::vec2(520., 180.))
            .build_ui_state(
                |ui, len: &mut usize| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add_space(300.);
                        follow_selection(ui, "row anchor", "rows", Some(2));
                        let rows = page_with_labels(ui, "rows", *len, "Earlier", "Later");
                        let other = page_with_labels(ui, "other", 61, "Left", "Right");
                        ui.label(format!("{} / {}", rows.start, other.start));
                    });
                },
                65usize,
            );
        h.run();
        h.get_by_label("Later").focus();
        h.run();
        let node = h.get_by_label("Later");
        assert!(node.rect().bottom() <= 181.);
        h.key_press(egui::Key::Enter);
        h.run();
        h.get_by_label("40 / 0");
        assert!(h.get_by_label("Earlier").is_focused());
        h.key_press(egui::Key::Enter);
        h.run();
        h.get_by_label("0 / 0");
        assert!(h.get_by_label("Later").is_focused());
        h.key_press(egui::Key::Enter);
        h.run();
        *h.state_mut() = 4;
        h.run();
        *h.state_mut() = 60;
        h.run();
        h.get_by_label("0 / 0");
    }
}
