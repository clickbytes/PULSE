//! The pages in the middle: the strip of tabs, the path under it, Back and Forward, and a second
//! page beside the first.
mod document;

pub(super) use document::kind_name;

use super::{records::kind_ink, Cx};
use crate::{
    icons::Icon,
    solution::{
        board::region,
        look::{self, breadcrumb, editor_group, editor_tab, Ink},
        widgets::Lang,
        workbench_layout,
    },
    theme, Model, PanelAction, Tab, TabId,
};
use eframe::egui::{self, Key, Modifiers, Ui};
use std::path::PathBuf;

/// Not saved: after a restart the tabs come back, the history and the second page do not.
#[derive(Default)]
pub(super) struct State {
    repo: Option<PathBuf>,
    /// The page that was in front when the history was last brought up to date.
    seen: Option<TabId>,
    back: Vec<TabId>,
    forward: Vec<TabId>,
    /// The page of the split that does not have the keys; the one that has them is in front.
    split: Option<TabId>,
    /// The page with the keys stands on the right.
    keys_right: bool,
}

/// `relations` draws the relations page, which is a part of its own.
pub(super) fn show(
    ui: &mut Ui,
    state: &mut State,
    cx: &mut Cx<'_>,
    relations: &mut dyn FnMut(&mut Ui, &mut Cx<'_>),
) {
    let pages = cx.pages;
    follow(state, cx);
    keys(ui, state, cx);
    if state
        .split
        .as_ref()
        .is_some_and(|tab| !pages.open.contains(tab))
    {
        state.split = None;
    }
    // The same region with and without a split, so that the left page keeps its scroll.
    let area = ui.available_rect_before_wrap();
    let Some(other) = state.split.clone().filter(|_| wide(ui.ctx())) else {
        let mut main = region(ui, "repo-first", area, egui::Vec2::ZERO);
        first(&mut main, state, cx, pages.active.as_ref(), true, relations);
        return;
    };
    let middle = area.center().x;
    let left = area.with_max_x(middle - 0.5);
    let right = area.with_min_x(middle + 0.5);
    let keys_right = state.keys_right;
    let (on_left, on_right) = if keys_right {
        (Some(other.clone()), pages.active.clone())
    } else {
        (pages.active.clone(), Some(other.clone()))
    };
    // A click in the page without the keys gives them to it; neither page moves. Asked before
    // drawing, so that whatever the click also does there comes after.
    let pressed = ui.input(|i| i.pointer.any_click())
        && ui.rect_contains_pointer(if keys_right { left } else { right });
    if pressed {
        hand_over(state, cx, &other);
    }
    // The relations page keeps one state, so it is drawn once a frame.
    let both = on_left.iter().chain(&on_right).all(|t| t.record.is_none());
    let mut main = region(ui, "repo-first", left, egui::Vec2::ZERO);
    let shown = on_left.as_ref().filter(|_| !(both && keys_right));
    first(&mut main, state, cx, shown, !keys_right, relations);
    ui.painter().vline(
        right.left() - 0.5,
        right.y_range(),
        egui::Stroke::new(1.0, theme::LINE()),
    );
    let mut beside = region(ui, "repo-beside", right, egui::Vec2::ZERO);
    if let Some(tab) = &on_right {
        let hidden = both && !keys_right;
        let asked = second(&mut beside, cx, tab, keys_right, hidden, relations);
        match asked {
            Some(Asked::Keys) if !pressed => hand_over(state, cx, &other),
            // The left page is the one that stays.
            Some(Asked::Close) => {
                state.split = None;
                if let Some(tab) = on_left {
                    state.seen = Some(tab.clone());
                    cx.acts.push(PanelAction::Activate(tab));
                }
                ui.ctx().request_repaint();
            }
            _ => {}
        }
    }
}

/// What the head of the right page was asked for.
enum Asked {
    Keys,
    Close,
}

/// The page without the keys comes to the front and the other one steps back, each on its side.
fn hand_over(state: &mut State, cx: &mut Cx<'_>, to: &TabId) {
    state.split = cx.pages.active.clone();
    state.keys_right = !state.keys_right;
    // Changing sides is not a step for Back.
    state.seen = Some(to.clone());
    cx.acts.push(PanelAction::Activate(to.clone()));
}

/// A narrow window shows one page; the second one waits for a wider window.
fn wide(ctx: &egui::Context) -> bool {
    ctx.content_rect().width() >= workbench_layout::NARROW
}

/// Another page in front than last time is a step that Back can undo.
fn follow(state: &mut State, cx: &Cx<'_>) {
    if state.repo != cx.m.repo {
        *state = State {
            repo: cx.m.repo.clone(),
            seen: cx.pages.active.clone(),
            ..State::default()
        };
    } else if state.seen != cx.pages.active {
        if let Some(from) = state.seen.take() {
            state.back.push(from);
            state.forward.clear();
        }
        state.seen = cx.pages.active.clone();
        // A page closed as the last one and opened again is no step.
        if state.seen.is_some() && state.back.last() == state.seen.as_ref() {
            state.back.pop();
        }
    }
}

fn step(state: &mut State, forward: bool, cx: &mut Cx<'_>) {
    let (from_list, to_list) = if forward {
        (&mut state.forward, &mut state.back)
    } else {
        (&mut state.back, &mut state.forward)
    };
    let Some(to) = from_list.pop() else {
        return;
    };
    if let Some(from) = state.seen.replace(to.clone()) {
        to_list.push(from);
    }
    // Opening, not only activating, so that Back also returns to a page that was closed.
    let action = match to.record.clone() {
        Some(id) => PanelAction::OpenRecord(id),
        None if cx.pages.open.contains(&to) => PanelAction::Activate(to),
        None => PanelAction::FocusTab(Tab::Relations),
    };
    cx.acts.push(action);
}

fn toggle_split(state: &mut State, active: Option<&TabId>) {
    state.keys_right = false;
    state.split = match state.split {
        Some(_) => None,
        None => active.cloned(),
    };
}

/// Alt+Left, Alt+Right and Ctrl+\. Ctrl+W is the window's own key.
fn keys(ui: &Ui, state: &mut State, cx: &mut Cx<'_>) {
    let ctx = ui.ctx();
    let dialog = cx.m.open_dialog || cx.m.picker_open || cx.m.help_open || cx.m.search_open;
    if ctx.text_edit_focused() || dialog {
        return;
    }
    let (back, forward, split) = ctx.input_mut(|i| {
        (
            i.consume_key(Modifiers::ALT, Key::ArrowLeft),
            i.consume_key(Modifiers::ALT, Key::ArrowRight),
            i.consume_key(Modifiers::COMMAND, Key::Backslash),
        )
    });
    if back {
        step(state, false, cx);
    }
    if forward {
        step(state, true, cx);
    }
    if split && wide(ctx) {
        toggle_split(state, cx.pages.active.as_ref());
        ctx.request_repaint();
    }
}

/// The kind of a record, also while its page is still being read.
fn kind_of(m: &Model, id: &str) -> Option<String> {
    m.record_kind(id)
        .or_else(|| {
            let Some(Ok(queue)) = m.queue_view() else {
                return None;
            };
            queue
                .rows
                .iter()
                .find(|row| row.id == id)
                .map(|row| row.kind.clone())
        })
        .or_else(|| match &m.inspector {
            Some((_, Ok(i))) if i.id == id => i.kind.clone(),
            _ => None,
        })
}

fn sign(m: &Model, tab: &TabId) -> (Icon, Ink) {
    let Some(id) = &tab.record else {
        return (tab.kind.icon(), Ink::Other);
    };
    match kind_of(m, id) {
        Some(kind) => (crate::widgets::kind_icon(&kind), kind_ink(&kind)),
        None => (Icon::Inspector, Ink::Muted),
    }
}

/// As the research window's strip: scrolls to the tab in front when that tab or the width of the
/// strip changes; after that the wheel may move the strip away from it.
fn bring_into_view(ui: &Ui, tab: &egui::Response) {
    let key = egui::Id::unique("repo-tab-in-front");
    let now = (tab.id, ui.clip_rect().width().round() as i32);
    if ui.data(|data| data.get_temp(key)) != Some(now) {
        ui.data_mut(|data| data.insert_temp(key, now));
        tab.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
}

fn strip(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>, shown: Option<&TabId>, keys: bool) {
    let (l, pages) = (cx.l, cx.pages);
    let m = &*cx.m;
    let acts = &mut *cx.acts;
    let can_back = !state.back.is_empty();
    let can_forward = !state.forward.is_empty();
    let room = wide(ui.ctx());
    let split_on = room && state.split.is_some();
    let ((), (back, forward, split)) = editor_group::top(
        ui,
        "repo-editor",
        |ui| {
            for tab in &pages.open {
                let (icon, ink) = sign(m, tab);
                let title = super::tab_name(l, tab);
                let close = format!("{} {title}", l.t("Close", "Zamknij"));
                let drawn = editor_tab::show(
                    ui,
                    egui::Id::unique(("repo-tab", tab.record.clone())),
                    &editor_tab::Tab {
                        icon,
                        ink,
                        label: title,
                        name: title,
                        on: shown == Some(tab),
                        focused_group: keys,
                        choose: true,
                        close: Some(&close),
                    },
                );
                if shown == Some(tab) {
                    bring_into_view(ui, &drawn.response);
                }
                if drawn.response.clicked() {
                    acts.push(PanelAction::Activate(tab.clone()));
                }
                if drawn.close.is_some_and(|close| close.clicked()) {
                    acts.push(PanelAction::CloseTab(tab.clone()));
                }
            }
        },
        |ui| {
            let back = ui
                .add_enabled_ui(can_back, |ui| {
                    let name = l.t("Back", "Wstecz");
                    editor_group::tool(ui, Icon::Back, name, "Alt+←", false)
                })
                .inner;
            let forward = ui
                .add_enabled_ui(can_forward, |ui| {
                    let name = l.t("Forward", "Dalej");
                    editor_group::tool(ui, Icon::Forward, name, "Alt+→", false)
                })
                .inner;
            let name = l.t("Split", "Podziel");
            let split = ui
                .add_enabled_ui(room, |ui| {
                    editor_group::tool(ui, Icon::Inspector, name, "Ctrl+\\", split_on)
                })
                .inner;
            (back.clicked(), forward.clicked(), split.clicked())
        },
    );
    if back {
        step(state, false, cx);
    }
    if forward {
        step(state, true, cx);
    }
    if split {
        toggle_split(state, pages.active.as_ref());
        ui.ctx().request_repaint();
    }
}

/// The way to the selected record, then the document or the relations that have the keyboard.
fn path(l: Lang, m: &Model, focused: &TabId) -> String {
    let mut path = match &m.ui.selected {
        Some(id) => match kind_of(m, id) {
            Some(kind) => format!("{} › {id}", document::kind_name(l, &kind)),
            None => id.clone(),
        },
        None => l.t("Queue", "Kolejka").to_owned(),
    };
    if let Some(id) = &focused.record {
        path.push_str(&format!("   {} · {id}", l.t("Document", "Dokument")));
    } else if focused.kind == Tab::Relations {
        if let Some(id) = m.graph_id() {
            path.push_str(&format!("   {} · {id}", l.t("Relations", "Powiązania")));
        }
    }
    path
}

/// The left page, under the strip and the path.
fn first(
    ui: &mut Ui,
    state: &mut State,
    cx: &mut Cx<'_>,
    shown: Option<&TabId>,
    keys: bool,
    relations: &mut dyn FnMut(&mut Ui, &mut Cx<'_>),
) {
    let l = cx.l;
    strip(ui, state, cx, shown, keys);
    breadcrumb::show(ui, &path(l, cx.m, cx.focused), None);
    match shown {
        Some(tab) => page(ui, cx, tab, relations),
        None if !keys => taken(ui, l),
        None => {
            look::empty(
                ui,
                l.t(
                    "Double-click a record to open it.",
                    "Kliknij rekord dwukrotnie, aby go otworzyć.",
                ),
            );
        }
    }
}

/// What stands where the relations page would be drawn a second time.
fn taken(ui: &mut Ui, l: Lang) {
    look::empty(
        ui,
        l.t(
            "Relations is shown on the other side.",
            "Powiązania są pokazane po drugiej stronie.",
        ),
    );
}

fn second(
    ui: &mut Ui,
    cx: &mut Cx<'_>,
    tab: &TabId,
    keys: bool,
    hidden: bool,
    relations: &mut dyn FnMut(&mut Ui, &mut Cx<'_>),
) -> Option<Asked> {
    let l = cx.l;
    let (icon, ink) = sign(cx.m, tab);
    let title = super::tab_name(l, tab);
    let mut asked = None;
    editor_group::top(
        ui,
        "repo-split",
        |ui| {
            editor_tab::show(
                ui,
                egui::Id::unique(("repo-tab", "split")),
                &editor_tab::Tab {
                    icon,
                    ink,
                    label: title,
                    name: title,
                    on: true,
                    focused_group: keys,
                    choose: false,
                    close: None,
                },
            );
        },
        |_| {},
    );
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.add_space(8.0);
        let activate = l.t("Make active", "Przejdź do tej strony");
        if editor_group::word(ui, activate, !keys).clicked() {
            asked = Some(Asked::Keys);
        }
        let close = l.t("Close split", "Zamknij podział");
        if editor_group::word(ui, close, true).clicked() {
            asked = Some(Asked::Close);
        }
    });
    if hidden {
        taken(ui, l);
    } else {
        page(ui, cx, tab, relations);
    }
    asked
}

fn page(
    ui: &mut Ui,
    cx: &mut Cx<'_>,
    tab: &TabId,
    relations: &mut dyn FnMut(&mut Ui, &mut Cx<'_>),
) {
    ui.push_id(("repo-body", tab.record.clone()), |ui| match &tab.record {
        Some(id) => document::show(ui, cx, id),
        None => super::body(ui, |ui| relations(ui, cx)),
    });
}
