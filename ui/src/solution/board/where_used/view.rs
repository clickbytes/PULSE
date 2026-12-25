//! The words and rows of what was found.
use super::*;
use crate::solution::look::{self, sign};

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
    look::label(ui, l.t("Where is this used?", "Gdzie to jest używane?"));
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
    look::hairline(ui);
    open
}

fn row(ui: &mut Ui, l: Lang, item: &Item) -> Option<(Page, egui::Id)> {
    let mut open = None;
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(14., 14.), egui::Sense::hover());
        sign::sign(ui, rect, item.sign, item.ink.color());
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
            ui.add(egui::Label::new(egui::RichText::new(&item.second).weak()).wrap());
            if item.described {
                let described = l.t("only described", "tylko opisane");
                look::origin(ui, look::Origin::Declared, described);
            }
        });
    });
    open
}
