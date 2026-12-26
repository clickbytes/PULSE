use super::help_page::{head, heading};
use super::parts_overlay::{follows_words, ink, place_name, PartId};
use super::*;
use crate::icons::Icon;
use crate::solution::look;
use crate::solution::workbench_layout::{Follows, Layout};
use crate::solution::workbench_palette;
use crate::theme;
use eframe::egui;
use pulse::solution::relations::{EvidenceRole, RelationKind};

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    if draw(ui, b.l, b.layout) {
        b.show_parts_request = true;
    }
}

/// Every row comes from the registry the window itself is built from. Returns
/// true when the reader asked to see the parts on the window.
fn draw(ui: &mut Ui, l: Lang, layout: &Layout) -> bool {
    let caption = l.t(
        "For the people who design PULSE",
        "Dla osób projektujących PULSE",
    );
    let mut asked = false;
    head(ui, caption, PageKind::Framework.title(l), |ui| {
        let words = l.t("Show it on the window", "Pokaż to na oknie");
        let button = look::button(ui, words, look::ButtonStyle::Soft);
        if button.clicked() {
            button.request_focus();
        }
        asked = button.clicked();
    });

    section(
        ui,
        Icon::Cube,
        l.t("Contexts", "Konteksty"),
        l.t(
            "Each one lives inside the one above it. When one changes, everything below it changes too.",
            "Każdy mieści się w tym nad nim. Gdy jeden się zmienia, zmienia się też wszystko pod nim.",
        ),
    );
    contexts(ui, l);

    section(
        ui,
        Icon::Inspector,
        l.t("Places", "Miejsca"),
        l.t("The fixed regions of the window.", "Stałe obszary okna."),
    );
    table(
        ui,
        [0.25, 0.75],
        [
            l.t("Place", "Miejsce"),
            l.t("What it is for", "Do czego służy"),
        ],
        places(l),
    );

    section(
        ui,
        Icon::Inspector,
        l.t("Panels", "Panele"),
        l.t(
            "A panel says where it lives and what it follows. To move it, change its place.",
            "Panel mówi, gdzie mieszka i od czego zależy. Aby go przenieść, zmień jego miejsce.",
        ),
    );
    table(
        ui,
        [0.16, 0.14, 0.17, 0.39, 0.14],
        [
            l.t("Panel", "Panel"),
            l.t("Place", "Miejsce"),
            l.t("Follows", "Zależy od"),
            l.t("What it is for", "Do czego służy"),
            l.t("Now", "Teraz"),
        ],
        panel_rows(l, layout),
    );

    section(
        ui,
        Icon::File,
        l.t("Pages", "Strony"),
        l.t(
            "The kind of a thing chooses its page.",
            "Rodzaj rzeczy wybiera jej stronę.",
        ),
    );
    table(
        ui,
        [0.26, 0.24, 0.5],
        [
            l.t("Page", "Strona"),
            l.t("Follows", "Zależy od"),
            l.t("What it shows", "Co pokazuje"),
        ],
        page_rows(l),
    );

    section(
        ui,
        Icon::Network,
        l.t("Connections", "Połączenia"),
        l.t(
            "Each connection says how PULSE knows about it.",
            "Każde połączenie mówi, skąd PULSE o nim wie.",
        ),
    );
    table(
        ui,
        [0.35, 0.65],
        [
            l.t("Connection", "Połączenie"),
            l.t("How PULSE knows", "Skąd PULSE wie"),
        ],
        connections(l),
    );

    section(
        ui,
        Icon::Enter,
        l.t("What you can do with a key", "Co można zrobić klawiszem"),
        l.t(
            "PULSE runs no AI, so every command here is yours.",
            "PULSE nie uruchamia żadnej AI, więc każde z tych poleceń jest Twoje.",
        ),
    );
    let commands = workbench_palette::shortcuts(l)
        .into_iter()
        .map(|(title, shortcut)| [title, workbench_palette::keys_worded(ui.ctx(), &shortcut)])
        .collect::<Vec<_>>();
    table(
        ui,
        [0.65, 0.35],
        [l.t("Command", "Polecenie"), l.t("Key", "Klawisz")],
        commands,
    );
    asked
}

fn section(ui: &mut Ui, icon: Icon, title: &str, note: &str) {
    heading(ui, title, icon);
    ui.weak(note);
    look::hairline(ui);
}

fn contexts(ui: &mut Ui, l: Lang) {
    for (depth, context) in Follows::ALL.into_iter().enumerate() {
        ui.horizontal(|ui| {
            ui.add_space(depth as f32 * 22.);
            ui.vertical(|ui| {
                let filled = egui::Frame::new()
                    .fill(theme::RAISED())
                    .inner_margin(egui::Margin::symmetric(12, 8));
                let shown = filled.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        look::pill(ui, context.name(l), ink(context));
                        ui.strong(context.what(l));
                        ui.weak(context.holds(l));
                    });
                    ui.weak(context.lives(l));
                });
                let rect = shown.response.rect;
                let edge = rect.with_max_x(rect.left() + 3.);
                ui.painter().rect_filled(edge, 0.0, theme::ACCENT_TEXT());
            });
        });
    }
}

fn places(l: Lang) -> Vec<[String; 2]> {
    let side = |place, about: &str| [place_name(l, place).to_owned(), about.to_owned()];
    let part = |part: PartId| [part.name(l), part.about(l).to_owned()];
    vec![
        part(PartId::TopBar),
        part(PartId::Rail),
        side(
            Place::Left,
            l.t(
                "Finding things. One panel at a time.",
                "Znajdowanie rzeczy. Jeden panel naraz.",
            ),
        ),
        [
            l.t("Pages", "Strony").to_owned(),
            l.t(
                "Reading and working: tabs, and two pages side by side.",
                "Czytanie i praca: karty i dwie strony obok siebie.",
            )
            .to_owned(),
        ],
        side(
            Place::Bottom,
            l.t(
                "Lists of what to do, with one tab for each list.",
                "Listy spraw, każda lista na osobnej karcie.",
            ),
        ),
        side(
            Place::Right,
            l.t(
                "The selected thing. It never changes the page.",
                "Zaznaczona rzecz. Nigdy nie zmienia strony.",
            ),
        ),
        part(PartId::Status),
    ]
}

fn state(l: Lang, layout: &Layout, panel: Panel) -> String {
    let place = panel.place();
    let now = if layout.visible(place) && layout.active(place) == panel {
        l.t("open", "otwarty")
    } else {
        l.t("closed", "zamknięty")
    };
    if panel.is_example() {
        format!("{now} · {}", l.t("example only", "tylko przykład"))
    } else {
        now.to_owned()
    }
}

fn panel_rows(l: Lang, layout: &Layout) -> Vec<[String; 5]> {
    Panel::all()
        .map(|panel| {
            [
                panel.title(l).to_owned(),
                place_name(l, panel.place()).to_owned(),
                follows_words(l, panel.follows()),
                panel.about(l).to_owned(),
                state(l, layout, panel),
            ]
        })
        .collect()
}

fn page_rows(l: Lang) -> Vec<[String; 3]> {
    PageKind::all()
        .map(|page| {
            [
                page.title(l).to_owned(),
                follows_words(l, page.follows()),
                page.about(l).to_owned(),
            ]
        })
        .collect()
}

fn connections(l: Lang) -> Vec<[String; 2]> {
    let files = l.t("From the files", "Z plików");
    let text = l.t("Found in the text", "Znalezione w tekście");
    let written = l.t("Someone wrote it down", "Ktoś to zapisał");
    [
        (RelationKind::Contains, files),
        (RelationKind::MeasurementLineage, files),
        (RelationKind::Mention, text),
        (RelationKind::AmbiguousMention, text),
        (RelationKind::Evidence(EvidenceRole::Supports), written),
        (RelationKind::Evidence(EvidenceRole::Challenges), written),
        (RelationKind::Evidence(EvidenceRole::Inconclusive), written),
        (RelationKind::Evidence(EvidenceRole::OutsideScope), written),
    ]
    .into_iter()
    .map(|(kind, known)| {
        [
            relationships::relation_word(l, kind).to_owned(),
            known.to_owned(),
        ]
    })
    .collect()
}

/// Narrower than this, a row is a block with each column named before its text.
const STACKED: f32 = 560.;

fn stacked<const N: usize>(ui: &mut Ui, head: [&str; N], cells: [&str; N]) {
    ui.strong(cells[0]);
    for (name, cell) in head.into_iter().zip(cells).skip(1) {
        ui.horizontal_wrapped(|ui| {
            ui.weak(format!("{name}:"));
            ui.label(cell);
        });
    }
    look::hairline(ui);
}

fn table<const N: usize>(ui: &mut Ui, shares: [f32; N], head: [&str; N], rows: Vec<[String; N]>) {
    if ui.available_width() < STACKED {
        for row in &rows {
            stacked(ui, head, row.each_ref().map(String::as_str));
        }
        return;
    }
    let gaps = ui.spacing().item_spacing.x * (N - 1) as f32;
    let widths = shares.map(|share| share * (ui.available_width() - gaps));
    line(ui, widths, head, true);
    for row in &rows {
        line(ui, widths, row.each_ref().map(String::as_str), false);
    }
}

fn line<const N: usize>(ui: &mut Ui, widths: [f32; N], cells: [&str; N], head: bool) {
    ui.horizontal_top(|ui| {
        for (width, cell) in widths.into_iter().zip(cells) {
            ui.allocate_ui_with_layout(
                egui::vec2(width, 0.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(width);
                    if head {
                        ui.weak(cell);
                    } else {
                        ui.label(cell);
                    }
                },
            );
        }
    });
    look::hairline(ui);
}

#[cfg(test)]
mod tests;
