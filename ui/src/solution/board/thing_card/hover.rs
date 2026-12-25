//! When the card opens and closes, and where it goes so that its row stays visible.
use super::*;
use eframe::egui::{Id, Pos2, Rect, Vec2};
use std::sync::Arc;

pub(super) const WIDTH: f32 = 340.0;
const GAP: f32 = 10.0;
/// Room the card's own frame takes around its scrolled content.
const FRAME: f32 = 24.0;
const DELAY: f64 = 0.5;
/// Time to move the pointer from the row onto the card.
const GRACE: f64 = 0.3;

#[derive(Clone, Copy, Debug)]
pub(super) struct Held {
    row: Id,
    rect: Rect,
    by_hover: bool,
    since: f64,
    pass: u64,
}

/// One card for the whole window, kept across frames.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Watch {
    pending: Option<Held>,
    open: Option<Held>,
    /// Closed or activated: stays shut until pointer and focus both leave.
    quiet: Option<Id>,
    left: Option<f64>,
    had_focus: bool,
    area: Option<Rect>,
    size: Vec2,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Signals {
    pub row: Id,
    pub rect: Rect,
    pub hover: bool,
    pub focus: bool,
    pub in_card: bool,
    pub activated: bool,
    /// Scrolling or dragging.
    pub moving: bool,
    pub pressed: bool,
    pub escape: bool,
    pub now: f64,
    pub pass: u64,
}

#[derive(Debug, PartialEq)]
pub(super) enum Verdict {
    Shut,
    Wait(f64),
    Open,
    Dismissed { refocus: bool },
}

pub(super) fn step(watch: &mut Watch, s: Signals) -> Verdict {
    for held in [&mut watch.pending, &mut watch.open] {
        if held.is_some_and(|held| held.pass + 1 < s.pass) {
            *held = None;
        }
    }
    let mine = |held: &Option<Held>| held.is_some_and(|held| held.row == s.row);
    if s.activated {
        watch.quiet = Some(s.row);
        if mine(&watch.pending) {
            watch.pending = None;
        }
        if mine(&watch.open) {
            watch.open = None;
        }
        return Verdict::Shut;
    }
    if mine(&watch.open) {
        if s.escape {
            watch.open = None;
            watch.quiet = Some(s.row);
            return Verdict::Dismissed {
                refocus: watch.had_focus,
            };
        }
        let moved = watch.open.is_some_and(|held| held.rect != s.rect);
        let attended = s.hover || s.focus || s.in_card;
        let left = if attended {
            watch.had_focus = s.focus || s.in_card;
            watch.left = None;
            s.now
        } else {
            *watch.left.get_or_insert(s.now)
        };
        if moved || s.moving || s.now - left >= GRACE {
            watch.open = None;
            watch.left = None;
            return Verdict::Shut;
        }
        if let Some(held) = &mut watch.open {
            held.pass = s.pass;
        }
        return Verdict::Open;
    }
    if watch.quiet == Some(s.row) {
        if !s.hover && !s.focus {
            watch.quiet = None;
        }
        return Verdict::Shut;
    }
    // The pointer outranks keyboard focus left on another row.
    let outranked = !s.hover
        && [watch.pending, watch.open]
            .iter()
            .any(|held| held.is_some_and(|held| held.by_hover && held.row != s.row));
    if !(s.hover || s.focus) || s.moving || s.pressed || outranked {
        if mine(&watch.pending) {
            watch.pending = None;
        }
        return Verdict::Shut;
    }
    let mut held = match watch.pending {
        Some(held) if held.row == s.row && held.rect == s.rect => held,
        _ => Held {
            row: s.row,
            rect: s.rect,
            by_hover: s.hover,
            since: s.now,
            pass: s.pass,
        },
    };
    held.by_hover = s.hover;
    held.pass = s.pass;
    if s.now - held.since < DELAY {
        watch.pending = Some(held);
        return Verdict::Wait(DELAY - (s.now - held.since));
    }
    watch.pending = None;
    watch.open = Some(held);
    watch.left = None;
    watch.had_focus = s.focus;
    watch.area = None;
    watch.size = Vec2::ZERO;
    Verdict::Open
}

/// Where the card goes so that it never covers its row, and how tall it may be.
pub(super) fn place(screen: Rect, row: Rect, size: Vec2) -> (Pos2, f32) {
    let width = size.x.max(WIDTH);
    let right = screen.right() - row.right() >= width + GAP;
    if right || row.left() - screen.left() >= width + GAP {
        let x = if right {
            row.right() + GAP
        } else {
            row.left() - GAP - width
        };
        let y = row
            .top()
            .min(screen.bottom() - size.y.min(screen.height()))
            .max(screen.top());
        return (egui::pos2(x, y), screen.height());
    }
    let x = row.left().min(screen.right() - width).max(screen.left());
    let below = (screen.bottom() - row.bottom() - GAP).max(0.0);
    let above = (row.top() - screen.top() - GAP).max(0.0);
    let fits_below = size.y > 0.0 && size.y <= below;
    if fits_below || below >= above {
        (egui::pos2(x, row.bottom() + GAP), below)
    } else {
        let height = if size.y > 0.0 {
            size.y.min(above)
        } else {
            above
        };
        (egui::pos2(x, row.top() - GAP - height), above)
    }
}

/// Call right after drawing a row; shows the card when the row is rested on or focused.
/// `Close` is handled here and is never returned.
pub(in crate::solution::board) fn attach(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    row: &egui::Response,
    target: &TreeTarget,
) -> Option<CardAction> {
    if !has_card(target) {
        return None;
    }
    let ctx = ui.ctx().clone();
    let slot = Id::unique("thing-card");
    let mut watch: Watch = ctx.data(|data| data.get_temp(slot)).unwrap_or_default();
    let hover = row.contains_pointer() && ui.is_rect_visible(row.rect);
    let focus = row.has_focus();
    let involved = hover
        || focus
        || watch.quiet == Some(row.id)
        || [watch.pending, watch.open]
            .iter()
            .any(|held| held.is_some_and(|held| held.row == row.id));
    if !involved {
        return None;
    }
    let open = watch.open.is_some_and(|held| held.row == row.id);
    let buttons: Vec<Id> = ctx
        .data(|data| data.get_temp(buttons_slot()))
        .unwrap_or_default();
    let focused = ctx.memory(|memory| memory.focused());
    let over_card = open
        && ctx
            .pointer_latest_pos()
            .zip(watch.area)
            .is_some_and(|(pointer, area)| area.contains(pointer));
    let (scrolled, dragging, pressed, now) = ctx.input(|input| {
        (
            input.smooth_scroll_delta != Vec2::ZERO,
            input.pointer.is_decidedly_dragging(),
            input.pointer.any_down(),
            input.time,
        )
    });
    let escape =
        open && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    let verdict = step(
        &mut watch,
        Signals {
            row: row.id,
            rect: row.rect,
            hover: hover || over_card,
            focus,
            in_card: open && focused.is_some_and(|id| buttons.contains(&id)),
            activated: row.clicked() || row.is_pointer_button_down_on(),
            moving: (scrolled && !over_card) || dragging,
            pressed,
            escape,
            now,
            pass: ctx.cumulative_pass_nr(),
        },
    );
    let mut chosen = None;
    match verdict {
        Verdict::Shut => {}
        Verdict::Wait(rest) => {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(rest));
        }
        Verdict::Dismissed { refocus } => {
            if refocus {
                row.request_focus();
            }
            ctx.request_repaint();
        }
        Verdict::Open => {
            // Read once when the card opens; `open` says it was already showing for this row.
            let kept = slot.with("content");
            let content = match ctx.data(|data| data.get_temp::<(Id, bool, Arc<Card>)>(kept)) {
                Some((id, polish, content)) if open && id == row.id && polish == l.0 => content,
                _ => {
                    let content = Arc::new(collect(l, w, target));
                    ctx.data_mut(|data| {
                        data.insert_temp(kept, (row.id, l.0, Arc::clone(&content)));
                    });
                    content
                }
            };
            let (position, height) = place(ctx.content_rect(), row.rect, watch.size);
            let shown = egui::Area::new(slot.with("area"))
                .order(egui::Order::Foreground)
                .fixed_pos(position)
                .constrain(false)
                .show(&ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .show(ui, |ui| {
                            ui.set_width(WIDTH - FRAME);
                            egui::ScrollArea::vertical()
                                .max_height((height - FRAME).max(0.0))
                                .show(ui, |ui| card(ui, l, w, target, &content))
                                .inner
                        })
                        .inner
                });
            watch.area = Some(shown.response.rect);
            if watch.size != shown.response.rect.size() {
                watch.size = shown.response.rect.size();
                ctx.request_repaint();
            }
            // Leaving is only noticed on a repaint.
            if watch.left.is_some() {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(GRACE));
            }
            chosen = shown.inner;
        }
    }
    if let Some(action) = chosen {
        watch.open = None;
        watch.quiet = Some(row.id);
        if action == CardAction::Close {
            // A pointer user keeps the selection: focusing a tree row selects it.
            if watch.had_focus {
                row.request_focus();
            }
            chosen = None;
        }
        ctx.request_repaint();
    }
    ctx.data_mut(|data| data.insert_temp(slot, watch));
    chosen
}
