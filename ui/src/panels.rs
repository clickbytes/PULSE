//! The panels: pure drawing of `pulse::view` answers. Clicks and keys become `Command`s in `out`.
use crate::icons::Icon;
use crate::theme::{ACCENT_TEXT, AMBER, GREEN, LINE, RAISED, ROSE, TEXT_2, TEXT_3};
use crate::Model;
use eframe::egui::{
    self, Color32, CornerRadius, Frame, Label, Margin, RichText, Sense, Stroke, TextEdit,
};
use egui_extras::{Column, TableBuilder};
use pulse::command::Command;
use pulse::view::{QueueRow, RevKind, RevSpec};

pub(crate) use crate::inspector::{evidence, history, inspector, record_inspector};

pub(crate) fn problems_text(n: usize) -> String {
    if n == 1 {
        "1 file could not be read".to_string()
    } else {
        format!("{n} files could not be read")
    }
}

pub(crate) fn kind_word(kind: &str) -> String {
    match kind {
        "questions" => "question",
        "tasks" => "task",
        "decisions" => "decision",
        "claims" => "claim",
        "sources" => "source",
        "iterations" => "iteration",
        other => other,
    }
    .to_string()
}

pub(crate) fn status_color(status: &str) -> Color32 {
    crate::theme::status_color(status)
}

/// A pill with the status as text (never colour alone). As in the prototype: a dark tint of the
/// colour with pale text, no outline when filled; an outline only for neutral labels.
pub(crate) fn pill(ui: &mut egui::Ui, text: &str, color: Color32, filled: bool) {
    // Painted at a fixed 18 px height, so it never stretches with the row it sits in, and
    // centred on the row's cross axis by the layout.
    let text_color = if filled { lighten(color) } else { color };
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        crate::fonts::font(crate::fonts::Role::Pill),
        text_color,
    );
    let size = egui::vec2(galley.size().x + 16.0, 18.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    if filled {
        p.rect_filled(
            rect,
            CornerRadius::same(crate::theme::radius::PILL()),
            color.gamma_multiply(0.2),
        );
    } else {
        p.rect_stroke(
            rect,
            CornerRadius::same(crate::theme::radius::PILL()),
            Stroke::new(1.0, color.gamma_multiply(0.6)),
            egui::StrokeKind::Inside,
        );
    }
    p.galley(rect.center() - galley.size() / 2.0, galley, text_color);
    let t = text.to_owned();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, t.clone()));
}

/// A paler version of a colour, for text on its own tint.
pub(crate) fn lighten(c: Color32) -> Color32 {
    let l = |v: u8| ((v as u16 * 2 + 255) / 3) as u8;
    Color32::from_rgb(l(c.r()), l(c.g()), l(c.b()))
}

pub(crate) fn status_pill(ui: &mut egui::Ui, status: &str) {
    pill(ui, status, status_color(status), true);
}

pub(crate) fn kind_color(kind: &str) -> Color32 {
    crate::graph::kind_color(kind)
}

pub(crate) fn mono(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).monospace()
}

pub(crate) fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(TEXT_3())
}

pub(crate) fn card() -> Frame {
    Frame::new()
        .fill(RAISED())
        .stroke(Stroke::new(1.0, LINE()))
        .corner_radius(CornerRadius::same(crate::theme::radius::CARD()))
        .inner_margin(Margin::same(crate::theme::space::M() as i8))
}

pub(crate) fn looks_like_id(t: &str) -> bool {
    let Some((a, b)) = t.split_once('-') else {
        return false;
    };
    !a.is_empty()
        && a.chars().all(|c| c.is_ascii_alphabetic())
        && !b.is_empty()
        && b.chars().all(|c| c.is_ascii_digit())
}

/// The width a ghost button with `text` takes: icon, spacing, padding and the text.
fn button_width(ui: &egui::Ui, text: &str) -> f32 {
    let font = egui::FontId::proportional(crate::theme::size::BODY());
    let w = ui
        .painter()
        .layout_no_wrap(text.to_string(), font, TEXT_3())
        .size()
        .x;
    w + 14.0 + ui.spacing().icon_spacing + 2.0 * ui.spacing().button_padding.x
}

/// `text` cut to at most `max_w` points wide, with an ellipsis at the end when it was cut.
pub(crate) fn fit_text(ui: &egui::Ui, text: &str, font: &egui::FontId, max_w: f32) -> String {
    let width = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_string(), font.clone(), TEXT_3())
            .size()
            .x
    };
    if width(text) <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let cut: String = chars[..mid].iter().collect::<String>() + "\u{2026}";
        if width(&cut) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    chars[..lo].iter().collect::<String>() + "\u{2026}"
}

/// A ghost button: no frame until hovered, an icon before the text.
fn ghost_button(ui: &mut egui::Ui, icon: Icon, text: &str) -> egui::Response {
    let label = RichText::new(text)
        .size(crate::theme::size::BODY())
        .color(crate::theme::TEXT());
    icon_button(ui, icon, label)
}

/// A frameless-until-hovered button with a 14 px icon before `label`.
fn icon_button(ui: &mut egui::Ui, icon: Icon, label: RichText) -> egui::Response {
    let img = crate::icons::image(icon, TEXT_3()).fit_to_exact_size(egui::vec2(14.0, 14.0));
    let b = egui::Button::image_and_text(img, label);
    ui.add(b.frame_when_inactive(false))
}

pub fn top_bar(ui: &mut egui::Ui, m: &mut Model, out: &mut Vec<Command>) {
    egui::Panel::top("topbar")
        .exact_size(42.0)
        .frame(
            Frame::new()
                .fill(crate::theme::CHROME())
                .inner_margin(Margin::symmetric(crate::theme::size::PAD() as i8, 6))
                .stroke(Stroke::new(1.0, LINE())),
        )
        .show(ui, |ui| {
            let full = ui.max_rect();
            let centered = egui::Layout::left_to_right(egui::Align::Center);
            // Right cluster: the chips, from the right edge.
            let right = ui
                .scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(full)
                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                    |ui| {
                        // A failed count is shown as an error, never as 0.
                        let (base, count_error) = match m.base.as_ref().map(|(_, v)| v) {
                            Some(Ok(b)) => (
                                b.rows
                                    .iter()
                                    .filter(|r| r.needs_author())
                                    .count()
                                    .to_string(),
                                None,
                            ),
                            Some(Err(e)) => ("?".to_string(), Some(e.clone())),
                            None => ("?".to_string(), None),
                        };
                        // Laid out right to left: Ready first, then Needs author. The state is
                        // in the fill; the accessible name keeps the "(on)" / "(off)" words.
                        let r = m.ui.filter.only_ready;
                        let state = if r { "on" } else { "off" };
                        if filter_chip(ui, "Ready".into(), format!("Ready ({state})"), r, GREEN())
                            .clicked()
                        {
                            out.push(Command::ToggleReadyFilter);
                        }
                        let a = m.ui.filter.only_author;
                        let state = if a { "on" } else { "off" };
                        let author = format!("Needs author \u{b7} {base}");
                        let name = format!("{author} ({state})");
                        if filter_chip(ui, author, name, a, AMBER()).clicked() {
                            out.push(Command::ToggleAuthorFilter);
                        }
                        if let Some(e) = count_error {
                            ui.label(RichText::new("Error: count unavailable").color(ROSE()))
                                .on_hover_text(e);
                        }
                    },
                )
                .response
                .rect;

            // Left cluster: what room the chips leave.
            let left_room = egui::Rect::from_min_max(
                full.min,
                egui::pos2((right.left() - 12.0).max(full.left() + 120.0), full.max.y),
            );
            // Left cluster.
            let left = ui
                .scope_builder(
                    egui::UiBuilder::new().max_rect(left_room).layout(centered),
                    |ui| {
                        logo(ui);
                        ui.label(
                            RichText::new("PULSE")
                                .font(crate::fonts::font(crate::fonts::Role::Logo))
                                .extra_letter_spacing(crate::theme::with(|t| {
                                    t.fonts.logo.letter_spacing
                                }))
                                .color(ACCENT_TEXT()),
                        );
                        ui.add_space(4.0);
                        let (dr, _) = ui.allocate_exact_size(egui::vec2(1.0, 20.0), Sense::hover());
                        ui.painter().rect_filled(dr, 0.0, LINE());
                        ui.add_space(4.0);
                        m.solution.records_back_button(ui);
                        let rev_text = if m.session.is_some() {
                            format!("{} \u{b7} {}", m.revision_label(), m.short_commit())
                        } else {
                            "no repository".to_string()
                        };
                        // The long labels give way first (REVIEW-SHELL3 SH3-4): the folder name is
                        // cut to what is left after the two buttons, the revision to what is left
                        // after the name, so the buttons and the chips on the right stay in view.
                        let body = crate::fonts::font(crate::fonts::Role::Body);
                        let avail = ui.available_width();
                        let open_w = button_width(ui, "Open\u{2026}");
                        let rev_w = button_width(ui, &rev_text).min((avail - open_w) * 0.5);
                        let gaps = ui.spacing().item_spacing.x * 3.0 + 8.0;
                        if let Some(name) = m.repo.as_ref().and_then(|p| p.file_name()) {
                            let name = name.to_string_lossy();
                            let room = (avail - open_w - rev_w - gaps).max(24.0);
                            let shown = fit_text(ui, &name, &body, room);
                            let l = ui.label(
                                RichText::new(&shown)
                                    .font(body.clone())
                                    .color(crate::theme::TEXT()),
                            );
                            if shown != *name {
                                l.on_hover_text(name.as_ref());
                            }
                        }
                        ui.add_space(8.0);
                        if ghost_button(ui, Icon::Open, "Open\u{2026}").clicked() {
                            m.open_dialog = !m.open_dialog;
                            m.focus_open = m.open_dialog;
                            if m.open_dialog {
                                m.rescan_projects();
                            }
                        }
                        let rev_room =
                            (ui.available_width() - button_width(ui, "") - 4.0).max(24.0);
                        let shown = fit_text(ui, &rev_text, &body, rev_room);
                        let rev_button = ghost_button(ui, Icon::Head, &shown);
                        let rev_button = if shown != rev_text {
                            rev_button.on_hover_text(&rev_text)
                        } else {
                            rev_button
                        };
                        if rev_button.clicked() {
                            m.picker_open = !m.picker_open;
                            m.focus_rev = m.picker_open;
                        }
                    },
                )
                .response
                .rect;

            // The filter: centred in the bar; in a narrow window it moves into the gap between the
            // clusters and shrinks, so it never covers a button.
            let (lo, hi) = (left.right() + 12.0, right.left() - 12.0);
            let w = (hi - lo).clamp(0.0, 520.0);
            let cx = full.center().x.min(hi - w / 2.0).max(lo + w / 2.0);
            let hint = if w < 320.0 {
                "Ctrl+K"
            } else {
                "Search records or run a command (Ctrl+K)"
            };
            let field = egui::Rect::from_center_size(
                egui::pos2(cx, full.center().y),
                egui::vec2(w, crate::theme::size::FIELD_HEIGHT()),
            );
            ui.painter().rect(
                field,
                CornerRadius::same(crate::theme::radius::WIDGET()),
                crate::theme::RAISED(),
                Stroke::new(1.0, crate::theme::LINE_STRONG()),
                egui::StrokeKind::Inside,
            );
            crate::icons::paint(
                ui,
                Icon::Search,
                egui::Rect::from_center_size(
                    egui::pos2(field.left() + 16.0, field.center().y),
                    egui::vec2(14.0, 14.0),
                ),
                TEXT_3(),
            );
            let filter = ui
                .scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(field)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    |ui| {
                        // The bar paints the field's box; the editor itself is transparent.
                        let wv = &mut ui.visuals_mut().widgets;
                        for v in [
                            &mut wv.inactive,
                            &mut wv.hovered,
                            &mut wv.active,
                            &mut wv.open,
                        ] {
                            v.bg_fill = Color32::TRANSPARENT;
                            v.weak_bg_fill = Color32::TRANSPARENT;
                            v.bg_stroke = Stroke::NONE;
                        }
                        ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
                        ui.visuals_mut().selection.stroke = Stroke::NONE;
                        ui.add(
                            TextEdit::singleline(&mut m.filter_text)
                                .hint_text(hint)
                                .desired_width(w)
                                .margin(Margin {
                                    left: 30,
                                    right: 10,
                                    top: 3,
                                    bottom: 3,
                                }),
                        )
                    },
                )
                .inner;
            crate::suggest::show(ui.ctx(), m, &filter, field, out);
            if std::mem::take(&mut m.focus_filter) {
                focus_and_select_all(ui.ctx(), &filter, &m.filter_text);
            }
            if filter.changed() {
                out.push(Command::SetFilterText(m.filter_text.clone()));
            }
            if filter.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(t) = enter_filter(m, out) {
                    m.status = format!("not an identifier: {t}");
                    m.status_is_error = false;
                }
            }
        });
}

/// Enter in the filter box: an identifier is selected. Other text only filters; it is returned, so
/// that the caller can say why Enter did not select anything.
pub(crate) fn enter_filter(m: &mut Model, out: &mut Vec<Command>) -> Option<String> {
    let t = m.filter_text.trim();
    if looks_like_id(t) {
        // Rule: the record is selected. If it is among the rows the filter shows, the filter
        // text stays (it narrowed the queue to it). If it is not in the queue (a claim, say),
        // the text is cleared, so the queue does not show "0 shown" next to a found record.
        let id = t.to_uppercase();
        let in_rows = matches!(m.queue_view(),
            Some(Ok(q)) if q.rows.iter().any(|r| r.id == id));
        out.push(Command::Select(id));
        if !in_rows {
            out.push(Command::SetFilterText(String::new()));
        }
        return None;
    }
    (!t.is_empty()).then(|| t.to_string())
}

/// Focuses a text field with its whole text selected, so typing replaces it.
pub(crate) fn focus_and_select_all(ctx: &egui::Context, r: &egui::Response, text: &str) {
    use egui::text::{CCursor, CCursorRange};
    r.request_focus();
    if let Some(mut st) = egui::text_edit::TextEditState::load(ctx, r.id) {
        let n = text.chars().count();
        st.cursor
            .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(n))));
        st.store(ctx, r.id);
    }
}

/// A filter chip: on is a tinted fill in its colour, off is an outline only. `text` is what is
/// shown; `name` is the accessible name (it carries the state in words).
fn filter_chip(
    ui: &mut egui::Ui,
    text: String,
    name: String,
    on: bool,
    color: Color32,
) -> egui::Response {
    let resp = ui.add(chip(text, on, color));
    resp.widget_info(move || egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
    resp
}

pub(crate) fn chip(text: String, on: bool, color: Color32) -> egui::Button<'static> {
    let (fg, fill, stroke) = if on {
        (
            lighten(color),
            color.gamma_multiply(0.28),
            color.gamma_multiply(0.6),
        )
    } else {
        // Outline only: no fill, a stroke a shade brighter than the field's own.
        (
            TEXT_3(),
            Color32::TRANSPARENT,
            TEXT_3().gamma_multiply(0.55),
        )
    };
    egui::Button::new(
        RichText::new(text)
            .size(crate::theme::size::SMALL())
            .color(fg),
    )
    .fill(fill)
    .stroke(Stroke::new(1.0, stroke))
    .corner_radius(CornerRadius::same(crate::theme::radius::PILL()))
}

/// Revision picker: HEAD, the tags, and a field for any typed revision. Enter applies it.
pub fn revision_picker(ctx: &egui::Context, m: &mut Model, out: &mut Vec<Command>) {
    if !m.picker_open {
        return;
    }
    egui::Area::new(egui::Id::unique("revision-picker"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(150.0, 44.0))
        .show(ctx, |ui| {
            Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_min_width(260.0);
                ui.label(muted("Revision"));
                if let Some(e) = &m.revisions_error {
                    ui.label(
                        RichText::new(format!("Error: cannot list revisions: {e}")).color(ROSE()),
                    );
                }
                let revs = m.revisions.clone();
                for r in &revs {
                    let text = match r.kind {
                        RevKind::Head => "HEAD".to_string(),
                        RevKind::Tag => r.label.clone(),
                    };
                    let line = format!("{text}  {}", &r.commit[..7.min(r.commit.len())]);
                    let spec = match r.kind {
                        RevKind::Head => RevSpec::Head,
                        RevKind::Tag => RevSpec::Commit(r.label.clone()),
                    };
                    if ui
                        .selectable_label(m.ui.revision == spec, text)
                        .on_hover_text(line)
                        .clicked()
                    {
                        out.push(Command::SetRevision(spec));
                        m.picker_open = false;
                    }
                }
                ui.separator();
                let edit = ui.add(
                    TextEdit::singleline(&mut m.rev_text)
                        .hint_text("typed revision, e.g. 9444f6d^")
                        .desired_width(240.0),
                );
                if std::mem::take(&mut m.focus_rev) {
                    focus_and_select_all(ui.ctx(), &edit, &m.rev_text);
                }
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let t = m.rev_text.trim().to_string();
                    if !t.is_empty() {
                        out.push(Command::SetRevision(RevSpec::Commit(t)));
                        m.picker_open = false;
                    }
                }
            });
        });
}

pub fn status_bar(ui: &mut egui::Ui, m: &Model, focused: &crate::TabId) {
    // A 24 px footer on the chrome colour with a hairline on top; text in TEXT_2.
    let pale = crate::theme::TEXT_2();
    egui::Panel::bottom("statusbar")
        .exact_size(24.0)
        .frame(
            Frame::new()
                .fill(crate::theme::CHROME())
                .inner_margin(Margin::symmetric(11, 3)),
        )
        .show(ui, |ui| {
            let bar = ui.max_rect().expand2(egui::vec2(11.0, 3.0));
            ui.painter().hline(
                bar.x_range(),
                bar.top(),
                Stroke::new(1.0, crate::theme::LINE()),
            );
            ui.horizontal_centered(|ui| {
                if let Some(p) = &m.repo {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(13.0, 13.0), Sense::hover());
                    crate::icons::paint(ui, Icon::Head, rect, pale);
                    let c = m.short_commit();
                    let rev = if c.is_empty() {
                        m.revision_label()
                    } else {
                        format!("{} {c}", m.revision_label())
                    };
                    ui.add(
                        Label::new(
                            RichText::new(format!("{} / {rev}", folder_name(p)))
                                .size(crate::theme::size::SMALL())
                                .color(pale),
                        )
                        .selectable(false),
                    )
                    .on_hover_text(p.display().to_string());
                }
                // "viewing <commit>" after a switch to HEAD says nothing the bar does not show,
                // so it is left out; errors keep their rose colour and their "Error:" word.
                let at_head = m.ui.revision == RevSpec::Head;
                let said = m.status.as_str();
                let quiet = at_head && !m.status_is_error && said.starts_with("viewing ");
                if !said.is_empty() && !quiet {
                    let text = if m.status_is_error {
                        RichText::new(format!("Error: {said}")).color(crate::theme::ROSE())
                    } else {
                        RichText::new(said).color(pale)
                    };
                    ui.label(text.size(crate::theme::size::SMALL()));
                }
                if let Some(n) = m.head_note() {
                    ui.label(
                        RichText::new(n)
                            .size(crate::theme::size::SMALL())
                            .color(pale),
                    );
                }
                let focus_label = match focused.record.as_deref() {
                    Some(id) => format!("Document · {id}"),
                    None if focused.kind == crate::Tab::Relations => m
                        .graph_id()
                        .map_or_else(|| "Relations".to_string(), |id| format!("Relations · {id}")),
                    None => focused.kind.title().to_string(),
                };
                if m.repo.is_some() {
                    let hint = format!("{focus_label} · Tab / Shift+Tab");
                    let font = crate::fonts::font(crate::fonts::Role::Small);
                    let hint_width = ui
                        .painter()
                        .layout_no_wrap(hint.clone(), font.clone(), crate::theme::ACCENT_TEXT())
                        .size()
                        .x;
                    let gap = crate::theme::space::S();
                    if ui.available_width() >= hint_width + gap {
                        ui.add_space(gap);
                        ui.label(
                            RichText::new(hint)
                                .font(font)
                                .color(crate::theme::ACCENT_TEXT()),
                        );
                    }
                }
            });
        });
}

/// Paints a table cell's row slice: an optional fill and a 1 px hairline under it. The slice is
/// widened by half the item spacing, so the cells of a row join without seams.
fn cell_fill(ui: &egui::Ui, fill: Option<Color32>, hairline: bool) {
    let sp = ui.spacing().item_spacing.x;
    let rect = ui.max_rect().expand2(egui::vec2(sp, 0.0));
    let p = ui
        .painter()
        .with_clip_rect(ui.clip_rect().expand2(egui::vec2(sp * 2.0, 0.0)));
    if let Some(f) = fill {
        p.rect_filled(rect, 0.0, f);
    }
    if hairline {
        p.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, LINE()),
        );
    }
}

/// The ID and STATUS columns, as wide as their longest content, so TITLE gets the rest.
/// The kind icon before a queue id and the gap after it.
const QUEUE_ICON: f32 = 16.0;
const QUEUE_ICON_SPAN: f32 = QUEUE_ICON + 6.0;

fn column_widths(ui: &egui::Ui, rows: &[QueueRow]) -> (f32, f32) {
    let width = |text: &str, font: egui::FontId| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font, TEXT_3())
            .size()
            .x
    };
    let caption = |t: &str| width(t, crate::fonts::font(crate::fonts::Role::Caption)) + 4.0;
    let pad = crate::theme::size::PAD();
    let id = rows
        .iter()
        .map(|r| width(&r.id, crate::widgets::id_font()))
        .fold(caption("ID") + QUEUE_ICON_SPAN, f32::max);
    // 16 px is the pill's own padding; each value chip adds its text, 14 px of padding and a gap.
    let gap = ui.spacing().item_spacing.x;
    let status = rows
        .iter()
        .map(|r| {
            width(&r.status, crate::fonts::font(crate::fonts::Role::Pill))
                + 16.0
                + other_needs(r)
                    .map(|n| width(n, crate::fonts::font(crate::fonts::Role::Pill)) + 14.0 + gap)
                    .sum::<f32>()
        })
        .fold(caption("STATUS"), f32::max);
    (
        (pad + QUEUE_ICON_SPAN + id + 8.0).ceil(),
        (status + 8.0).ceil(),
    )
}

/// What a record needs besides the author: shown as value chips after the status pill. The author
/// rows are already grouped under NEEDS YOU.
fn other_needs(r: &QueueRow) -> impl Iterator<Item = &str> {
    r.needs
        .iter()
        .map(String::as_str)
        .filter(|n| !n.eq_ignore_ascii_case("author"))
}

enum Item<'a> {
    Head(String),
    Row(&'a QueueRow),
}

/// Remembers, for the next frame, that the pointer chose a Queue row.
fn remember_pointer_row(response: &egui::Response, key: egui::Id, id: String) {
    response.ctx.data_mut(|d| d.insert_temp(key, id));
}

pub fn queue(
    ui: &mut egui::Ui,
    m: &Model,
    out: &mut Vec<Command>,
    acts: &mut Vec<crate::PanelAction>,
) {
    let loading = m.loading_queue();
    if let Some(t) = &loading {
        ui.label(muted(t));
    }
    let q = match m.queue_view() {
        None => {
            if loading.is_none() {
                ui.label(muted("No repository opened."));
            }
            return;
        }
        Some(Err(e)) => {
            ui.label(RichText::new(format!("Error: cannot read repository: {e}")).color(ROSE()));
            return;
        }
        Some(Ok(q)) => q,
    };
    if loading.is_some() {
        ui.disable();
    }
    let shown = format!("{} shown of {}", q.rows.len(), q.total);
    if ui.ctx().content_rect().width() < crate::NARROW_WIDTH {
        ui.label(muted("Ctrl+B · Toggle Explorer"));
    }
    if !q.problems.is_empty() {
        let list: Vec<String> = q
            .problems
            .iter()
            .map(|(p, r)| format!("{p}: {r}"))
            .collect();
        ui.label(RichText::new(problems_text(q.problems.len())).color(ROSE()))
            .on_hover_text(list.join("\n"));
    }
    if q.rows.is_empty() {
        ui.label(muted(&shown));
        let message = if q.total == 0 {
            "No queue items in this repository yet."
        } else {
            "No queue items match the current filters. Clear the filters to see all items."
        };
        ui.label(muted(message));
        return;
    }
    let (needs, waiting): (Vec<&QueueRow>, Vec<&QueueRow>) =
        q.rows.iter().partition(|r| r.needs_author());
    let mut items: Vec<Item> = vec![];
    if !needs.is_empty() {
        items.push(Item::Head(format!("Needs you ({})", needs.len())));
        items.extend(needs.into_iter().map(Item::Row));
    }
    if !waiting.is_empty() {
        items.push(Item::Head(format!("Waiting ({})", waiting.len())));
        items.extend(waiting.into_iter().map(Item::Row));
    }
    let selected = m.ui.selected.as_deref();
    let scroll_idx = selected.and_then(|s| {
        items
            .iter()
            .position(|i| matches!(i, Item::Row(r) if r.id == s))
    });
    let clicked_key = egui::Id::unique("pulse-queue-clicked");
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let ctx = ui.ctx().clone();
        let (id_w, status_w) = column_widths(ui, &q.rows);
        let mut table = TableBuilder::new(ui)
            .sense(Sense::click())
            .resizable(false)
            .auto_shrink([false, false])
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::exact(id_w))
            .column(Column::exact(status_w))
            .column(Column::remainder().clip(true));
        if loading.is_none() && m.scroll_to_selected {
            acts.push(crate::PanelAction::SelectionScrolled);
            // A row the pointer chose is under the pointer already: scrolling it would move the
            // rows under a double click, so the second click would land on another row.
            let clicked = ctx.data_mut(|d| d.remove_temp::<String>(clicked_key));
            if let Some(i) = scroll_idx.filter(|_| clicked.as_deref() != selected) {
                table = table.scroll_to_row(i + 1, None);
            }
        }
        table
            .header(crate::theme::size::TABLE_ROW(), |mut h| {
                // No fill: a hairline under the captions only. The count sits at the right end.
                for (i, t) in ["ID", "STATUS", "TITLE"].into_iter().enumerate() {
                    h.col(|ui| {
                        cell_fill(ui, None, true);
                        if i == 0 {
                            ui.add_space(crate::theme::size::PAD() + QUEUE_ICON_SPAN);
                        }
                        ui.label(crate::theme::caption(t));
                        if i == 2 {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.add_space(crate::theme::size::PAD());
                                    ui.label(muted(&shown));
                                },
                            );
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(
                    crate::theme::size::TABLE_ROW(),
                    items.len(),
                    |mut row| match &items[row.index()] {
                        Item::Head(t) => {
                            // The caption spans the row, so the last cell paints it, over all fills.
                            let mut start = None;
                            row.col(|ui| {
                                cell_fill(ui, Some(crate::theme::RAISED()), false);
                                start = Some((ui.max_rect().left(), ui.clip_rect()));
                                let id = ui.make_persistent_id(("queue-group", t));
                                ui.interact(ui.max_rect(), id, Sense::hover())
                                    .widget_info(|| {
                                        egui::WidgetInfo::labeled(egui::Role::Label, true, t)
                                    });
                            });
                            row.col(|ui| cell_fill(ui, Some(crate::theme::RAISED()), false));
                            row.col(|ui| {
                                cell_fill(ui, Some(crate::theme::RAISED()), false);
                                if let Some((left, clip)) = start {
                                    let mut p = ui.painter().clone();
                                    let rect = ui.max_rect();
                                    // The first cell's clip ends at its column; widen it to the row.
                                    p.set_clip_rect(egui::Rect::from_x_y_ranges(
                                        left..=rect.right(),
                                        clip.y_range(),
                                    ));
                                    crate::widgets::paint_caption(
                                        ui,
                                        &p,
                                        left + crate::theme::size::PAD(),
                                        rect.right(),
                                        rect.center().y,
                                        t,
                                    );
                                }
                            });
                        }
                        Item::Row(r) => {
                            let sel = selected == Some(r.id.as_str());
                            row.set_selected(sel);
                            row.col(|ui| {
                                cell_fill(ui, None, true);
                                if sel {
                                    let rect = ui.max_rect();
                                    let bar = egui::Rect::from_min_size(
                                        rect.left_top(),
                                        egui::vec2(3.0, rect.height()),
                                    );
                                    ui.painter().rect_filled(bar, 0.0, ACCENT_TEXT());
                                }
                                {
                                    ui.add_space(crate::theme::size::PAD());
                                    // The kind's colour is on the icon only; the id is neutral.
                                    ui.spacing_mut().item_spacing.x = 0.0;
                                    crate::widgets::kind_mark(ui, &r.kind, QUEUE_ICON)
                                        .on_hover_text(kind_word(&r.kind));
                                    ui.add_space(QUEUE_ICON_SPAN - QUEUE_ICON);
                                    ui.add(
                                        Label::new(
                                            RichText::new(&r.id)
                                                .font(crate::widgets::id_font())
                                                .color(crate::theme::TEXT()),
                                        )
                                        .selectable(false),
                                    )
                                    .on_hover_text(kind_word(&r.kind));
                                }
                            });
                            row.col(|ui| {
                                cell_fill(ui, None, true);
                                status_pill(ui, &r.status);
                                for n in other_needs(r) {
                                    crate::widgets::value_chip(ui, n);
                                }
                            });
                            row.col(|ui| {
                                cell_fill(ui, None, true);
                                ui.add(Label::new(&r.title).truncate())
                                    .on_hover_text(&r.title);
                            });
                            let response = row.response();
                            if response.clicked() {
                                out.push(Command::Select(r.id.clone()));
                                remember_pointer_row(&response, clicked_key, r.id.clone());
                            }
                            // One click previews; a double click opens the record's own tab.
                            if response.double_clicked() {
                                acts.push(crate::PanelAction::OpenRecord(r.id.clone()));
                            }
                        }
                    },
                );
            });
    });
}

/// The start dialog (docs/SHELL.md, slice 1): the user's projects, a filter, a path field that
/// opens or adds, and the recent repositories. Used as the whole window when no repository is open,
/// and as a dialog (Ctrl+O, the "Open..." button) when one is.
pub fn open_card(ui: &mut egui::Ui, m: &mut Model) {
    card().inner_margin(Margin::same(20)).show(ui, |ui| {
        ui.set_width(ui.available_width().min(720.0));
        // The card is centred by its parent; its contents are left-aligned in it, as the
        // heading is, so the captions and the wrapped text line up with it.
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            card_body(ui, m);
        });
    });
}

fn card_body(ui: &mut egui::Ui, m: &mut Model) {
    use pulse::projects::{Health, Origin};
    ui.horizontal(|ui| {
        ui.label(crate::theme::heading(
            "Projects",
            crate::theme::size::TITLE(),
        ));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let f = ui.add(
                TextEdit::singleline(&mut m.project_filter)
                    .hint_text("filter")
                    .desired_width(200.0),
            );
            if f.changed() {
                m.project_sel = 0;
            }
            m.filter_field_focused = f.has_focus();
        });
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(crate::theme::heading(
            "Open a research repository",
            crate::theme::size::BODY(),
        ));
        if ui
            .button("Research solution…")
            .on_hover_text("Ctrl+Shift+O")
            .clicked()
        {
            m.solution.active = true;
        }
    });
    ui.add_space(8.0);
    let rows: Vec<pulse::projects::Entry> = m.visible_projects().into_iter().cloned().collect();
    if m.project_scan.entries.is_empty() {
        ui.label(muted(
            "No projects yet. Enter a repository path to open it. Add project pins it here. Add folder lists repositories inside a folder.",
        ));
    } else if rows.is_empty() {
        ui.label(muted("No project matches the filter."));
    }
    let mut open_row = None;
    let mut remove = None;
    egui::ScrollArea::vertical()
                .max_height(320.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (i, e) in rows.iter().enumerate() {
                        let selected = i == m.project_sel;
                        let ok = e.health == Health::Repository;
                        let fill = if selected {
                            crate::theme::SELECTED()
                        } else {
                            Color32::TRANSPARENT
                        };
                        // The row's click is registered before its contents, so the Remove button
                        // inside it wins its own clicks (REVIEW-SHELL1 SH1-1).
                        let r = ui
                            .scope_builder(egui::UiBuilder::new().sense(Sense::click()), |ui| {
                        Frame::new()
                            .fill(fill)
                            .inner_margin(Margin::symmetric(8, 4))
                            .stroke(Stroke::NONE)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let name = RichText::new(&e.name).strong().color(if ok {
                                        crate::theme::TEXT()
                                    } else {
                                        TEXT_3()
                                    });
                                    let cell = |ui: &mut egui::Ui, w: f32, l: Label| {
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(w, 18.0),
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.set_width(w);
                                                ui.add(l.truncate())
                                            },
                                        );
                                    };
                                    cell(ui, 170.0, Label::new(name));
                                    cell(
                                        ui,
                                        340.0,
                                        Label::new(mono(short_path(&e.path, 36)).color(TEXT_3())),
                                    );
                                    let origin = match &e.origin {
                                        Origin::Pinned => "pinned".to_string(),
                                        Origin::Root(r) => folder_name(r),
                                        Origin::Both(r) => format!("pinned \u{b7} {}", folder_name(r)),
                                    };
                                    ui.label(muted(origin));
                                    match e.health {
                                        Health::Repository => {}
                                        Health::Missing => {
                                            ui.label(RichText::new("missing").color(ROSE()));
                                        }
                                        Health::NotARepository => {
                                            ui.label(RichText::new("not a repository").color(AMBER()));
                                        }
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if matches!(e.origin, Origin::Pinned | Origin::Both(_))
                                                && ui
                                                    .button("Remove")
                                                    .on_hover_text("remove from the list (the folder stays on disk)")
                                                    .clicked()
                                            {
                                                remove = Some(e.path.clone());
                                            }
                                        },
                                    );
                                });
                            });
                            })
                            .response;
                        if r.clicked() {
                            m.project_sel = i;
                            open_row = Some(i);
                        }
                        if selected && std::mem::take(&mut m.project_scroll) {
                            r.scroll_to_me(None);
                        }
                    }
                });
    if let Some(p) = remove {
        m.remove_project(&p);
    } else if let Some(i) = open_row {
        m.project_sel = i;
        m.open_selected_project();
    }
    ui.add_space(10.0);
    ui.separator();
    ui.horizontal(|ui| {
        let edit = ui.add(
            TextEdit::singleline(&mut m.open_text)
                .hint_text("Path to a folder")
                .desired_width(400.0),
        );
        m.path_field_focused = edit.has_focus();
        // The path field starts with the keys only when there is no project to choose.
        if std::mem::take(&mut m.focus_open) && m.project_scan.entries.is_empty() {
            edit.request_focus();
        }
        // The primary action, filled in the accent as the prototype's primary buttons.
        let open = egui::Button::new(RichText::new("Open").color(crate::theme::TEXT()))
            .fill(crate::theme::ACCENT())
            .stroke(Stroke::NONE);
        if ui
            .add(open)
            .on_hover_text("open the typed path (Enter)")
            .clicked()
        {
            let t = m.open_text.clone();
            m.open_repo(&t);
        }
        if ui
            .button("Add project")
            .on_hover_text("pin this folder to the list")
            .clicked()
        {
            m.add_project(false);
        }
        if ui
            .button("Add folder")
            .on_hover_text("list the git repositories directly inside this folder")
            .clicked()
        {
            m.add_project(true);
        }
    });
    if let Some((text, err)) = &m.project_note {
        ui.label(RichText::new(text).color(if *err { ROSE() } else { GREEN() }));
    }
    if m.status_is_error && !m.status.is_empty() {
        ui.add_space(4.0);
        ui.label(RichText::new(format!("Error: {}", m.status)).color(ROSE()));
    }
    let roots = m.projects.roots.clone();
    let problems = m.project_scan.problems.clone();
    if !roots.is_empty() {
        crate::widgets::section_caption(ui, "Projects folders");
        ui.horizontal_wrapped(|ui| {
            for r in roots {
                let problem = problems.iter().find(|p| p.root == r);
                let text = r.display().to_string();
                match problem {
                    Some(p) => ui.label(mono(format!("{text} ({})", p.message)).color(ROSE())),
                    None => ui.label(mono(text).color(TEXT_3())),
                };
                if ui
                    .button("Remove")
                    .on_hover_text("remove this projects folder from the list (it stays on disk)")
                    .clicked()
                {
                    m.remove_project(&r);
                }
            }
        });
    }
    if !m.recent.is_empty() {
        crate::widgets::section_caption(ui, "Recent");
        let recent = m.recent.clone();
        for p in recent {
            let text = p.display().to_string();
            let r = ui.add(Label::new(mono(&text).color(ACCENT_TEXT())).sense(Sense::click()));
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                m.open_text = text.clone();
                m.open_repo(&text);
            }
        }
    }
    ui.add_space(12.0);
    ui.label(muted(
        "Use ↑ and ↓ to choose a project. Press Enter to open it. F1 shows all shortcuts.",
    ));
    ui.label(muted(
        "J/K  Queue    Ctrl+K  Search    Ctrl+R  Revision    F5  Refresh",
    ));
}

/// A path cut in the middle so that its last folders stay visible: `D:\\Git\\…\\projects\\seed`.
pub(crate) fn short_path(p: &std::path::Path, max: usize) -> String {
    let full = p.display().to_string();
    if full.chars().count() <= max {
        return full;
    }
    let tail: String = {
        let v: Vec<char> = full.chars().collect();
        v[v.len() - (max - 4)..].iter().collect()
    };
    let head: String = full.chars().take(3).collect();
    format!("{head}\u{2026}{tail}")
}

pub(crate) fn folder_name(p: &std::path::Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

/// The Explorer tab (docs/SHELL.md S2, S3): drawn by `explorer.rs`. Its projects requests come
/// back in `req`; record clicks are `Command`s in `out`.
pub fn explorer(
    ui: &mut egui::Ui,
    m: &Model,
    req: &mut crate::explorer::ExplorerOut,
    out: &mut Vec<Command>,
    acts: &mut Vec<crate::PanelAction>,
) {
    crate::explorer::show(ui, m, req, out, acts);
}

/// The activity rail (UX.md): fixed, never docked, so a route to the queue is never lost.
pub fn rail(ui: &mut egui::Ui, m: &mut Model) {
    egui::Panel::left("rail")
        .exact_size(48.0)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(crate::theme::CHROME())
                .inner_margin(Margin::symmetric(0, 8))
                .stroke(Stroke::new(1.0, LINE())),
        )
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                // The view this window is: selected, not a button (a click does nothing).
                rail_current(ui, Icon::Labs, "Research (this view)");
                if rail_item(
                    ui,
                    Icon::Projects,
                    "Projects (Ctrl+O)",
                    "Projects (Ctrl+O)",
                    false,
                    true,
                ) {
                    m.open_dialog = true;
                    m.focus_open = true;
                    m.rescan_projects();
                }
                rail_item(
                    ui,
                    Icon::Link,
                    "LINKZ",
                    "LINKZ arrives with milestone M4",
                    false,
                    false,
                );
                // Bottom up: the help icon at the very bottom, then Explorer, then History.
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    if rail_item(
                        ui,
                        Icon::Help,
                        "All keys (F1)",
                        "All keys (F1)",
                        m.help_open,
                        true,
                    ) {
                        m.help_open = !m.help_open;
                    }
                    if rail_item(
                        ui,
                        Icon::Explorer,
                        "Explorer (Ctrl+B)",
                        "Explorer: hide or show (Ctrl+B)",
                        false,
                        true,
                    ) {
                        m.request(crate::PanelAction::ToggleRegion(crate::Region::Left));
                    }
                    if rail_item(
                        ui,
                        Icon::History,
                        "History (Ctrl+J)",
                        "History: hide or show (Ctrl+J)",
                        false,
                        true,
                    ) {
                        m.request(crate::PanelAction::ToggleRegion(crate::Region::Bottom));
                    }
                });
            });
        });
}

/// The rail's item for the view the window is: drawn as the selected one (the raised strip, the
/// mark on the left, the accent icon), but a label, not a button. It senses nothing, so a click
/// does nothing and shows nothing changing, and its accessible name stays.
pub(crate) fn rail_current(ui: &mut egui::Ui, icon: Icon, label: &str) {
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 44.0), egui::Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, label));
    ui.painter().rect_filled(rect, 0.0, crate::theme::RAISED());
    let edge = egui::Rect::from_min_size(rect.min, egui::vec2(2.0, rect.height()));
    ui.painter().rect_filled(edge, 0.0, ACCENT_TEXT());
    let at = egui::Rect::from_center_size(rect.center(), egui::vec2(20.0, 20.0));
    crate::icons::paint(ui, icon, at, ACCENT_TEXT());
    ui.add_space(4.0);
    resp.on_hover_text(label);
}

/// One rail button: a 44 px tall strip across the rail with a drawn icon, a mark on the left when it
/// is the active view. `label` is its accessible name; `tip` is the hover text, and for a disabled
/// item it is the reason it cannot be used.
pub(crate) fn rail_item(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    tip: &str,
    on: bool,
    enabled: bool,
) -> bool {
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 44.0), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let color = if !enabled {
        // Dimmed, but still readable: the reason in the tooltip is the point of the item.
        crate::theme::TEXT_3().gamma_multiply(0.7)
    } else if on || resp.hovered() || resp.has_focus() {
        ACCENT_TEXT()
    } else {
        crate::theme::TEXT_3()
    };
    if on || (enabled && resp.hovered()) {
        ui.painter().rect_filled(
            rect,
            0.0,
            if on {
                crate::theme::SELECTED()
            } else {
                crate::theme::HOVER()
            },
        );
    }
    if on {
        let edge = egui::Rect::from_min_size(rect.min, egui::vec2(2.0, rect.height()));
        ui.painter()
            .rect_filled(edge, 0.0, crate::theme::ACCENT_TEXT());
    }
    if enabled && resp.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            egui::CornerRadius::ZERO,
            Stroke::new(1.0, crate::theme::ACCENT_TEXT()),
            egui::StrokeKind::Inside,
        );
    }
    let at = egui::Rect::from_center_size(rect.center(), egui::vec2(20.0, 20.0));
    crate::icons::paint(ui, icon, at, color);
    ui.add_space(4.0);
    let clicked = enabled && resp.clicked();
    resp.on_hover_text(tip);
    clicked
}

/// The pulse mark before the name in the top bar.
pub(crate) fn logo(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 18.0), egui::Sense::hover());
    let c = rect.center();
    let pts: Vec<egui::Pos2> = [
        (-11.0, 0.0),
        (-5.0, 0.0),
        (-2.0, -7.0),
        (2.0, 7.0),
        (5.0, 0.0),
        (11.0, 0.0),
    ]
    .iter()
    .map(|&(x, y)| c + egui::vec2(x, y))
    .collect();
    ui.painter()
        .add(egui::Shape::line(pts, Stroke::new(2.0, ACCENT_TEXT())));
}

/// The kind word of the selected record ("question"), from the queue row or else the inspector's
/// answer for it; `None` when neither has it yet.
fn selected_kind(m: &Model, id: &str) -> Option<String> {
    if let Some(Ok(q)) = m.queue_view() {
        if let Some(r) = q.rows.iter().find(|r| r.id == id) {
            return Some(r.kind.clone());
        }
    }
    match &m.inspector {
        Some((_, Ok(i))) if i.id == id => i.kind.clone(),
        _ => None,
    }
}

/// The strip over the docked panels: the path to the selected record ("question › Q-0009"), or
/// "Queue" when nothing is selected.
pub fn breadcrumbs(ui: &mut egui::Ui, m: &mut Model, focused: &crate::TabId) {
    egui::Panel::top("breadcrumbs")
        .exact_size(34.0)
        .frame(
            Frame::new()
                .fill(crate::theme::CHROME())
                .inner_margin(Margin::symmetric(crate::theme::size::PAD() as i8, 4))
                .stroke(Stroke::new(1.0, LINE())),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                // Only the path to the selection: the project and the revision are in the header.
                match m.ui.selected.as_deref() {
                    Some(id) => {
                        if let Some(kind) = selected_kind(m, id) {
                            ui.label(muted(kind_word(&kind)));
                            ui.label(RichText::new("\u{203a}").color(crate::theme::TEXT_3()));
                            crate::widgets::kind_mark(ui, &kind, 16.0);
                        }
                        // Cut at the strip's edge, never wrapped or pushed past it.
                        ui.add(
                            egui::Label::new(
                                RichText::new(id)
                                    .font(crate::widgets::id_font())
                                    .color(crate::theme::TEXT()),
                            )
                            .truncate(),
                        );
                    }
                    None => {
                        ui.label(muted("Queue"));
                    }
                }
                if let Some(id) = focused.record.as_deref() {
                    ui.add_space(crate::theme::space::M());
                    ui.label(muted("Document"));
                    ui.label(RichText::new("·").color(crate::theme::TEXT_3()));
                    ui.add(
                        egui::Label::new(
                            RichText::new(id)
                                .font(crate::widgets::id_font())
                                .color(crate::theme::ACCENT_TEXT()),
                        )
                        .truncate(),
                    );
                } else if focused.kind == crate::Tab::Relations {
                    if let Some(id) = m.graph_id() {
                        ui.add_space(crate::theme::space::M());
                        ui.label(muted("Relations"));
                        ui.label(RichText::new("·").color(crate::theme::TEXT_3()));
                        ui.add(
                            egui::Label::new(
                                RichText::new(id)
                                    .font(crate::widgets::id_font())
                                    .color(crate::theme::ACCENT_TEXT()),
                            )
                            .truncate(),
                        );
                    }
                }
            });
        });
}

/// The whole window while no repository is open.
pub fn start_screen(ui: &mut egui::Ui, m: &mut Model) {
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.22).max(24.0));
        open_card(ui, m);
    });
}

/// F1 or "?": every key of the command catalogue, with its help.
pub fn help_overlay(ctx: &egui::Context, m: &mut Model) {
    if !m.help_open {
        return;
    }
    let mut open = true;
    let help_width = (ctx.content_rect().width() - 24.0).clamp(280.0, 620.0);
    egui::Window::new("Keys")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .default_width(help_width)
        .show(ctx, |ui| {
            // Wide enough that most lines fit on one row; scrolls when the window is short.
            ui.set_width(help_width - 20.0);
            ui.label(muted("F1 or ? opens this list, Esc closes it."));
            crate::widgets::section_caption(ui, "Record documents");
            ui.horizontal_wrapped(|ui| {
                ui.label(mono("Shift+Enter"));
                ui.label("Open the selected record from Queue or preview.");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(mono("Enter / Esc"));
                ui.label("Open Relations from a loaded record tab / return to its document.");
            });
            ui.add_space(4.0);
            // Reserve room for the title, introduction and document shortcuts, plus a margin
            // around the window so it never meets the screen edge.
            let max_h = (ctx.content_rect().height() - 260.0).max(120.0);
            // A solid bar: a floating one is not seen until the pointer is over it.
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::vertical()
                .max_height(max_h)
                // Otherwise the window's first height holds the list short of `max_h`.
                .min_scrolled_height(max_h)
                .auto_shrink([false, true])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                .show(ui, |ui| {
                    // The catalogue's commands, under a caption per group; a command in no group
                    // is listed last under "Other", so no key is lost.
                    const GROUPS: [(&str, &[&str]); 3] = [
                        (
                            "Queue",
                            &[
                                "select_next",
                                "select_prev",
                                "toggle_author_filter",
                                "toggle_ready_filter",
                            ],
                        ),
                        (
                            "Find and revision",
                            &["set_filter_text", "set_revision", "capture", "refresh"],
                        ),
                        (
                            "Panels and windows",
                            &[
                                "reset_layout",
                                "open_projects",
                                "toggle_left",
                                "toggle_bottom",
                                "focus_next_panel",
                                "close_tab",
                                "close_picker",
                            ],
                        ),
                    ];
                    let mut sections: Vec<(&str, Vec<&pulse::command::CommandInfo>)> = GROUPS
                        .iter()
                        .map(|(title, names)| {
                            let cmds = pulse::command::CATALOG
                                .iter()
                                .filter(|c| names.contains(&c.name))
                                .collect();
                            (*title, cmds)
                        })
                        .collect();
                    let rest: Vec<_> = pulse::command::CATALOG
                        .iter()
                        .filter(|c| !GROUPS.iter().any(|(_, ns)| ns.contains(&c.name)))
                        .collect();
                    if !rest.is_empty() {
                        sections.push(("Other", rest));
                    }
                    for (title, cmds) in sections {
                        if cmds.is_empty() {
                            continue;
                        }
                        crate::widgets::section_caption(ui, title);
                        let help_column_width = (ui.available_width() - 150.0).max(120.0);
                        egui::Grid::new(("keys", title))
                            .num_columns(2)
                            .spacing([18.0, 7.0])
                            .striped(true)
                            .min_col_width(130.0)
                            .show(ui, |ui| {
                                for c in cmds {
                                    ui.label(mono(c.key).color(TEXT_2()));
                                    // A fixed help column: 430 px wide and as tall as the wrapped text, so
                                    // every striped row spans the same width and no line is clipped.
                                    let h = ui
                                        .painter()
                                        .layout(
                                            c.help.to_string(),
                                            egui::FontId::proportional(crate::theme::size::BODY()),
                                            crate::theme::TEXT(),
                                            help_column_width,
                                        )
                                        .size()
                                        .y;
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(help_column_width, h),
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| {
                                            // Full column width keeps the stripes even; a plain
                                            // (not justified) layout keeps word gaps natural.
                                            ui.set_min_width(help_column_width);
                                            ui.add(Label::new(c.help).wrap());
                                        },
                                    );
                                    ui.end_row();
                                }
                            });
                    }
                });
        });
    if !open {
        m.help_open = false;
    }
}
