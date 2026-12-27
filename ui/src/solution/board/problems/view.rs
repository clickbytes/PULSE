//! The panel: two families, the chosen row, its keys and its actions.
use super::actions::actions_popup;
use super::*;
use crate::solution::look::{
    self,
    problem_row::{self, problem_row, ProblemRow},
    row_parts::Badge,
    segmented_in_head,
    sign::Sign,
    Ink,
};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    sync::Arc,
};

const PANEL: Panel = Panel::Problems;

#[derive(Clone, Default)]
pub(super) struct PanelState {
    pub(super) chosen: Option<String>,
    pub(super) menu: bool,
    /// The actions under "More" are listed.
    pub(super) more: bool,
    this_project: bool,
    focus: Option<String>,
    /// The chosen row that was last scrolled into view with its explanation.
    shown: Option<String>,
    pub(super) error: Option<(String, String)>,
    /// The row that opened a page, so Back returns to it.
    pub(super) opened: Option<(String, Page)>,
    /// The head of a group takes the focus when its row is gone.
    pub(super) head: Option<Family>,
}

/// Room kept in the chosen row for the sign that opens "What you can do", and its size.
const TAIL: f32 = 24.0;
const ACTION: f32 = 18.0;
/// `.panel-section`: 22 px high, and 2 px under the rows of the group before it.
const SECTION: f32 = 22.0;
const SECTION_GAP: f32 = 2.0;
/// Between the sentences under the list.
const NOTES_GAP: f32 = 4.0;

/// What the rows were made from. The language is part of it because the rows hold sentences.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::solution::board) struct Made {
    workspace: (usize, String, String),
    tasks: Option<(usize, u64)>,
    compared: bool,
    polish: bool,
}

/// The staleness is not part of it: it follows from the workspace and the tasks.
pub(in crate::solution::board) fn made(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    l: Lang,
) -> Made {
    // The store only appends attempts and fills in the last one.
    let state = |tasks: &[Task]| {
        let mut hasher = DefaultHasher::new();
        for task in tasks {
            (&task.id, task.target.hash()).hash(&mut hasher);
            for attempt in &task.attempts {
                (
                    &attempt.id,
                    attempt.observation.is_some(),
                    attempt.finding.as_ref().map(|finding| &finding.id),
                    attempt.assessment.as_ref().map(|assessment| &assessment.id),
                )
                    .hash(&mut hasher);
            }
        }
        (tasks.as_ptr() as usize, hasher.finish())
    };
    Made {
        // The address alone can be reused by a later read.
        workspace: (
            std::ptr::from_ref(w) as usize,
            w.receipt.session.clone(),
            w.receipt.manifest_hash.clone(),
        ),
        tasks: tasks.map(state),
        compared: staleness.is_some(),
        polish: l.0,
    }
}

#[derive(Clone)]
struct Cached {
    made: Made,
    rows: Arc<Vec<Row>>,
}

/// The rows of this read, collected once and shared by everything that lists or counts them.
pub(in crate::solution::board) fn cached(
    ui: &Ui,
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    l: Lang,
) -> Arc<Vec<Row>> {
    let made = made(w, tasks, staleness, l);
    let id = egui::Id::unique("workbench-problem-rows");
    if let Some(kept) = ui
        .data(|data| data.get_temp::<Cached>(id))
        .filter(|kept| kept.made == made)
    {
        return kept.rows;
    }
    let rows = Arc::new(collect(w, tasks, staleness, l));
    let kept = Cached {
        made,
        rows: rows.clone(),
    };
    ui.data_mut(|data| data.insert_temp(id, kept));
    rows
}

fn scope_key(w: &SolutionView) -> egui::Id {
    egui::Id::unique((
        "workbench-problems-scope",
        &w.manifest.lab_id,
        &w.manifest.solution_id,
    ))
}

/// Which rows the panel lists; it stands in the head of the panel.
pub(in crate::solution::board) fn scope_switch(ui: &mut Ui, l: Lang, w: &SolutionView) {
    let key = scope_key(w);
    let this_project: bool = ui.data(|data| data.get_temp(key)).unwrap_or(false);
    let options = [
        l.t("Whole lab", "Cały lab"),
        l.t("This project", "Ten projekt"),
    ];
    if let Some(chosen) = segmented_in_head(ui, &options, usize::from(this_project)) {
        ui.data_mut(|data| data.insert_temp(key, chosen == 1));
        ui.ctx().request_repaint();
    }
    ui.add_space(6.);
}

pub(in crate::solution::board) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let (l, w) = (b.l, b.w);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let rows = cached(ui, w, tasks, b.staleness, l);
    let key = egui::Id::unique((
        "workbench-problems",
        &w.manifest.lab_id,
        &w.manifest.solution_id,
    ));
    let mut state: PanelState = ui.data(|data| data.get_temp(key)).unwrap_or_default();
    state.this_project = ui.data(|data| data.get_temp(scope_key(w))).unwrap_or(false);
    if ui
        .data_mut(|data| data.remove_temp::<bool>(egui::Id::unique(FIX)))
        .is_some()
    {
        if !rows
            .iter()
            .any(|row| state.chosen.as_ref() == Some(&row.id))
        {
            // The first row of the panel: the decisions stand first.
            let decision = rows.iter().find(|row| row.family == Family::Decision);
            state.chosen = decision.or(rows.first()).map(|row| row.id.clone());
        }
        state.menu = true;
        state.focus = state.chosen.clone();
    }
    let mut order = Vec::new();
    let mut step = None;
    // The heads of the groups and the rows reach the edges of the panel and touch each other.
    ui.spacing_mut().item_spacing.y = 0.0;
    // What asks for a decision is in sight when the panel is opened.
    let lists = [Family::Decision, Family::Record].map(|family| {
        let list: Vec<&Row> = rows
            .iter()
            .filter(|row| row.family == family)
            .filter(|row| {
                !state.this_project
                    || row.projects.is_empty()
                    || !row.projects.is_disjoint(&b.scope)
            })
            .collect();
        (family, list)
    });
    // What holds for more than one list is said once, over the first of them.
    let of_panel = Origins::of_panel(&lists.each_ref().map(|(_, list)| Origins::of(list)));
    if let Some(words) = of_panel {
        look::stack::words(ui, |ui| ui.weak(words.sentence(l)));
    }
    for (family, list) in lists {
        let total = rows.iter().filter(|row| row.family == family).count();
        order.extend(list.iter().map(|row| row.id.clone()));
        let focus = state.head == Some(family);
        if focus {
            state.head = None;
        }
        // Where a row comes from is said once for its list, in its head when there is room. A
        // mark stands only on the few rows that differ from the rest.
        let origin = Origins::of(&list);
        let said = origin
            .needs_saying()
            .filter(|_| of_panel.is_none())
            .map(|origin| origin.in_group(l));
        let first = family == Family::Decision;
        let in_head = heading(ui, l, family, list.len(), said, focus, first);
        if total == 0 {
            look::stack::words(ui, |ui| {
                ui.label(match family {
                    Family::Record => l.t(
                        "No source issues in this read",
                        "Brak problemów ze źródłami w tym odczycie",
                    ),
                    Family::Decision => l.t(
                        "Nothing in this read waits for a decision. That does not show the claims hold.",
                        "W tym odczycie nic nie czeka na decyzję. To nie dowodzi, że tezy są prawdziwe.",
                    ),
                })
            });
        } else if list.is_empty() {
            look::stack::words(ui, |ui| {
                ui.weak(l.t("None for this project", "Brak dla tego projektu"))
            });
        }
        if let Some(words) = said.filter(|_| !in_head) {
            look::stack::words(ui, |ui| ui.weak(words));
        }
        let pager = ("problems", family);
        if let Some(rank) = list
            .iter()
            .position(|row| state.focus.as_ref() == Some(&row.id))
        {
            widgets::show_item(ui, pager, rank);
        }
        for row in &list[widgets::page(ui, l, pager, list.len())] {
            let marked = origin == Origins::Few && row.declared;
            let moved = ui.push_id(&row.id, |ui| draw_row(b, ui, row, marked, &mut state));
            step = step.or(moved.inner.map(|by| (row.id.clone(), by)));
        }
    }
    if let Some((from, by)) = step {
        if let Some(at) = order.iter().position(|id| *id == from) {
            let next = at.saturating_add_signed(by).min(order.len() - 1);
            state.chosen = Some(order[next].clone());
            state.focus = state.chosen.clone();
            state.menu = false;
            ui.ctx().request_repaint();
        }
    }
    ui.add_space(NOTES_GAP);
    look::hairline(ui);
    look::stack::words(ui, |ui| {
        ui.spacing_mut().item_spacing.y = NOTES_GAP;
        if tasks.is_none() {
            ui.weak(l.t(
                "No local check database is open, so waiting local checks are not listed.",
                "Nie otwarto bazy sprawdzeń, więc czekających sprawdzeń nie ma na liście.",
            ));
        }
        ui.weak(l.t(
            "Missing information can be fixed. Things that need your decision do not go to zero: each ends in a decision with a reason.",
            "Braki można uzupełnić. Spraw do decyzji nie ubywa przez naprawę: każda kończy się decyzją z powodem.",
        ));
        let lab = Location {
            node: w.manifest.entry.clone(),
            ..Default::default()
        };
        // The last line of the list: nothing stands where its click area grows.
        let words = l.t("Inspect source details", "Sprawdź pochodzenie źródeł");
        let link = widgets::reveal_focus(ui.link(words));
        let link = look::reach(ui, link);
        b.utility_follow(link, PANEL, Page::Workspace(PageKind::Lab, lab));
    });
    ui.data_mut(|data| data.insert_temp(key, state));
}

/// Returns whether `note` stands in the head, at its right end.
fn heading(
    ui: &mut Ui,
    l: Lang,
    family: Family,
    count: usize,
    note: Option<&str>,
    focus: bool,
    first: bool,
) -> bool {
    let (label, hint) = match family {
        Family::Record => (
            l.t(
                "Missing or broken information",
                "Brakujące albo zepsute informacje",
            ),
            l.t(
                "Gaps or broken links in the written record. They can be fixed and can reach zero.",
                "Braki i zerwane odnośniki w zapisie. Można je naprawić i może nie zostać żaden.",
            ),
        ),
        Family::Decision => (
            l.t("Needs your decision", "Wymaga twojej decyzji"),
            l.t(
                "Each ends in a decision with a reason, not in a repair.",
                "Każda sprawa kończy się decyzją z powodem, a nie naprawą.",
            ),
        ),
    };
    let name = format!("{label} · {count}");
    if !first {
        ui.add_space(SECTION_GAP);
    }
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), look::tall(SECTION)),
        egui::Sense::focusable_noninteractive(),
    );
    ui.painter().rect_filled(rect, 0.0, theme::RAISED());
    if !first {
        ui.painter().hline(
            rect.x_range(),
            rect.top() + 0.5,
            egui::Stroke::new(1.0, theme::LINE()),
        );
    }
    let words = look::capitals_galley(ui, label, 11.0, 0.6, theme::TEXT_2(), rect.width() - 56.0);
    let at = egui::pos2(rect.left() + 12.0, rect.center().y - words.size().y / 2.0);
    let right = at.x + words.size().x;
    ui.painter().galley(at, words, theme::TEXT_2());
    let ink = match family {
        Family::Record => Ink::Amber,
        Family::Decision => Ink::Claim,
    };
    let badge = egui::Rect::from_center_size(
        egui::pos2(right + 18.0, rect.center().y),
        egui::vec2(20.0, 16.0),
    );
    let (ground, words) = if look::quiet() {
        (theme::LINE(), theme::TEXT_2())
    } else {
        (ink.ground(), ink.color())
    };
    ui.painter().rect_filled(badge, 8.0, ground);
    ui.painter().text(
        badge.center(),
        egui::Align2::CENTER_CENTER,
        count,
        look::font(10.0, true),
        words,
    );
    let mut said = false;
    if let Some(note) = note {
        let galley =
            ui.painter()
                .layout_no_wrap(note.to_owned(), look::font(12.0, false), theme::TEXT_3());
        let at = egui::Rect::from_min_size(
            egui::pos2(
                rect.right() - 12.0 - galley.size().x,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley.size(),
        );
        if at.left() >= badge.right() + 12.0 {
            ui.painter().galley(at.min, galley, theme::TEXT_3());
            ui.interact(at, response.id.with("origin"), egui::Sense::hover())
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, note));
            said = true;
        }
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &name));
    look::ring(ui, &response, 0);
    let response = widgets::reveal_focus(response);
    if focus {
        response.request_focus();
        response.scroll_to_me(None);
    }
    response.on_hover_text(hint);
    said
}

/// How many rows of one list rest on what is only described.
#[derive(Clone, Copy, PartialEq)]
enum Origins {
    None,
    /// Half of the rows or fewer: each of them carries a mark.
    Few,
    Most,
    All,
}

impl Origins {
    fn of(list: &[&Row]) -> Self {
        match list.iter().filter(|row| row.declared).count() {
            0 => Self::None,
            n if n == list.len() => Self::All,
            n if 2 * n <= list.len() => Self::Few,
            _ => Self::Most,
        }
    }

    /// The origins that are told in words and not by marks.
    fn needs_saying(self) -> Option<Self> {
        matches!(self, Self::Most | Self::All).then_some(self)
    }

    /// What is said once for the whole panel, when more than one list would say it.
    fn of_panel(lists: &[Self]) -> Option<Self> {
        let saying = lists.iter().filter(|list| list.needs_saying().is_some());
        if saying.count() < 2 {
            return None;
        }
        let all = lists.iter().all(|list| *list == Self::All);
        Some(if all { Self::All } else { Self::Most })
    }

    /// The sentence over the panel. It claims nothing about a row that is not only described,
    /// and not only runs are: a hypothesis, a scope or a step of the history is one too.
    fn sentence(self, l: Lang) -> &'static str {
        if self == Self::All {
            l.t(
                "All lines rest on what a history file says: PULSE has not run or checked it.",
                "Wszystkie wiersze opierają się na tym, co mówi plik historii: PULSE tego nie uruchomił ani nie sprawdził.",
            )
        } else {
            l.t(
                "Some lines rest on what a history file says: PULSE has not run or checked it. Choose a line to see which.",
                "Część wierszy opiera się na tym, co mówi plik historii: PULSE tego nie uruchomił ani nie sprawdził. Wybierz wiersz, aby zobaczyć, które to.",
            )
        }
    }

    /// The same for one list, in its head.
    fn in_group(self, l: Lang) -> &'static str {
        if self == Self::All {
            l.t(
                "Every line of this group rests on what a history file says: PULSE has not run or checked it.",
                "Każdy wiersz tej grupy opiera się na tym, co mówi plik historii: PULSE tego nie uruchomił ani nie sprawdził.",
            )
        } else {
            self.sentence(l)
        }
    }
}

fn described_only(l: Lang) -> &'static str {
    l.t(
        "From the history file: PULSE has not run or checked it.",
        "Z pliku historii: PULSE tego nie uruchomił ani nie sprawdził.",
    )
}

/// The button at the right end of the chosen row, on its first line.
fn action_sign(ui: &mut Ui, words: &str, row: &egui::Response) -> egui::Response {
    let centre = egui::pos2(
        row.rect.right() - 12.0 - ACTION / 2.0,
        row.rect.top() + problem_row::height() / 2.0,
    );
    let at = egui::Rect::from_center_size(centre, egui::vec2(ACTION, ACTION));
    let button = ui.interact(at, row.id.with("actions"), egui::Sense::click());
    if button.hovered() {
        ui.painter().rect_filled(at, 4.0, theme::LINE());
    }
    crate::icons::paint(ui, crate::icons::Icon::More, at.shrink(1.5), theme::AMBER());
    look::ring(ui, &button, 4);
    let enabled = ui.is_enabled();
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, words));
    widgets::reveal_focus(button).on_hover_text(words)
}

/// Returns how far the arrow keys asked to move from this row.
fn draw_row(
    b: &mut Board<'_>,
    ui: &mut Ui,
    row: &Row,
    marked: bool,
    state: &mut PanelState,
) -> Option<isize> {
    let l = b.l;
    let selected = state.chosen.as_ref() == Some(&row.id);
    let (sign, ink) = match row.family {
        Family::Record if row.id.starts_with("hypothesis:") => (Sign::Warning, Ink::Amber),
        Family::Record => (Sign::Info, Ink::Blue),
        Family::Decision => (Sign::Tension, Ink::Claim),
    };
    let words = l.t("What you can do", "Co można zrobić");
    let response = problem_row(
        ui,
        &ProblemRow {
            sign,
            ink,
            message: &row.title,
            place: &row.detail,
            badge: marked.then(|| Badge {
                words: l.t("only described", "tylko opisane"),
                kind: look::Origin::Declared,
            }),
            selected,
            tail: if selected { TAIL } else { 0.0 },
        },
    );
    let menu = selected.then(|| action_sign(ui, words, &response));
    if row.declared {
        // A screen reader hears it on the row itself, marked or not.
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_description(described_only(l)));
    }
    let returned = state.opened.as_ref().is_some_and(|(id, page)| {
        *id == row.id
            && b.restore_utility
                .as_ref()
                .is_some_and(|(panel, target)| *panel == PANEL && target.same_tab(page))
    });
    if returned {
        b.restore_utility = None;
        state.opened = None;
        state.focus = Some(row.id.clone());
    }
    if state.focus.as_ref() == Some(&row.id) {
        response.request_focus();
        response.scroll_to_me(None);
        state.focus = None;
    }
    let mut step = None;
    let mut open = response.double_clicked();
    if response.clicked() && !selected {
        state.menu = false;
    }
    if response.clicked() || open {
        state.chosen = Some(row.id.clone());
    }
    if response.has_focus() {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    vertical_arrows: true,
                    escape: state.menu,
                    ..Default::default()
                },
            )
        });
        let menu = state.menu;
        let (up, down, enter, escape) = ui.input_mut(|input| {
            let mut key = |key| input.consume_key(egui::Modifiers::NONE, key);
            (
                key(egui::Key::ArrowUp),
                key(egui::Key::ArrowDown),
                key(egui::Key::Enter),
                menu && key(egui::Key::Escape),
            )
        });
        step = down.then_some(1).or(up.then_some(-1));
        if enter {
            state.chosen = Some(row.id.clone());
            open = true;
        }
        if escape {
            state.menu = false;
        }
    }
    if open {
        if let Ok(page) = &row.page {
            b.page_out = Some((page.clone(), response.id));
            b.page_panel = Some(PANEL);
            state.opened = Some((row.id.clone(), page.clone()));
        }
    }
    if state.chosen.as_ref() != Some(&row.id) {
        return step;
    }
    let explanation = ui.indent("chosen", |ui| {
        // The row is one line; the chosen one shows the whole sentence.
        if !row.detail.is_empty() {
            ui.weak(&row.detail);
        }
        if row.declared {
            ui.weak(described_only(l));
        }
        ui.horizontal_wrapped(|ui| {
            let label = l.t("Open the exact place", "Otwórz dokładne miejsce");
            match &row.page {
                Ok(page) => b.utility_link(ui, PANEL, label, page.clone()),
                Err(reason) => {
                    ui.add_enabled(false, egui::Button::new(label));
                    ui.weak(reason);
                }
            }
            for (label, page) in &row.links {
                b.utility_link(ui, PANEL, label, page.clone());
            }
        });
        if let Some((_, error)) = state.error.as_ref().filter(|(id, _)| *id == row.id) {
            ui.colored_label(theme::AMBER(), error);
        }
    });
    // Once for each new choice. On the frame of a click the row chosen before may still stand
    // open above, so the scroll waits for the next one.
    if state.shown.as_ref() != Some(&row.id) {
        if selected {
            let block = response.rect.union(explanation.response.rect);
            ui.scroll_to_rect(block, None);
            state.shown = Some(row.id.clone());
        } else {
            ui.ctx().request_repaint();
        }
    }
    if let Some(button) = menu {
        actions_popup(b, ui, row, state, &button);
    }
    step
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_holds_for_two_lists_is_said_once_for_the_panel() {
        use Origins::{All, Few, Most, None as Nothing};
        assert!(Origins::of_panel(&[Most, Most]) == Some(Most));
        assert!(Origins::of_panel(&[All, Most]) == Some(Most));
        assert!(Origins::of_panel(&[All, All]) == Some(All));
        // One list says it in its own head, and marked rows need no words.
        assert!(Origins::of_panel(&[Most, Few]).is_none());
        assert!(Origins::of_panel(&[All, Nothing]).is_none());
    }
}
