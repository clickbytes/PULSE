//! Small, composable primitives shared by the wizard, navigator and research cards.
mod tiles;
use super::*;
use pulse::solution::SeriesStats;
pub(super) use tiles::tiles;
mod mentions;
pub(super) use mentions::mentions;
mod receipt_picker;
pub(super) mod residuals;
mod samples;
pub(super) use receipt_picker::ReceiptPicker;
pub(super) use samples::series;

#[derive(Clone, Copy)]
pub(super) struct Lang(pub bool);
impl Lang {
    pub fn t<'a>(self, en: &'a str, pl: &'a str) -> &'a str {
        if self.0 {
            pl
        } else {
            en
        }
    }
    pub fn title(self, w: Widget) -> &'static str {
        match w {
            Widget::Overview => self.t("Research overview", "Przegląd badania"),
            Widget::Dependencies => self.t("Inputs and dependencies", "Wejścia i zależności"),
            Widget::Queue => self.t("Tasks", "Zadania"),
            Widget::Timeline => self.t("Iterations and decisions", "Iteracje i decyzje"),
            Widget::Measurements => self.t("Measurements", "Pomiary"),
            Widget::Changes => self.t(
                "Changes since previous load",
                "Zmiany od poprzedniego odczytu",
            ),
        }
    }
    pub fn role(self, role: Role) -> &'static str {
        match role {
            Role::Main => self.t("Main", "Główne"),
            Role::Records => self.t("Records", "Rekordy"),
            Role::Code => self.t("Code", "Kod"),
            Role::Reference => self.t("Reference", "Materiały"),
            Role::Data => self.t("Data", "Dane"),
        }
    }
    pub fn kind(self, s: &str) -> &str {
        if !self.0 {
            return s;
        }
        match s {
            "claims" => "Tezy",
            "questions" => "Pytania",
            "sources" => "Źródła",
            "tasks" => "Zadania",
            "iterations" => "Iteracje",
            "decisions" => "Decyzje",
            "status" => "Stan",
            "title" => "Tytuł",
            "measurement" => "Pomiar",
            "author" => "Autor",
            "date" => "Data",
            _ => s,
        }
    }
}
pub(super) fn card(ui: &mut Ui, title: &str, draw: impl FnOnce(&mut Ui)) {
    section(ui, title, None, draw)
}

pub(super) fn dashboard_card(
    ui: &mut Ui,
    title: &str,
    restore_focus: bool,
    draw: impl FnOnce(&mut Ui),
) {
    section(ui, title, Some(restore_focus), draw)
}

fn section(ui: &mut Ui, title: &str, heading_focus: Option<bool>, draw: impl FnOnce(&mut Ui)) {
    egui::Frame::group(ui.style())
        .fill(theme::PANEL())
        .corner_radius(theme::radius::CARD())
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let heading =
                theme::heading(title, theme::size::BODY() + 2.).color(theme::ACCENT_TEXT());
            if let Some(restore) = heading_focus {
                let response =
                    reveal_focus(ui.add(
                        egui::Label::new(heading).sense(egui::Sense::focusable_noninteractive()),
                    ));
                if restore {
                    response.request_focus();
                    response.scroll_to_me(None);
                }
                if response.has_focus() {
                    ui.painter().rect_stroke(
                        response.rect.expand(3.),
                        3.,
                        ui.visuals().selection.stroke,
                        egui::StrokeKind::Outside,
                    );
                }
            } else {
                ui.label(heading);
            }
            ui.add_space(3.0);
            draw(ui);
        });
}
pub(super) fn field(ui: &mut Ui, title: &str, text: &mut String) {
    text_field(ui, title, text, 1);
}
pub(super) fn text_field(ui: &mut Ui, title: &str, text: &mut String, rows: usize) -> bool {
    let label = ui.label(title);
    let editor = if rows <= 1 {
        egui::TextEdit::singleline(text)
    } else {
        egui::TextEdit::multiline(text).desired_rows(rows)
    };
    reveal_focus(
        ui.add(editor.desired_width(f32::INFINITY).hint_text(title))
            .labelled_by(label.id),
    )
    .changed()
}

pub(super) use crate::widgets::{
    pager::{follow_selection, page_with_labels, show_item},
    reveal_focus,
};

/// A header that folds. A long title wraps instead of reaching past the window.
pub(super) fn folding(title: impl Into<egui::WidgetText>) -> egui::CollapsingHeader<'static> {
    egui::CollapsingHeader::new(title).wrap_mode(egui::TextWrapMode::Wrap)
}

const REFOCUS: &str = "workbench-refocus";

/// For an action whose button will not be there once it is done: where the focus goes instead.
pub(super) fn refocus(ui: &Ui, anchor: egui::Id) {
    ui.data_mut(|data| data.insert_temp(egui::Id::unique(REFOCUS), anchor));
}

/// A line that can hold the focus. It takes it once `settled`, after [`refocus`] named `key`.
pub(super) fn anchor(
    ui: &mut Ui,
    key: egui::Id,
    text: impl Into<egui::WidgetText>,
    settled: bool,
) -> egui::Response {
    let label = egui::Label::new(text).sense(egui::Sense::focusable_noninteractive());
    let response = reveal_focus(ui.add(label));
    let waiting = egui::Id::unique(REFOCUS);
    if settled && ui.data(|data| data.get_temp::<egui::Id>(waiting)) == Some(key) {
        ui.data_mut(|data| data.remove::<egui::Id>(waiting));
        response.request_focus();
        response.scroll_to_me(None);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(3.),
            3.,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Outside,
        );
    }
    response
}

const SHOW_CONTENT: &str = "workbench-show-content";

/// A button of a panel goes somewhere without naming a page.
pub(super) fn show_content(ui: &Ui) {
    ui.data_mut(|data| data.insert_temp(egui::Id::unique(SHOW_CONTENT), true));
}

pub(super) fn content_asked(ui: &Ui) -> bool {
    ui.data_mut(|data| data.remove_temp::<bool>(egui::Id::unique(SHOW_CONTENT)))
        .is_some()
}

/// One reversible disclosure per stable item, independent of row position.
pub(super) fn disclosure(ui: &mut Ui, key: impl egui::AsIdSalt, label: &str) -> bool {
    let id = ui.make_persistent_id(("disclosure", key));
    let mut expanded = ui.data(|d| d.get_temp::<bool>(id).unwrap_or_default());
    if reveal_focus(ui.selectable_label(expanded, label)).clicked() {
        expanded = !expanded;
        ui.data_mut(|d| d.insert_temp(id, expanded));
    }
    expanded
}

/// Bound repeated layout while keeping the complete source available on demand.
pub(super) fn excerpt(ui: &mut Ui, text: &str, more: &str, less: &str) {
    let Some((end, _)) = text.char_indices().nth(240) else {
        ui.label(text);
        return;
    };
    let id = ui.make_persistent_id("full-excerpt");
    let expanded = ui.data(|d| d.get_temp::<bool>(id).unwrap_or_default());
    let toggle = reveal_focus(ui.button(if expanded { less } else { more }));
    if toggle.clicked() {
        ui.data_mut(|d| d.insert_temp(id, !expanded));
    }
    if expanded != toggle.clicked() {
        ui.label(text);
    } else {
        ui.label(format!("{}…", &text[..end]));
    }
}
pub(super) fn identifier(ui: &mut Ui, label: &str, value: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.weak(label);
        let short: String = value.chars().take(18).collect();
        crate::widgets::copy_identifier(ui, short, value);
    });
}
pub(super) fn action(
    ui: &mut Ui,
    selected: bool,
    label: &str,
    command: Navigate,
    out: &mut Option<Navigate>,
) {
    if reveal_focus(ui.selectable_label(selected, label)).clicked() {
        *out = Some(command)
    }
}
pub(super) fn metric(ui: &mut Ui, label: &str, value: String) {
    ui.vertical(|ui| {
        ui.set_min_width(90.);
        ui.weak(label);
        ui.label(theme::heading(value, theme::size::TITLE() + 3.));
    });
}
pub(super) fn page(
    ui: &mut Ui,
    l: Lang,
    key: impl std::hash::Hash + std::fmt::Debug,
    len: usize,
) -> std::ops::Range<usize> {
    page_with_labels(
        ui,
        key,
        len,
        l.t("Previous", "Poprzednia"),
        l.t("Next", "Następna"),
    )
}

pub(super) fn summary(ui: &mut Ui, l: Lang, s: &Series, stats: &SeriesStats) {
    let total = stats.count(false);
    let values = total - stats.count(true);
    ui.horizontal_wrapped(|ui| {
        metric(
            ui,
            l.t("Median", "Mediana"),
            stats
                .median
                .map(|x| format!("{x} {}", s.unit))
                .unwrap_or_else(|| "—".into()),
        );
        metric(
            ui,
            l.t("Threshold", "Próg"),
            format!("{} {}", s.threshold, s.unit),
        );
        metric(
            ui,
            l.t("Coverage", "Pokrycie"),
            format!("{values} / {total}"),
        );
    });
    ui.add(
        egui::ProgressBar::new(values as f32 / total.max(1) as f32)
            .desired_height(6.)
            .fill(theme::ACCENT()),
    );
}

/// Keep traversal order stable when a pair of forms no longer fits side by side.
pub(super) fn paired(ui: &mut Ui, mut column: impl FnMut(&mut Ui, usize)) {
    if ui.available_width() >= 960.0 {
        ui.columns(2, |cols| {
            for (index, col) in cols.iter_mut().enumerate() {
                col.push_id(("paired", index), |ui| column(ui, index));
            }
        });
    } else {
        for index in 0..2 {
            ui.push_id(("paired", index), |ui| column(ui, index));
        }
    }
}
