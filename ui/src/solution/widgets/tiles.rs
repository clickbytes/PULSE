//! Uniform-width cells in reading order. Never give the final button the remainder of a line.
use super::*;

pub(in crate::solution) fn tiles(
    ui: &mut Ui,
    count: usize,
    minimum: f32,
    mut cell: impl FnMut(&mut Ui, usize),
) {
    if count == 0 {
        return;
    }
    let gap = ui.spacing().item_spacing.x;
    let columns = (((ui.available_width() + gap) / (minimum + gap)).floor() as usize).clamp(1, 8);
    for first in (0..count).step_by(columns) {
        ui.push_id(first, |ui| {
            ui.columns(columns, |cells| {
                for (offset, slot) in cells.iter_mut().take(count - first).enumerate() {
                    slot.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                        cell(ui, first + offset)
                    });
                }
            });
        });
    }
}
