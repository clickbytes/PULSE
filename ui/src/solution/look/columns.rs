//! Columns of given widths (Columns.css): fixed, at most so wide, or a share of what the others
//! leave. Where a column would fall under its least width the columns stand under each other.
use eframe::egui::{vec2, Align, Layout, Ui};

const LEAST: f32 = 160.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::solution) enum Width {
    Share(f32),
    /// So many points, never more or less.
    Fixed(f32),
    /// So many points, or less where there is no room; the shares keep their least width.
    AtMost(f32),
}

/// The width of every column, or nothing when they do not fit side by side.
pub(super) fn split(widths: &[Width], gap: f32, total: f32) -> Option<Vec<f32>> {
    let gaps = gap * widths.len().saturating_sub(1) as f32;
    let (mut shares, mut count, mut fixed, mut caps) = (0.0, 0.0, 0.0, 0.0);
    for width in widths {
        match *width {
            Width::Share(share) => {
                shares += share;
                count += 1.0;
            }
            Width::Fixed(points) => fixed += points,
            Width::AtMost(points) => caps += points,
        }
    }
    let free = total - gaps - fixed;
    // The capped columns shrink by the same share, to leave every share its least width.
    let for_caps = (free - LEAST * count).max(0.0);
    let shrink = if caps > for_caps {
        for_caps / caps
    } else {
        1.0
    };
    let rest = free - caps * shrink;
    let each: Vec<f32> = widths
        .iter()
        .map(|width| match *width {
            Width::Share(share) => rest * share / shares,
            Width::Fixed(points) => points,
            Width::AtMost(points) => points * shrink,
        })
        .collect();
    let fits = widths.iter().zip(&each).all(|(width, got)| match *width {
        Width::Share(_) => *got >= LEAST,
        Width::Fixed(_) => free >= 0.0,
        Width::AtMost(points) => free >= 0.0 && *got >= points.min(LEAST),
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
    use eframe::egui;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn fixed_and_capped_columns_stand_beside_each_other_while_they_fit() {
        let page = [Width::AtMost(712.0), Width::Fixed(280.0)];
        assert_eq!(split(&page, 48.0, 1400.0), Some(vec![712.0, 280.0]));
        assert_eq!(split(&page, 48.0, 800.0), Some(vec![472.0, 280.0]));
        assert_eq!(split(&page, 48.0, 488.0), Some(vec![160.0, 280.0]));
        assert_eq!(split(&page, 48.0, 487.0), None);
        let mixed = [Width::Fixed(72.0), Width::AtMost(300.0), Width::Share(1.0)];
        assert_eq!(split(&mixed, 0.0, 1000.0), Some(vec![72.0, 300.0, 628.0]));
        // The share keeps its least width; the capped column gives way.
        assert_eq!(split(&mixed, 0.0, 452.0), Some(vec![72.0, 220.0, 160.0]));
        assert_eq!(split(&mixed, 0.0, 300.0), None);
        assert_eq!(split(&[Width::Fixed(72.0)], 0.0, 71.0), None);
    }

    #[test]
    fn side_by_side_when_there_is_room_and_under_each_other_when_not() {
        assert_eq!(
            split(&[Width::Share(1.0), Width::Share(2.0)], 10.0, 610.0),
            Some(vec![200.0, 400.0])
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
