//! The panel: two families, the chosen row, its keys and its actions.
use super::*;
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    sync::Arc,
};

const PANEL: Panel = Panel::Problems;
const ACTOR: &str = "workbench-actor";

#[derive(Clone, Default)]
struct PanelState {
    chosen: Option<String>,
    menu: bool,
    this_project: bool,
    focus: Option<String>,
    error: Option<(String, String)>,
}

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

fn cached(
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
    if ui
        .data_mut(|data| data.remove_temp::<bool>(egui::Id::unique(FIX)))
        .is_some()
    {
        if !rows
            .iter()
            .any(|row| state.chosen.as_ref() == Some(&row.id))
        {
            state.chosen = rows.first().map(|row| row.id.clone());
        }
        state.menu = true;
        state.focus = state.chosen.clone();
    }
    ui.horizontal_wrapped(|ui| {
        for (value, label) in [
            (false, l.t("Whole lab", "Cały lab")),
            (true, l.t("This project", "Ten projekt")),
        ] {
            widgets::reveal_focus(ui.selectable_value(&mut state.this_project, value, label));
        }
    });
    let mut order = Vec::new();
    let mut step = None;
    for family in [Family::Record, Family::Decision] {
        let total = rows.iter().filter(|row| row.family == family).count();
        let list: Vec<&Row> = rows
            .iter()
            .filter(|row| row.family == family)
            .filter(|row| {
                !state.this_project
                    || row.projects.is_empty()
                    || !row.projects.is_disjoint(&b.scope)
            })
            .collect();
        order.extend(list.iter().map(|row| row.id.clone()));
        heading(ui, l, family, list.len());
        if total == 0 {
            ui.label(match family {
                Family::Record => l.t(
                    "No source issues in this read",
                    "Brak problemów ze źródłami w tym odczycie",
                ),
                Family::Decision => l.t(
                    "Nothing in this read waits for a decision. That does not show the claims hold.",
                    "W tym odczycie nic nie czeka na decyzję. To nie dowodzi, że tezy są prawdziwe.",
                ),
            });
        } else if list.is_empty() {
            ui.weak(l.t("None for this project", "Brak dla tego projektu"));
        }
        if family == Family::Decision && tasks.is_none() {
            ui.weak(l.t(
                "No local check database is open, so waiting local checks are not listed.",
                "Nie otwarto bazy sprawdzeń, więc czekających sprawdzeń nie ma na liście.",
            ));
        }
        let pager = ("problems", family);
        if let Some(rank) = list
            .iter()
            .position(|row| state.focus.as_ref() == Some(&row.id))
        {
            widgets::show_item(ui, pager, rank);
        }
        for row in &list[widgets::page(ui, l, pager, list.len())] {
            let moved = ui.push_id(&row.id, |ui| draw_row(b, ui, row, &mut state));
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
    ui.separator();
    ui.weak(l.t(
        "Missing information can be fixed. Things that need your decision do not go to zero: each ends in a decision with a reason.",
        "Braki można uzupełnić. Spraw do decyzji nie ubywa przez naprawę: każda kończy się decyzją z powodem.",
    ));
    let lab = Location {
        node: w.manifest.entry.clone(),
        ..Default::default()
    };
    b.utility_link(
        ui,
        PANEL,
        l.t("Inspect source details", "Sprawdź pochodzenie źródeł"),
        Page::Workspace(PageKind::Lab, lab),
    );
    ui.data_mut(|data| data.insert_temp(key, state));
}

fn heading(ui: &mut Ui, l: Lang, family: Family, count: usize) {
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
    let title = egui::RichText::new(format!("{label} · {count}")).strong();
    widgets::anchor(ui, heading_key(family), title, true).on_hover_text(hint);
}

fn heading_key(family: Family) -> egui::Id {
    egui::Id::unique(("problems-heading", family))
}

/// Returns how far the arrow keys asked to move from this row.
fn draw_row(b: &mut Board<'_>, ui: &mut Ui, row: &Row, state: &mut PanelState) -> Option<isize> {
    let l = b.l;
    let selected = state.chosen.as_ref() == Some(&row.id);
    let response = widgets::reveal_focus(
        ui.add(egui::Button::selectable(selected, row.title.as_str()).wrap()),
    );
    if state.focus.as_ref() == Some(&row.id) {
        response.request_focus();
        response.scroll_to_me(None);
        state.focus = None;
    }
    ui.weak(&row.detail);
    for (label, page) in &row.links {
        b.utility_link(ui, PANEL, label, page.clone());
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
        }
    }
    if state.chosen.as_ref() != Some(&row.id) {
        return step;
    }
    ui.indent("chosen", |ui| {
        ui.horizontal_wrapped(|ui| {
            let label = l.t("Open the exact place", "Otwórz dokładne miejsce");
            match &row.page {
                Ok(page) => b.utility_link(ui, PANEL, label, page.clone()),
                Err(reason) => {
                    ui.add_enabled(false, egui::Button::new(label));
                    ui.weak(reason);
                }
            }
            let menu = l.t("What you can do", "Co można zrobić");
            if widgets::reveal_focus(ui.selectable_label(state.menu, menu)).clicked() {
                state.menu = !state.menu;
            }
        });
        if state.menu {
            draw_actions(b, ui, row, state);
        }
        if let Some((_, error)) = state.error.as_ref().filter(|(id, _)| *id == row.id) {
            ui.colored_label(theme::AMBER(), error);
        }
    });
    step
}

fn draw_actions(b: &mut Board<'_>, ui: &mut Ui, row: &Row, state: &mut PanelState) {
    let l = b.l;
    if row.actions.is_empty() {
        ui.weak(l.t(
            "Nothing can be done about this from here",
            "Stąd nie da się nic z tym zrobić",
        ));
    }
    for (index, offer) in row.actions.iter().enumerate() {
        ui.push_id((index, offer.id), |ui| {
            let button = |ui: &mut Ui, enabled| {
                widgets::reveal_focus(
                    ui.add_enabled(enabled, egui::Button::new(offer.label.as_str())),
                )
            };
            match &offer.act {
                Ok(Act::Open(page)) => b.utility_link(ui, PANEL, &offer.label, page.clone()),
                Ok(Act::Setup(target)) => {
                    if button(ui, true).clicked() {
                        b.detail_action = Some((target.clone(), explorer::Action::Setup));
                    }
                }
                Ok(Act::Narrow) => {
                    if button(ui, true).clicked() {
                        b.draft_request = true;
                    }
                }
                Ok(Act::Draft(point)) => {
                    if button(ui, true).clicked() {
                        match point.freeze(b.w) {
                            Ok(sample) => b.draft_sample = Some(sample),
                            Err(error) => state.error = Some((row.id.clone(), error.to_string())),
                        }
                    }
                }
                Ok(Act::OldResult(task)) => {
                    if widgets::disclosure(ui, ("old-result", task), &offer.label) {
                        if let Some(task) = b.tasks.and_then(|tasks| tasks.get(task)) {
                            old_results::record(ui, l, task);
                        }
                    }
                }
                Ok(Act::Queue(point)) => {
                    let name = name_field(ui, l, b.requester);
                    let ready = !name.trim().is_empty();
                    if button(ui, ready).clicked() {
                        match point.freeze(b.w) {
                            Ok(target) => {
                                state.error = None;
                                b.store_action = Some(pulse::verification::Action::Queue {
                                    target: Box::new(target),
                                    requested_by: name.trim().into(),
                                });
                                widgets::refocus(ui, heading_key(row.family));
                            }
                            Err(error) => state.error = Some((row.id.clone(), error.to_string())),
                        }
                    }
                    if !ready {
                        ui.weak(l.t(
                            "Type your name: a check records who asked for it",
                            "Wpisz imię: sprawdzenie zapisuje, kto o nie poprosił",
                        ));
                    }
                }
                Err(reason) => {
                    button(ui, false);
                    ui.weak(reason);
                }
            }
            ui.weak(&offer.effect);
        });
    }
}

/// One name for every action that records who asked. The one from the local checks view stands
/// until another is typed here.
pub(in crate::solution::board) fn name_field(ui: &mut Ui, l: Lang, requester: &str) -> String {
    let id = egui::Id::unique(ACTOR);
    let mut name: String = ui
        .data(|data| data.get_temp(id))
        .unwrap_or_else(|| requester.to_owned());
    let label = ui.label(l.t("Your name", "Twoje imię"));
    let field = ui
        .add(egui::TextEdit::singleline(&mut name))
        .labelled_by(label.id);
    if widgets::reveal_focus(field).changed() {
        ui.data_mut(|data| data.insert_temp(id, name.clone()));
    }
    name
}
