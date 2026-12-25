use super::*;
use pulse::command::Location;
use std::{collections::BTreeMap, sync::Weak};
use workbench_layout::{Layout, LayoutCommand, Panel, Place};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum BrowserTarget {
    Search,
    Study(String),
    Document(String),
    Experiment(String, String, Option<String>),
}

impl BrowserTarget {
    pub fn location(loc: &Location) -> Self {
        if let Some(experiment) = &loc.experiment {
            return Self::Experiment(
                experiment.id.clone(),
                experiment.view.clone(),
                experiment.sample.clone(),
            );
        }
        Self::Study(loc.node.clone())
    }
}

#[derive(Clone)]
pub(super) enum Focus {
    Dashboard,
    Content,
    Browser(BrowserTarget),
    ExperimentHistory(lineage::HistoryTarget),
    ExperimentResult,
}

#[derive(Clone, Copy)]
pub(super) enum HistoryStep {
    Back { restore_drawer: bool },
    Forward,
}

#[derive(Clone)]
struct Departure {
    from: Location,
    to: Location,
    target: Focus,
}

#[derive(Clone, Copy)]
struct SearchReturn {
    focused: Option<egui::Id>,
    drawer: bool,
    panel: Panel,
    visible: bool,
}

#[derive(Clone, Default)]
pub(super) struct BoardState {
    workspace: Weak<SolutionView>,
    departures: BTreeMap<usize, Departure>,
    search_return: Option<SearchReturn>,
    pub search_field: Option<egui::Id>,
    pub focus: Option<Focus>,
}

impl BoardState {
    pub fn take(ui: &Ui, w: &Arc<SolutionView>, nav: &Navigation, id: egui::Id) -> Self {
        let mut state = ui
            .data_mut(|data| data.remove_temp::<Self>(id))
            .unwrap_or_default();
        if state.workspace.as_ptr() != Arc::as_ptr(w) {
            let locations: Vec<_> = nav
                .history
                .iter()
                .chain([&nav.current])
                .chain(nav.forward.iter().rev())
                .collect();
            state.departures.retain(|&index, visit| {
                !matches!(visit.target, Focus::ExperimentHistory(_))
                    && locations.get(index) == Some(&&visit.from)
                    && locations.get(index + 1) == Some(&&visit.to)
            });
            state.search_return = None;
            state.search_field = None;
            state.focus = None;
            state.workspace = Arc::downgrade(w);
        }
        state
    }

    pub fn search_keys(
        &mut self,
        ui: &Ui,
        narrow: bool,
        drawer: &mut bool,
        window: &mut Layout,
    ) -> bool {
        let ctx = ui.ctx();
        if ctx.any_popup_open() {
            return false;
        }
        let editing = ctx.text_edit_focused();
        let focused = ctx.memory(|memory| memory.focused());
        let search_focused = focused.is_some() && self.search_field == focused;
        if !editing
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::K))
        {
            self.search_return.get_or_insert(SearchReturn {
                focused,
                drawer: *drawer,
                panel: window.active(Place::Left),
                visible: window.visible(Place::Left),
            });
            window.apply(LayoutCommand::Show(Panel::Find));
            *drawer |= narrow;
            self.focus = Some(Focus::Browser(BrowserTarget::Search));
            return true;
        } else if (!editing || search_focused)
            && (self.search_return.is_some() || (narrow && *drawer))
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            let origin = self.search_return.take();
            *drawer = origin.is_some_and(|origin| origin.drawer);
            if let Some(origin) = origin {
                window.apply(LayoutCommand::Show(origin.panel));
                if !origin.visible {
                    window.apply(LayoutCommand::Toggle(Place::Left));
                }
            }
            if let Some(id) = origin.and_then(|origin| origin.focused) {
                ctx.memory_mut(|memory| memory.request_focus(id));
            } else {
                self.focus = Some(Focus::Content);
            }
            return true;
        }
        false
    }

    pub fn toggle_drawer(&mut self, drawer: &mut bool) {
        *drawer = !*drawer;
        self.search_return = None;
    }

    pub fn moved(
        &mut self,
        nav: &Navigation,
        previous: Location,
        history_step: Option<HistoryStep>,
        origin: Option<Focus>,
    ) -> bool {
        self.search_return = None;
        if previous == nav.current {
            if matches!(origin, Some(Focus::ExperimentHistory(_))) {
                self.focus = Some(Focus::ExperimentResult);
            }
            return false;
        }
        match history_step {
            Some(step) => {
                let target = matches!(
                    step,
                    HistoryStep::Back {
                        restore_drawer: true
                    }
                )
                .then(|| self.departures.get(&nav.history.len()))
                .flatten()
                .filter(|visit| visit.from == nav.current && visit.to == previous)
                .map(|visit| visit.target.clone());
                let drawer = matches!(target, Some(Focus::Browser(_)));
                self.focus = Some(target.unwrap_or(Focus::Content));
                drawer
            }
            None => {
                let index = nav.history.len().saturating_sub(1);
                self.departures.split_off(&index);
                if let Some(target) = origin {
                    if matches!(target, Focus::ExperimentHistory(_)) {
                        self.focus = Some(Focus::ExperimentResult);
                    }
                    self.departures.insert(
                        index,
                        Departure {
                            from: previous,
                            to: nav.current.clone(),
                            target,
                        },
                    );
                }
                false
            }
        }
    }
}

/// Arrow keys remain available to move the caret in the browser's filter.
pub(super) fn history_shortcut(ui: &Ui) -> Option<Navigate> {
    if ui.ctx().text_edit_focused() || ui.ctx().any_popup_open() {
        return None;
    }
    ui.input_mut(|input| {
        if input.consume_key(egui::Modifiers::ALT, egui::Key::ArrowLeft) {
            Some(Navigate::Back)
        } else if input.consume_key(egui::Modifiers::ALT, egui::Key::ArrowRight) {
            Some(Navigate::Forward)
        } else {
            None
        }
    })
}
