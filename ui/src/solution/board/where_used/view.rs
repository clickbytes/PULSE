//! The words and rows of what was found.
use super::*;
use crate::solution::look::{self, sign, view_pane};

pub(super) fn summary(l: Lang, found: &Found) -> String {
    let references: usize = found.groups.iter().map(|(_, items)| items.len()).sum();
    let groups = found.groups.len();
    let (id, project) = (&found.id, &found.project);
    if l.0 {
        return format!(
            "Gdzie używane jest {id} w {project} · odniesienia: {references} · grupy: {groups}"
        );
    }
    let reference = if references == 1 {
        "reference"
    } else {
        "references"
    };
    let group = if groups == 1 { "group" } else { "groups" };
    format!("Where {id} is used in {project} · {references} {reference} in {groups} {group}")
}

pub(super) fn draw(ui: &mut Ui, l: Lang, found: &Found) -> Option<(Page, egui::Id)> {
    let mut open = None;
    let total: usize = found.groups.iter().map(|(_, items)| items.len()).sum();
    let title = l.t("Where is this used?", "Gdzie to jest używane?");
    let count = total.to_string();
    // As `view_pane::show`, with a name of its own: the claim page has a link of these words.
    let id = ui.make_persistent_id(("view-pane", "where-used"));
    let mut unfolded = !ui.data(|data| data.get_temp::<bool>(id).unwrap_or_default());
    let head = view_pane::head(ui, title, Some(&count), unfolded, false);
    if head.clicked() {
        unfolded = !unfolded;
        ui.data_mut(|data| data.insert_temp(id, !unfolded));
    }
    let name = format!("{} · {title}", l.t("Find", "Szukaj"));
    let enabled = ui.is_enabled();
    head.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, unfolded, &name));
    if unfolded {
        ui.add(egui::Label::new(summary(l, found)).wrap());
        for (index, (other, page)) in found.others.iter().enumerate() {
            let words = format!(
                "{other} {} {}: {}",
                l.t("also has a", "też ma"),
                found.id,
                l.t("a different one", "to coś innego")
            );
            ui.push_id(("where-used-other", index), |ui| match page {
                Some(page) => {
                    let link = widgets::reveal_focus(ui.link(words));
                    if link.clicked() {
                        open = Some((page.clone(), link.id));
                    }
                }
                None => {
                    ui.weak(words);
                }
            });
        }
        for (group, items) in &found.groups {
            look::label(
                ui,
                match group {
                    Group::Written => l.t("Where it is written", "Gdzie jest zapisane"),
                    Group::Links => l.t("Links", "Powiązania"),
                    Group::Attention => l.t("Needs attention", "Wymaga uwagi"),
                    Group::Checks => l.t("Checks", "Sprawdzenia"),
                },
            );
            let pages = widgets::page_with_labels(
                ui,
                ("where-used", *group as u8, &found.id),
                items.len(),
                l.t("Previous references", "Poprzednie odniesienia"),
                l.t("Next references", "Następne odniesienia"),
            );
            for (index, item) in items[pages.clone()].iter().enumerate() {
                ui.push_id((*group as u8, pages.start + index), |ui| {
                    if let Some(picked) = row(ui, l, item) {
                        open = Some(picked);
                    }
                });
            }
        }
    }
    look::hairline(ui);
    open
}

fn row(ui: &mut Ui, l: Lang, item: &Item) -> Option<(Page, egui::Id)> {
    let mut open = None;
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(14., 14.), egui::Sense::hover());
        match item.icon {
            Some(icon) => crate::icons::paint(ui, icon, rect, item.ink.color()),
            None => sign::sign(ui, rect, item.sign, item.ink.color()),
        }
        ui.vertical(|ui| {
            match &item.open {
                Some(page) => {
                    let name = egui::RichText::new(&item.name).color(theme::TEXT());
                    let link = widgets::reveal_focus(ui.add(egui::Link::new(name)));
                    if link.clicked() {
                        open = Some((page.clone(), link.id));
                    }
                }
                None => {
                    ui.add(egui::Label::new(&item.name).wrap());
                }
            }
            // One line each, so the groups below stay on screen; a cut line is read on hover.
            let second = egui::Label::new(egui::RichText::new(&item.second).weak()).truncate();
            if item.described {
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let described = l.t("only described", "tylko opisane");
                        look::origin(ui, look::Origin::Declared, described);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(second)
                        });
                    });
                });
            } else {
                ui.add(second);
            }
        });
    });
    open
}
