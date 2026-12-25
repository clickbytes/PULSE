//! Columns of given widths (Columns.css). Where the shares would fall under their least width the
//! columns stand under each other.
use super::*;
use eframe::egui::{self, vec2, Align, Layout, Ui};

const LEAST: f32 = 160.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::solution) enum Width {
    Fixed(f32),
    Share(f32),
}

/// The width of every column, or nothing when they do not fit side by side.
fn split(widths: &[Width], gap: f32, total: f32) -> Option<Vec<f32>> {
    let gaps = gap * widths.len().saturating_sub(1) as f32;
    let fixed: f32 = widths
        .iter()
        .map(|width| match width {
            Width::Fixed(points) => *points,
            Width::Share(_) => 0.0,
        })
        .sum();
    let shares: f32 = widths
        .iter()
        .map(|width| match width {
            Width::Share(share) => *share,
            Width::Fixed(_) => 0.0,
        })
        .sum();
    let free = total - gaps - fixed;
    let each: Vec<f32> = widths
        .iter()
        .map(|width| match width {
            Width::Fixed(points) => *points,
            Width::Share(share) => free * share / shares,
        })
        .collect();
    let fits = widths.iter().zip(&each).all(|(width, got)| match width {
        Width::Fixed(_) => free >= 0.0,
        Width::Share(_) => *got >= LEAST,
    });
    fits.then_some(each)
}

pub(in crate::solution) fn columns(
    ui: &mut Ui,
    widths: &[Width],
    gap: f32,
    mut add: impl FnMut(&mut Ui, usize),
) {
    let Some(each) = split(widths, gap, ui.available_width()) else {
        for index in 0..widths.len() {
            if index > 0 {
                ui.add_space(gap);
            }
            ui.push_id(index, |ui| add(ui, index));
        }
        return;
    };
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (index, width) in each.into_iter().enumerate() {
            ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(width);
                ui.push_id(index, |ui| add(ui, index));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn side_by_side_when_there_is_room_and_under_each_other_when_not() {
        assert_eq!(
            split(&[Width::Fixed(100.0), Width::Share(1.0)], 10.0, 400.0),
            Some(vec![100.0, 290.0])
        );
        assert_eq!(
            split(&[Width::Share(1.0), Width::Share(1.0)], 10.0, 300.0),
            None
        );
        for (width, beside) in [(600.0, true), (220.0, false)] {
            let mut h = Harness::builder()
                .with_context_setup(crate::theme::apply)
                .with_size(egui::vec2(width, 200.0))
                .build_ui(|ui| {
                    let two = [Width::Share(1.0), Width::Share(1.0)];
                    columns(ui, &two, 10.0, |ui, index| {
                        ui.label(["left", "right"][index]);
                    });
                });
            h.run();
            let left = h.get_by_label("left").rect();
            let right = h.get_by_label("right").rect();
            assert_eq!(right.left() > left.right(), beside, "{width}");
        }
    }
}
