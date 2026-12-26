//! The headings of the open page, for "On this page" under the tree.
//!
//! A page says `section(ui, title, icon)` right before it draws a heading. Only the first page is
//! listed: the frame wraps it in `primary`, so calls from Details or a second pane do nothing.
//!
//! ```text
//! use super::page_sections::section;            // `super::super::` one level deeper
//! section(ui, l.t("What it says", "Co mówi"), crate::icons::Icon::Evidence);
//! ui.heading(l.t("What it says", "Co mówi"));   // the heading as before
//! ```
//!
//! The title is what the list shows and what a click scrolls to: keep it unique on the page.
use super::*;
use crate::icons::Icon;
use eframe::egui::{Align, Context, Id};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Section {
    pub title: String,
    pub icon: Icon,
}

#[derive(Clone, Default)]
struct Kept {
    /// Whether any page was ever drawn: pass 0 alone does not say it.
    seen: bool,
    pass: u64,
    found: Vec<Section>,
    wanted: Option<String>,
    recording: bool,
}

fn key() -> Id {
    Id::unique("page-sections")
}

fn read(ctx: &Context) -> Kept {
    ctx.data(|data| data.get_temp(key())).unwrap_or_default()
}

fn write(ctx: &Context, kept: Kept) {
    ctx.data_mut(|data| data.insert_temp(key(), kept));
}

pub(super) fn section(ui: &mut Ui, title: &str, icon: Icon) {
    let ctx = ui.ctx().clone();
    let mut kept = read(&ctx);
    if !kept.recording || ui.is_sizing_pass() {
        return;
    }
    kept.found.push(Section {
        title: title.to_owned(),
        icon,
    });
    if kept.wanted.as_deref() == Some(title) {
        kept.wanted = None;
        ui.scroll_to_cursor(Some(Align::TOP));
    }
    write(&ctx, kept);
}

/// Draws the first page and notes its headings.
pub(super) fn primary<R>(ui: &mut Ui, page: impl FnOnce(&mut Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    let mut kept = read(&ctx);
    let before = std::mem::take(&mut kept.found);
    let stale = !kept.seen || kept.pass + 1 < ctx.cumulative_pass_nr();
    kept.seen = true;
    kept.pass = ctx.cumulative_pass_nr();
    kept.recording = true;
    write(&ctx, kept);
    let drawn = page(ui);
    let mut kept = read(&ctx);
    kept.recording = false;
    kept.wanted = None;
    // The list was drawn before the page: draw again when the page turned out different, or
    // when it only now is known to have no parts.
    if (stale && kept.found.is_empty()) || kept.found != before {
        ctx.request_repaint();
    }
    write(&ctx, kept);
    drawn
}

/// The headings of the page as last drawn; none when no page was drawn in this frame or the last.
pub(super) fn list(ctx: &Context) -> Vec<Section> {
    let kept = read(ctx);
    if kept.pass + 1 < ctx.cumulative_pass_nr() {
        return Vec::new();
    }
    kept.found
}

/// The headings of the page drawn last, however long ago.
pub(super) fn last(ctx: &Context) -> Vec<Section> {
    read(ctx).found
}

/// Whether a page was drawn in this frame or the last, so that an empty list means no parts.
pub(super) fn drawn(ctx: &Context) -> bool {
    let kept = read(ctx);
    kept.seen && kept.pass + 1 >= ctx.cumulative_pass_nr()
}

/// Scrolls the page to this heading when it is next drawn.
pub(super) fn go(ctx: &Context, title: &str) {
    let mut kept = read(ctx);
    kept.wanted = Some(title.to_owned());
    write(ctx, kept);
    ctx.request_repaint();
}
