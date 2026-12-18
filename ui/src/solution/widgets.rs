//! Small, composable primitives shared by the wizard, navigator and research cards.
mod tiles;
use super::*;
use pulse::solution::SeriesStats;
pub(super) use tiles::tiles;
pub(super) mod residuals;
mod samples;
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
    egui::Frame::group(ui.style())
        .fill(theme::PANEL())
        .corner_radius(theme::radius::CARD())
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(theme::heading(title, theme::size::BODY() + 2.).color(theme::ACCENT_TEXT()));
            ui.add_space(3.0);
            draw(ui);
        });
}
pub(super) fn field(ui: &mut Ui, title: &str, text: &mut String) {
    ui.label(title);
    reveal_focus(
        ui.add(
            egui::TextEdit::singleline(text)
                .desired_width(f32::INFINITY)
                .hint_text(title),
        ),
    );
}

/// Keep keyboard focus visible inside the enclosing scroll area.
pub(super) fn reveal_focus(response: egui::Response) -> egui::Response {
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
    response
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
/// Each collection keeps its own cursor in the current document's egui scope.
const PAGE_SIZE: usize = 40;

pub(super) fn show_item(ui: &Ui, key: impl std::hash::Hash + std::fmt::Debug, rank: usize) {
    let id = ui.make_persistent_id(key);
    ui.data_mut(|d| d.insert_temp(id, rank / PAGE_SIZE));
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

pub(super) fn page_with_labels(
    ui: &mut Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    len: usize,
    previous: &str,
    next: &str,
) -> std::ops::Range<usize> {
    if len <= PAGE_SIZE {
        return 0..len;
    }
    let id = ui.make_persistent_id(key);
    let pages = len.div_ceil(PAGE_SIZE);
    let mut at = ui
        .data(|d| d.get_temp::<usize>(id))
        .unwrap_or_default()
        .min(pages - 1);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(at > 0, egui::Button::new(previous))
            .clicked()
        {
            at -= 1;
        }
        ui.label(format!("{} / {pages}", at + 1));
        if ui
            .add_enabled(at + 1 < pages, egui::Button::new(next))
            .clicked()
        {
            at += 1;
        }
    });
    ui.data_mut(|d| d.insert_temp(id, at));
    let start = at * PAGE_SIZE;
    start..start.saturating_add(PAGE_SIZE).min(len)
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
