//! The pages in the middle: the strip of tabs, the path under it and a record's document.
use super::Cx;
use crate::{
    icons::Icon,
    solution::look::{editor_group, editor_tab, Ink},
    theme, PanelAction,
};
use eframe::egui::{self, Ui};

#[derive(Default)]
pub(super) struct State {}

/// `relations` draws the relations page, which is a part of its own.
pub(super) fn show(
    ui: &mut Ui,
    _state: &mut State,
    cx: &mut Cx<'_>,
    relations: &mut dyn FnMut(&mut Ui, &mut Cx<'_>),
) {
    let (l, pages) = (cx.l, cx.pages);
    let m = &*cx.m;
    let acts = &mut *cx.acts;
    editor_group::top(
        ui,
        "repo-editor",
        |ui| {
            for tab in &pages.open {
                let icon = match &tab.record {
                    Some(id) => m
                        .record_kind(id)
                        .map_or(Icon::Inspector, |kind| crate::widgets::kind_icon(&kind)),
                    None => tab.kind.icon(),
                };
                let title = super::tab_name(l, tab);
                let close = format!("{} {title}", l.t("Close", "Zamknij"));
                let shown = editor_tab::show(
                    ui,
                    egui::Id::unique(("repo-tab", tab.record.clone())),
                    &editor_tab::Tab {
                        icon,
                        ink: Ink::Other,
                        label: title,
                        name: title,
                        on: pages.active.as_ref() == Some(tab),
                        focused_group: true,
                        choose: true,
                        close: Some(&close),
                    },
                );
                if shown.response.clicked() {
                    acts.push(PanelAction::Activate(tab.clone()));
                }
                if shown.close.is_some_and(|close| close.clicked()) {
                    acts.push(PanelAction::CloseTab(tab.clone()));
                }
            }
        },
        |_| {},
    );
    ui.spacing_mut().item_spacing = ui.ctx().global_style().spacing.item_spacing;
    crate::panels::breadcrumbs(ui, cx.m, cx.focused);
    let Some(tab) = &pages.active else {
        super::body(ui, |ui| {
            ui.label(
                egui::RichText::new(l.t(
                    "Double-click a record to open it.",
                    "Kliknij rekord dwukrotnie, aby go otworzyć.",
                ))
                .color(theme::TEXT_3()),
            );
        });
        return;
    };
    ui.push_id(("repo-body", tab.record.clone()), |ui| {
        super::body(ui, |ui| match &tab.record {
            Some(id) => crate::panels::record_inspector(ui, cx.m, id, cx.out, cx.acts),
            None => relations(ui, cx),
        })
    });
}
