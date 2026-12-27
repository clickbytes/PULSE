//! The suggestions dropdown under the header's filter field: records of the outline and window
//! commands. Keys are taken in `handle_keys`; the field and popup are drawn in `panels::top_bar`.
use crate::theme::{HOVER, LINE, OVERLAY, SELECTED, TEXT, TEXT_3};
use crate::widgets::{kind_icon, paint_icon};
use crate::{Model, PanelAction, Region};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Key, Modifiers, Pos2, Rect, Sense, Stroke, Vec2,
};
use pulse::command::{Command, CATALOG};

const MAX_RECORDS: usize = 8;
const MAX_COMMANDS: usize = 5;
/// From this query length a command's help text is searched too; shorter queries match too much.
const HELP_FROM: usize = 4;
const MIN_WIDTH: f32 = 320.0;
/// The catalogue entries the window can run from the list.
const RUNNABLE: &[&str] = &[
    "toggle_author_filter",
    "toggle_ready_filter",
    "set_revision",
    "capture",
    "reset_layout",
    "open_projects",
    "toggle_left",
    "toggle_bottom",
    "refresh",
];

/// The words and help of a command in a second language, when the window has one.
pub(crate) type Also = fn(&str) -> Option<(&'static str, &'static str)>;

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Item {
    Record {
        id: String,
        title: String,
        kind: String,
    },
    Window {
        name: &'static str,
        help: &'static str,
        key: &'static str,
    },
    /// A DevTool command (debug builds only, `devtool::COMMANDS`).
    Dev {
        name: &'static str,
        help: &'static str,
    },
}

#[derive(Default)]
pub(crate) struct Suggest {
    /// The popup as drawn last frame; empty when closed.
    pub(crate) items: Vec<Item>,
    pub(crate) selected: Option<usize>,
    /// Set by Enter on a selected item; run when the field is drawn.
    chosen: Option<usize>,
    /// The choice was made with Shift+Enter: open the record in its own tab.
    chosen_tab: bool,
    query: String,
    context: Option<(pulse::view::RevSpec, Option<std::path::PathBuf>)>,
    field: Option<egui::Id>,
    rect: Option<Rect>,
}

fn items(m: &Model, also: Also) -> Vec<Item> {
    let q = m.filter_text.trim().to_lowercase();
    if q.is_empty() {
        return vec![];
    }
    let mut out = Vec::new();
    if let Some((rev, Ok(o))) = &m.outline {
        if *rev == m.ui.revision {
            out.extend(
                o.groups
                    .iter()
                    .flat_map(|g| g.items.iter().map(move |i| (g, i)))
                    .filter(|(_, i)| {
                        i.id.to_lowercase().contains(&q) || i.title.to_lowercase().contains(&q)
                    })
                    .take(MAX_RECORDS)
                    .map(|(g, i)| Item::Record {
                        id: i.id.clone(),
                        title: i.title.clone(),
                        kind: g.kind.clone(),
                    }),
            );
        }
    }
    out.extend(
        CATALOG
            .iter()
            .filter(|c| RUNNABLE.contains(&c.name))
            .filter(|c| {
                c.name.replace('_', " ").contains(&q)
                    || c.name.contains(&q)
                    || (q.len() >= HELP_FROM && c.help.to_lowercase().contains(&q))
                    || also(c.name).is_some_and(|(words, help)| {
                        words.to_lowercase().contains(&q)
                            || (q.len() >= HELP_FROM && help.to_lowercase().contains(&q))
                    })
            })
            .take(MAX_COMMANDS)
            .map(|c| Item::Window {
                name: c.name,
                help: c.help,
                key: c.key,
            }),
    );
    if crate::devtool::enabled() {
        out.extend(
            crate::devtool::COMMANDS
                .iter()
                .filter(|(name, help)| {
                    name.contains(&q) || (q.len() >= HELP_FROM && help.to_lowercase().contains(&q))
                })
                .map(|&(name, help)| Item::Dev { name, help }),
        );
    }
    out
}

/// Takes Up, Down and (with an item selected) Enter while the popup is open. Esc is left alone:
/// it drops the field's focus as before, which closes the popup.
pub(crate) fn keys(ctx: &egui::Context, m: &mut Model) {
    let s = &mut m.suggest;
    let n = s.items.len();
    let focused = s.field.is_some() && ctx.memory(|mem| mem.focused()) == s.field;
    if !focused || m.open_dialog || m.picker_open || m.help_open {
        return;
    }
    if n == 0 {
        // With no highlighted suggestion, Enter is the ordinary filter/select action in panels.
        if ctx.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift) {
            m.suggest_filter_before = None;
        }
        return;
    }
    ctx.input_mut(|i| {
        if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
            s.selected = Some(s.selected.map_or(0, |x| (x + 1).min(n - 1)));
        }
        if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
            s.selected = s.selected.and_then(|x| x.checked_sub(1));
        }
        if s.selected.is_some() && i.consume_key(Modifiers::SHIFT, Key::Enter) {
            s.chosen = s.selected;
            s.chosen_tab = true;
        }
        if s.selected.is_some() && i.consume_key(Modifiers::NONE, Key::Enter) {
            s.chosen = s.selected;
        }
    });
    if s.selected.is_none() && ctx.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift) {
        // Commit the typed value using the existing filter Enter handling in panels.rs.
        m.suggest_filter_before = None;
    }
}

/// Restores the Queue filter saved when Ctrl+K opened suggestion search.
pub(crate) fn restore_filter(m: &mut Model, out: &mut Vec<Command>) {
    if let Some(filter) = m.suggest_filter_before.take() {
        m.filter_text = filter.clone();
        out.push(Command::SetFilterText(filter));
    }
}

pub(crate) fn run(m: &mut Model, item: Item, in_tab: bool, out: &mut Vec<Command>) {
    match item {
        Item::Record { id, .. } if in_tab => {
            // Shift+Enter: the record gets a tab; the selection stays and the typed text goes.
            if m.suggest_filter_before.is_some() {
                restore_filter(m, out);
            } else {
                out.push(Command::SetFilterText(String::new()));
            }
            m.request(PanelAction::OpenRecord(id));
        }
        Item::Record { id, .. } => {
            // Ordinary Enter/click keeps the established select-and-clear rules.
            m.suggest_filter_before = None;
            let in_rows = matches!(m.queue_view(),
                Some(Ok(q)) if q.rows.iter().any(|r| r.id == id));
            out.push(Command::Select(id));
            if !in_rows {
                out.push(Command::SetFilterText(String::new()));
            } else {
                out.push(Command::SetFilterText(m.filter_text.clone()));
            }
        }
        Item::Window { name, .. } => {
            // The text was a command search, not a filter for the queue.
            if m.suggest_filter_before.is_some() {
                restore_filter(m, out);
            } else {
                out.push(Command::SetFilterText(String::new()));
            }
            match name {
                "toggle_author_filter" => out.push(Command::ToggleAuthorFilter),
                "toggle_ready_filter" => out.push(Command::ToggleReadyFilter),
                "capture" => out.push(Command::Capture),
                "reset_layout" => out.push(Command::ResetLayout),
                "set_revision" => {
                    m.picker_open = true;
                    m.focus_rev = true;
                }
                "open_projects" => {
                    m.open_dialog = true;
                    m.focus_open = true;
                    m.rescan_projects();
                }
                "toggle_left" => m.request(PanelAction::ToggleRegion(Region::Left)),
                "toggle_bottom" => m.request(PanelAction::ToggleRegion(Region::Bottom)),
                "refresh" => m.request(PanelAction::Refresh),
                _ => {}
            }
        }
        Item::Dev { name, .. } => {
            if m.suggest_filter_before.is_some() {
                restore_filter(m, out);
            } else {
                out.push(Command::SetFilterText(String::new()));
            }
            m.devtool.pending = Some(name);
        }
    }
}

/// One frame of the list for the field `field`, without drawing: the list is brought up to date and
/// the item chosen by the keys is returned. `active` says the field is in use.
pub(crate) fn track(
    m: &mut Model,
    field: egui::Id,
    active: bool,
    also: Also,
) -> Option<(Item, bool)> {
    m.suggest.field = Some(field);
    let context = (m.ui.revision.clone(), m.repo.clone());
    let current_items = if active { items(m, also) } else { Vec::new() };
    let context_changed = m.suggest.context.as_ref() != Some(&context);
    let items_changed = m.suggest.items != current_items;
    let query_changed = m.suggest.query != m.filter_text;
    if query_changed || context_changed || items_changed {
        m.suggest.query = m.filter_text.clone();
        m.suggest.selected = None;
        // A selected index cannot safely refer into a changed query or result list.
        m.suggest.chosen = None;
        m.suggest.chosen_tab = false;
    }
    if context_changed && m.suggest.context.is_some() {
        // A prior filter belongs to the old project/revision; do not restore it into this context.
        m.suggest_filter_before = None;
    }
    m.suggest.context = Some(context);
    if let Some(i) = m.suggest.chosen.take() {
        if let Some(item) = m.suggest.items.get(i).cloned() {
            let in_tab = std::mem::take(&mut m.suggest.chosen_tab);
            close(m);
            return Some((item, in_tab));
        }
    }
    if current_items.is_empty() {
        close(m);
        if !active {
            // A plain blur keeps the live filter the user has typed; only Escape cancels it.
            m.suggest_filter_before = None;
        }
        return None;
    }
    m.suggest.selected = m.suggest.selected.filter(|i| *i < current_items.len());
    m.suggest.items = current_items;
    None
}

/// Draws the popup under `field` (the painted box) for the text editor `edit`.
pub(crate) fn show(
    ctx: &egui::Context,
    m: &mut Model,
    edit: &egui::Response,
    field: Rect,
    out: &mut Vec<Command>,
) {
    // A press on the popup takes the field's focus; the popup stays until the click is read.
    let on_popup = m.suggest.rect.is_some_and(|r| {
        ctx.input(|i| {
            (i.pointer.any_down() || i.pointer.any_released())
                && i.pointer.interact_pos().is_some_and(|p| r.contains(p))
        })
    });
    // Ctrl+K requests field focus before the TextEdit receives it later in this same panel draw.
    // Keep the search snapshot through that one-frame handoff.
    let active = edit.has_focus() || on_popup || m.suggest.chosen.is_some() || m.focus_filter;
    if let Some((item, in_tab)) = track(m, edit.id, active, |_| None) {
        edit.surrender_focus();
        run(m, item, in_tab, out);
        return;
    }
    if m.suggest.items.is_empty() {
        return;
    }
    let list = m.suggest.items.clone();
    let screen = ctx.content_rect();
    let width = field.width().max(MIN_WIDTH).min(screen.width() - 16.0);
    let x = field
        .left()
        .min(screen.right() - width - 8.0)
        .max(screen.left() + 8.0);
    let mut clicked = None;
    let area = egui::Area::new(egui::Id::unique("suggestions"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::new(x, field.bottom() + 4.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(OVERLAY())
                .stroke(Stroke::new(1.0, LINE()))
                .corner_radius(CornerRadius::same(crate::theme::radius::POPUP()))
                .inner_margin(egui::Margin::same(4))
                .shadow(ui.visuals().popup_shadow)
                .show(ui, |ui| {
                    ui.set_width(width - 10.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (i, item) in list.iter().enumerate() {
                        if row(ui, item, m.suggest.selected == Some(i)).clicked() {
                            clicked = Some(i);
                        }
                    }
                });
        });
    m.suggest.rect = Some(area.response.rect);
    if let Some(item) = clicked.and_then(|i| m.suggest.items.get(i).cloned()) {
        close(m);
        edit.surrender_focus();
        run(m, item, false, out);
        ctx.request_repaint();
    }
}

pub(crate) fn close(m: &mut Model) {
    m.suggest.items.clear();
    m.suggest.selected = None;
    m.suggest.rect = None;
}

/// One line of text cut at `width`; returns the width it took.
fn text(ui: &egui::Ui, at: Pos2, width: f32, s: &str, font: FontId, color: Color32) -> f32 {
    let job = egui::text::LayoutJob {
        wrap: egui::text::TextWrapping::truncate_at_width(width.max(0.0)),
        ..egui::text::LayoutJob::single_section(
            s.to_string(),
            egui::TextFormat::simple(font, color),
        )
    };
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let size = g.size();
    ui.painter()
        .galley(Pos2::new(at.x, at.y - size.y / 2.0), g, color);
    size.x
}

fn row(ui: &mut egui::Ui, item: &Item, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), crate::theme::size::ROW()),
        Sense::click(),
    );
    if selected || resp.hovered() {
        let fill = if selected { SELECTED() } else { HOVER() };
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(crate::theme::radius::WIDGET()),
            fill,
        );
    }
    let strong = TEXT();
    let y = rect.center().y;
    let medium = crate::fonts::font(crate::fonts::Role::Body);
    let plain = FontId::proportional(crate::theme::size::BODY());
    let icon = Rect::from_center_size(Pos2::new(rect.left() + 14.0, y), Vec2::splat(15.0));
    let mut x = rect.left() + 30.0;
    let mut right = rect.right() - 8.0;
    let label = match item {
        Item::Record { id, title, kind } => {
            // The look of `widgets::id_label` and `record_row`: the kind's colour on the icon, the
            // id neutral, the title muted.
            let color = crate::panels::kind_color(kind);
            paint_icon(ui, kind_icon(kind), icon, color);
            let font = crate::fonts::id();
            x += text(ui, Pos2::new(x, y), right - x, id, font, TEXT()) + 8.0;
            text(ui, Pos2::new(x, y), right - x, title, plain, TEXT_3());
            format!("Suggestion {id}")
        }
        Item::Window { name, help, key } => {
            // No glyph for a command: its name starts in the column the record ids start in.
            let g = ui
                .painter()
                .layout_no_wrap(key.to_string(), plain.clone(), TEXT_3());
            right -= g.size().x;
            ui.painter()
                .galley(Pos2::new(right, y - g.size().y / 2.0), g, TEXT_3());
            right -= 8.0;
            let words = name.replace('_', " ");
            x += text(ui, Pos2::new(x, y), right - x, &words, medium, strong) + 8.0;
            text(ui, Pos2::new(x, y), right - x, help, plain, TEXT_3());
            format!("Command {words}")
        }
        Item::Dev { name, help } => {
            x += text(ui, Pos2::new(x, y), right - x, name, medium, strong) + 8.0;
            text(ui, Pos2::new(x, y), right - x, help, plain, TEXT_3());
            format!("Command {name}")
        }
    };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
    resp
}
