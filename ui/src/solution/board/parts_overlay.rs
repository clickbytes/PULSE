use super::*;
use crate::solution::look::font;
use crate::solution::workbench_layout::{layout_bindings, Follows};
use crate::theme;
use eframe::egui::{
    self, pos2, vec2, Color32, Id, Key, KeyboardShortcut, Modifiers, Pos2, Rect, Sense, Stroke,
    StrokeKind, Vec2,
};

const OPENED: &str = "workbench-parts-overlay-opener";
const BEFORE: &str = "workbench-parts-overlay-before";
const PAD: f32 = 6.;
const GAP: f32 = 3.;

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

/// Outlines and names the given parts above everything else. Returns true when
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
        .backdrop_color(Color32::from_black_alpha(90))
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
    for (_, rect) in parts {
        ui.painter().rect_stroke(
            rect.shrink(1.),
            2.,
            Stroke::new(2., theme::ACCENT()),
            StrokeKind::Inside,
        );
    }
    let close_box = Rect::from_center_size(screen.center(), vec2(260., 100.));
    let mut taken = vec![close_box];
    let mut order: Vec<_> = parts.iter().collect();
    // Thin bars are named last, so their labels make room for the panels.
    order.sort_by_key(|(_, rect)| rect.width() < 200. || rect.height() < 40.);
    for (part, rect) in order {
        label(ui, l, *part, *rect, &mut taken);
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(close_box), |ui| {
        egui::Frame::popup(ui.style())
            .show(ui, |ui| {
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
}

fn label(ui: &mut Ui, l: Lang, part: PartId, rect: Rect, taken: &mut Vec<Rect>) {
    let screen = ui.ctx().content_rect();
    let mut lines = vec![
        (part.name(l), font(11.5, true), theme::ACCENT_TEXT()),
        (part.about(l).to_owned(), font(11.5, false), theme::TEXT()),
        (
            format!(
                "{}: {}",
                l.t("Follows", "Zależy od"),
                follows_words(l, part.follows())
            ),
            font(11.0, false),
            theme::TEXT_3(),
        ),
    ];
    if let Some(keys) = part.keys(ui.ctx(), l) {
        lines.push((keys, font(11.0, false), theme::TEXT_3()));
    }
    let spoken = lines
        .iter()
        .map(|(text, ..)| text.as_str())
        .collect::<Vec<_>>()
        .join(". ");
    let width = rect.width().clamp(220., 300.).min(screen.width() - 8.) - 2. * PAD;
    let galleys: Vec<_> = lines
        .into_iter()
        .map(|(text, font, color)| (ui.painter().layout(text, font, color, width), color))
        .collect();
    let height = galleys
        .iter()
        .map(|(galley, _)| galley.size().y + GAP)
        .sum::<f32>()
        - GAP;
    let size = vec2(width, height) + Vec2::splat(2. * PAD);
    // A bar is too thin to hold its card, which then stands beside the middle of it.
    let wanted = match part {
        PartId::TopBar => pos2(rect.center().x - size.x / 2., rect.max.y + PAD),
        PartId::Status => pos2(rect.center().x - size.x / 2., rect.min.y - size.y - PAD),
        PartId::Rail => pos2(rect.max.x + PAD, rect.center().y - size.y / 2.),
        PartId::Panel(_) | PartId::Page(_) => rect.min + Vec2::splat(PAD),
    };
    let at = place(screen.shrink(PAD), taken, wanted, size);
    taken.push(at);
    ui.painter().rect_filled(at, 3., theme::ACCENT_SOFT());
    ui.painter()
        .rect_stroke(at, 3., Stroke::new(1., theme::ACCENT()), StrokeKind::Inside);
    ui.painter().extend(egui::Shape::dashed_line(
        &[at.left_bottom(), at.right_bottom()],
        Stroke::new(1., theme::ACCENT_TEXT()),
        4.,
        3.,
    ));
    let mut cursor = at.min + Vec2::splat(PAD);
    for (galley, color) in galleys {
        let step = galley.size().y + GAP;
        ui.painter().galley(cursor, galley, color);
        cursor.y += step;
    }
    ui.interact(
        at,
        ui.scope_id().with(("part", taken.len())),
        Sense::hover(),
    )
    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &spoken));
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
