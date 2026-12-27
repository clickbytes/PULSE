//! One check (CheckItem.css): a sign for its result, its name, its kind and a detail at the right.
use super::row_parts::{cut, ground, put, say, width_of, wrapped};
use super::sign::{sign, Sign};
use super::*;
use eframe::egui::{self, pos2, vec2, Rect, Response, Sense, Ui, WidgetInfo};

const LEFT: f32 = 8.0;
const STEP: f32 = 14.0;
const RIGHT: f32 = 12.0;
const GAP: f32 = 6.0;
const FOLD: f32 = 12.0;
const SIGN_BOX: f32 = 16.0;
const SIGN: f32 = 13.0;
const NAME: f32 = 13.0;
const KIND: f32 = 11.0;
const DETAIL: f32 = 12.0;

pub(in crate::solution) struct CheckItem<'a> {
    pub level: usize,
    pub open: Option<bool>,
    pub sign: Option<(Sign, Ink)>,
    pub name: &'a str,
    pub kind: &'a str,
    pub detail: &'a str,
    /// The accessible name: the name with its result and kind in words.
    pub label: &'a str,
    pub selected: bool,
    /// A check that leads somewhere is a button.
    pub acts: bool,
    /// Its details stand under it: show the whole name, on more lines if one does not hold it.
    pub wrap: bool,
}

pub(in crate::solution) fn check_item(ui: &mut Ui, item: &CheckItem<'_>) -> Response {
    let sense = if item.acts {
        Sense::click()
    } else {
        Sense::hover()
    };
    let width = ui.available_width();
    let line = tall(theme::with(|t| t.controls.check_row));
    let lead = LEFT + item.level as f32 * STEP + FOLD + GAP + SIGN_BOX + GAP;
    // The detail takes its share of the first line, as when the name is cut.
    let reserved = if item.detail.is_empty() {
        0.0
    } else {
        (width_of(ui, item.detail, font(DETAIL, false)) + GAP).min((width - lead - RIGHT) * 0.6)
    };
    // The kind stands between the name and the detail and takes its share too: without it a
    // cut name would leave the kind to push the detail off the line.
    let kind_room = if item.kind.is_empty() {
        0.0
    } else {
        let whole = width_of(ui, item.kind, font(KIND, false)) + GAP;
        whole.min((width - lead - RIGHT - reserved) * 0.5)
    };
    let room = width - lead - RIGHT - reserved - kind_room;
    let lines = (item.wrap && width_of(ui, item.name, font(NAME, false)) > room)
        .then(|| wrapped(ui, item.name, font(NAME, false), theme::TEXT_2(), room));
    let height = lines
        .as_ref()
        .map_or(line, |words| (words.size().y + 6.0).max(line));
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
    if item.acts {
        ground(ui, &response, rect, item.selected);
    }
    let y = rect.top() + line / 2.0;
    let mut x = rect.left() + LEFT + item.level as f32 * STEP;
    if let Some(open) = item.open {
        let at = Rect::from_center_size(pos2(x + FOLD / 2.0, y), vec2(FOLD, FOLD));
        crate::icons::paint(ui, crate::widgets::chevron_icon(open), at, theme::TEXT_3());
    }
    x += FOLD + GAP;
    if let Some((shape, ink)) = item.sign {
        let at = Rect::from_center_size(pos2(x + SIGN_BOX / 2.0, y), vec2(SIGN, SIGN));
        sign(ui, at, shape, ink.color());
    }
    x += SIGN_BOX + GAP;
    let right = rect.right() - RIGHT;
    let mut whole = true;
    let name = match lines {
        Some(words) => {
            // The first line of the words stands in the middle of the first row, as the sign.
            let first = words.rows.first().map_or(line, |row| row.rect().height());
            let top = ((line - first) / 2.0).floor().max(3.0);
            let at = Rect::from_min_size(pos2(x, rect.top() + top), words.size());
            ui.painter().galley(at.min, words, theme::TEXT_2());
            Rect::from_min_max(at.min, pos2(x + room, at.max.y))
        }
        None => {
            let name = cut(
                ui,
                item.name,
                font(NAME, false),
                theme::TEXT_2(),
                right - x - reserved - kind_room,
            );
            whole = !name.elided;
            put(ui, x, y, name)
        }
    };
    x = name.right() + GAP;
    if !item.kind.is_empty() {
        let mut job = egui::text::LayoutJob::single_section(
            item.kind.to_owned(),
            egui::TextFormat {
                font_id: font(KIND, false),
                italics: true,
                color: theme::TEXT_DISABLED(),
                ..Default::default()
            },
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width((right - x).max(0.0));
        let kind = ui.fonts_mut(|fonts| fonts.layout_job(job));
        whole &= !kind.elided;
        let at = put(ui, x, y, kind);
        say(ui, response.id.with("kind"), at, item.kind);
        x = at.right() + GAP;
    }
    if !item.detail.is_empty() {
        let width = (right - x).min(width_of(ui, item.detail, font(DETAIL, false)) + 0.5);
        let detail = cut(ui, item.detail, font(DETAIL, false), theme::TEXT_3(), width);
        whole &= !detail.elided && width > 8.0;
        let at = if width > 8.0 {
            put(ui, right - detail.size().x, y, detail)
        } else {
            Rect::from_min_size(pos2(right - 1.0, rect.top()), vec2(1.0, line))
        };
        say(ui, response.id.with("detail"), at, item.detail);
    }
    let role = if item.acts {
        egui::Role::Button
    } else {
        egui::Role::Label
    };
    response.widget_info(|| WidgetInfo::selected(role, ui.is_enabled(), item.selected, item.label));
    ring(ui, &response, 0);
    let response = if item.acts {
        crate::widgets::reveal_focus(response)
    } else {
        response
    };
    if whole {
        response
    } else {
        response.on_hover_text(format!("{}\n{}", item.label, item.detail))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn a_check_is_22_high_and_names_its_result_in_words() {
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(200.0, 60.0))
            .build_ui(|ui| {
                check_item(
                    ui,
                    &CheckItem {
                        level: 1,
                        open: None,
                        sign: Some((Sign::Above, Ink::Rose)),
                        name: "Fine grid against the limit",
                        kind: "rule",
                        detail: "point S013 over the limit: +0.34%",
                        label: "Fine grid (over the limit)",
                        selected: false,
                        acts: true,
                        wrap: false,
                    },
                );
            });
        h.run();
        let row = h.get_by_label("Fine grid (over the limit)");
        assert!((row.rect().height() - 22.0).abs() < 0.5);
        assert!(row.rect().right() <= 200.0);
        h.get_by_label("point S013 over the limit: +0.34%");
    }

    #[test]
    fn checks_take_their_height_from_the_theme_and_keep_apart() {
        for (theme, high) in [
            (crate::theme::Theme::default(), 22.0),
            (crate::theme::readable(), 28.0),
        ] {
            crate::theme::with_local(theme, || {
                let h = super::super::common::window(400.0, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for name in ["First check", "Second check"] {
                        let item = CheckItem {
                            level: 0,
                            open: Some(false),
                            sign: None,
                            name,
                            kind: "",
                            detail: "",
                            label: name,
                            selected: false,
                            acts: true,
                            wrap: false,
                        };
                        check_item(ui, &item);
                    }
                });
                let first = h.get_by_label("First check").rect();
                let second = h.get_by_label("Second check").rect();
                assert_eq!((first.height(), second.height()), (high, high));
                assert!(first.bottom() <= second.top());
            });
        }
    }
}
