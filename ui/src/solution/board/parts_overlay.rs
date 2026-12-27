use super::*;
use crate::solution::look::{self, font, Ink};
use crate::solution::workbench_layout::{layout_bindings, Follows};
use crate::theme;
use eframe::egui::{
    self, pos2, vec2, Color32, Id, Key, KeyboardShortcut, Modifiers, Pos2, Rect, Sense, Stroke,
    StrokeKind, Vec2,
};
use std::sync::Arc;

const OPENED: &str = "workbench-parts-overlay-opener";
const BEFORE: &str = "workbench-parts-overlay-before";
const PAD: f32 = 8.;
const GAP: f32 = 7.;
/// The height of one line of a strip, the pill in it and the room above and below.
const LINE: f32 = 22.;
const PILL: f32 = 18.;
const EDGE: f32 = 3.;
/// The most the one-line note with "Close" takes.
const NOTE: Vec2 = vec2(350., 34.);

/// A part of the window that can be on screen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PartId {
    TopBar,
    Rail,
    Panel(Panel),
    Page(PageKind),
    Status,
}

pub(super) fn place_name(l: Lang, place: Place) -> &'static str {
    match place {
        Place::Left => l.t("Left panel", "Lewy panel"),
        Place::Bottom => l.t("Bottom panel", "Dolny panel"),
        Place::Right => l.t("Right panel", "Prawy panel"),
    }
}

pub(super) fn follows_words(l: Lang, follows: &[Follows]) -> String {
    follows
        .iter()
        .map(|context| context.name(l))
        .collect::<Vec<_>>()
        .join(", ")
}

impl PartId {
    pub(super) fn name(self, l: Lang) -> String {
        match self {
            Self::TopBar => l.t("Top bar", "Górny pasek").into(),
            Self::Rail => l.t("Icon bar", "Pasek ikon").into(),
            Self::Panel(panel) => {
                format!("{} · {}", place_name(l, panel.place()), panel.title(l))
            }
            Self::Page(kind) => format!("{} · {}", l.t("Page", "Strona"), kind.title(l)),
            Self::Status => l.t("Status bar", "Pasek stanu").into(),
        }
    }

    pub(super) fn about(self, l: Lang) -> &'static str {
        match self {
            Self::TopBar => l.t(
                "Back and forward, search, help and everything else under \"More\".",
                "Wstecz i dalej, szukanie, pomoc i cała reszta pod „Więcej”.",
            ),
            Self::Rail => l.t(
                "Chooses what the left panel shows. Settings is at its foot.",
                "Wybiera, co pokazuje lewy panel. Na dole są ustawienia.",
            ),
            Self::Panel(panel) => panel.about(l),
            Self::Page(kind) => kind.about(l),
            Self::Status => l.t(
                "One line about the whole lab.",
                "Jedno zdanie o całym laboratorium.",
            ),
        }
    }

    pub(super) fn follows(self) -> &'static [Follows] {
        match self {
            Self::TopBar => &[Follows::App, Follows::Lab, Follows::Page],
            Self::Rail => &[Follows::App],
            Self::Panel(panel) => panel.follows(),
            Self::Page(kind) => kind.follows(),
            Self::Status => &[Follows::Lab],
        }
    }

    fn keys(self, ctx: &egui::Context, l: Lang) -> Option<String> {
        let palette = ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::P));
        let bound = |wanted: LayoutCommand| {
            layout_bindings()
                .find(|(command, _)| *command == wanted)
                .map(|(_, shortcut)| ctx.format_shortcut(&shortcut))
        };
        match self {
            Self::TopBar => Some(format!(
                "{palette} · {}",
                l.t("find a page", "znajdź stronę")
            )),
            Self::Page(_) => Some(format!(
                "{palette} · {}",
                l.t("open another page", "otwórz inną stronę")
            )),
            Self::Panel(panel) => {
                let open = bound(LayoutCommand::Show(panel))
                    .map(|key| format!("{key} · {}", l.t("opens it", "otwiera")));
                let side = bound(LayoutCommand::Toggle(panel.place())).map(|key| {
                    format!(
                        "{key} · {}",
                        l.t(
                            "shows or hides this side",
                            "pokazuje lub ukrywa tę stronę okna"
                        )
                    )
                });
                let keys = [open, side].into_iter().flatten().collect::<Vec<_>>();
                (!keys.is_empty()).then(|| keys.join("; "))
            }
            Self::Rail | Self::Status => None,
        }
    }
}

/// Lays a strip with its name along the head of each part, above everything else. Returns true when
/// the reader asked to close it; `closed` must run on every frame without it.
pub(super) fn show(ui: &mut Ui, l: Lang, parts: &[(PartId, Rect)]) -> bool {
    let ctx = ui.ctx().clone();
    let opened = Id::unique(OPENED);
    if ctx.data(|d| d.get_temp::<Option<Id>>(opened)).is_none() {
        // A dialog that asked for the overlay still holds the focus; the
        // opener is then whatever had it before that dialog.
        let dialog = !ctx.memory(|m| m.allows_interaction(egui::LayerId::background()));
        let opener = if dialog {
            ctx.data(|d| d.get_temp::<Option<Id>>(Id::unique(BEFORE)))
                .flatten()
        } else {
            ctx.memory(|m| m.focused())
        };
        ctx.data_mut(|d| d.insert_temp(opened, opener));
    }
    let id = Id::unique("workbench-parts-overlay");
    let modal = egui::Modal::new(id)
        .area(egui::Modal::default_area(id).anchor(egui::Align2::LEFT_TOP, Vec2::ZERO))
        .frame(egui::Frame::NONE)
        .backdrop_color(Color32::TRANSPARENT)
        .show(&ctx, |ui| contents(ui, l, parts));
    let escaped = modal.should_close();
    let done = modal.inner || escaped;
    if done {
        // `closed` runs on the next frame, which must come by itself.
        ctx.request_repaint();
    }
    done
}

/// Gives the focus back to whatever opened the overlay, however it was closed.
pub(super) fn closed(ctx: &egui::Context) {
    if let Some(opener) = ctx.data_mut(|d| d.remove_temp::<Option<Id>>(Id::unique(OPENED))) {
        if let Some(opener) = opener {
            ctx.memory_mut(|m| m.request_focus(opener));
        }
    } else if ctx.memory(|m| m.allows_interaction(egui::LayerId::background())) {
        let focused = ctx.memory(|m| m.focused());
        ctx.data_mut(|d| d.insert_temp(Id::unique(BEFORE), focused));
    }
}

fn contents(ui: &mut Ui, l: Lang, parts: &[(PartId, Rect)]) -> bool {
    let screen = ui.ctx().content_rect();
    ui.set_min_size(screen.size());
    let mut taken = Vec::new();
    for (part, rect) in parts {
        strip(ui, l, *part, *rect, &mut taken);
    }
    // The note stands at the right end of the line with the path of the page, above the strip of
    // the page: nothing a person reads or uses is there. Without a page, the top right corner.
    let corner = parts
        .iter()
        .find(|(part, _)| matches!(part, PartId::Page(_)))
        .map_or(screen.right_top(), |(_, page)| page.right_top());
    let wanted = corner - vec2(NOTE.x + PAD, NOTE.y);
    let close_box = place(screen, &taken, wanted, NOTE);
    ui.scope_builder(egui::UiBuilder::new().max_rect(close_box), |ui| {
        egui::Frame::popup(ui.style())
            .inner_margin(egui::Margin::symmetric(10, 3))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(l.t("Parts of the window", "Części okna"));
                    ui.label(l.t("Escape closes this.", "Esc zamyka ten widok."));
                    let close = crate::widgets::reveal_focus(ui.button(l.t("Close", "Zamknij")));
                    if ui.memory(|m| m.focused()).is_none() {
                        close.request_focus();
                    }
                    close.clicked()
                })
                .inner
            })
            .inner
    })
    .inner
}

pub(super) fn ink(context: Follows) -> Ink {
    match context {
        Follows::App => Ink::Muted,
        Follows::Lab => Ink::Blue,
        Follows::Project => Ink::Claim,
        Follows::Page => Ink::Green,
        Follows::Selection => Ink::Amber,
    }
}

/// A word or a pill of a strip, placed from the corner of its text area.
struct Item {
    galley: Arc<egui::Galley>,
    pill: Option<Ink>,
    at: Vec2,
    width: f32,
}

/// The name, "follows" and a pill for each context, on as many lines as the width asks for.
fn flow(ui: &Ui, l: Lang, part: PartId, room: f32) -> Vec<Item> {
    let mut words = vec![
        (part.name(l), font(11.5, true), theme::TEXT(), None),
        (
            l.t("follows", "zależy od").to_owned(),
            font(11.0, false),
            theme::TEXT_3(),
            None,
        ),
    ];
    words.extend(part.follows().iter().map(|context| {
        let ink = ink(*context);
        let name = context.name(l).to_owned();
        (name, font(10.0, true), ink.color(), Some(ink))
    }));
    let (mut x, mut y) = (0., 0.);
    words
        .into_iter()
        .map(|(text, font, color, pill)| {
            let inset = if pill.is_some() { PAD } else { 0. };
            let mut job = egui::text::LayoutJob::simple_singleline(text, font, color);
            job.wrap = egui::text::TextWrapping::truncate_at_width((room - 2. * inset).max(0.));
            let galley = ui.painter().layout_job(job);
            let width = galley.size().x + 2. * inset;
            if x > 0. && x + width > room {
                x = 0.;
                y += LINE;
            }
            let at = vec2(x, y);
            x += width + GAP;
            Item {
                galley,
                pill,
                at,
                width,
            }
        })
        .collect()
}

/// The height of a strip with these words.
fn height_of(items: &[Item]) -> f32 {
    let last = items.iter().map(|item| item.at.y).fold(0., f32::max);
    last + LINE + 2. * EDGE
}

/// Keeps a row for the strip where the part begins, so that the strip covers nothing.
pub(super) fn room(ui: &mut Ui, l: Lang, part: PartId) -> Rect {
    let width = ui.available_width();
    // `strip` shrinks the row by a point on each side before it wraps the words.
    let height = height_of(&flow(ui, l, part, width - 2. - 2. * PAD));
    ui.allocate_exact_size(vec2(width, height), Sense::hover())
        .0
}

/// The strip along the head of a part. The full description comes on hover and on focus.
fn strip(ui: &mut Ui, l: Lang, part: PartId, region: Rect, taken: &mut Vec<Rect>) {
    let screen = ui.ctx().content_rect();
    let region = region.shrink(1.).intersect(screen);
    if !region.is_positive() {
        return;
    }
    // The icon bar is too narrow for words.
    let items = match part {
        PartId::Rail => Vec::new(),
        _ => flow(ui, l, part, region.width() - 2. * PAD),
    };
    let height = height_of(&items).min(region.height());
    let size = vec2(region.width(), height);
    let at = place(screen, taken, region.min, size);
    taken.push(at);
    ui.painter().rect_filled(at, 3., theme::ACCENT_SOFT());
    ui.painter().extend(egui::Shape::dashed_line(
        &[at.left_bottom(), at.right_bottom()],
        Stroke::new(1., theme::ACCENT_TEXT()),
        4.,
        3.,
    ));
    // A thin bar holds its first line only.
    let shown: Vec<_> = items
        .into_iter()
        .filter(|item| item.at.y == 0. || item.at.y + LINE <= height)
        .collect();
    let lines = shown.iter().map(|item| item.at.y).fold(0., f32::max) + LINE;
    let top = at.center().y - lines / 2.;
    for item in shown {
        let corner = pos2(at.min.x + PAD, top) + item.at;
        let inset = if let Some(ink) = item.pill {
            let pill = Rect::from_min_size(
                corner + vec2(0., (LINE - PILL) / 2.),
                vec2(item.width, PILL),
            );
            ui.painter().rect(
                pill,
                PILL / 2.,
                ink.ground(),
                ink.edge(),
                StrokeKind::Inside,
            );
            PAD
        } else {
            0.
        };
        let text = corner + vec2(inset, (LINE - item.galley.size().y) / 2.);
        ui.painter().galley(text, item.galley, theme::TEXT());
    }

    let mut description = vec![
        part.name(l),
        part.about(l).to_owned(),
        format!(
            "{}: {}",
            l.t("Follows", "Zależy od"),
            follows_words(l, part.follows())
        ),
    ];
    description.extend(part.keys(ui.ctx(), l));
    let response = ui.interact(
        at,
        ui.scope_id().with(("part", taken.len())),
        Sense::focusable_noninteractive(),
    );
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, description.join(". ")));
    look::ring(ui, &response, 3);
    if response.has_focus() {
        response.show_tooltip_text(description.join("\n"));
    } else {
        response.on_hover_text(description.join("\n"));
    }
}

/// The spot closest to `wanted` where a label of this size stays on screen and
/// covers none of the labels already placed.
fn place(screen: Rect, taken: &[Rect], wanted: Pos2, size: Vec2) -> Rect {
    let inside = |at: Pos2| {
        pos2(
            at.x.min(screen.max.x - size.x).max(screen.min.x),
            at.y.min(screen.max.y - size.y).max(screen.min.y),
        )
    };
    let start = inside(wanted);
    let xs: Vec<f32> = std::iter::once(start.x)
        .chain(
            taken
                .iter()
                .flat_map(|r| [r.max.x + GAP, r.min.x - size.x - GAP]),
        )
        .collect();
    let ys: Vec<f32> = std::iter::once(start.y)
        .chain(
            taken
                .iter()
                .flat_map(|r| [r.max.y + GAP, r.min.y - size.y - GAP]),
        )
        .collect();
    xs.iter()
        .flat_map(|x| {
            ys.iter()
                .map(move |y| Rect::from_min_size(inside(pos2(*x, *y)), size))
        })
        .filter(|spot| taken.iter().all(|other| !spot.intersects(*other)))
        .min_by(|a, b| {
            a.min
                .distance_sq(start)
                .total_cmp(&b.min.distance_sq(start))
        })
        .unwrap_or_else(|| Rect::from_min_size(start, size))
}

#[cfg(test)]
mod tests;
