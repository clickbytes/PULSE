//! What stands over a page: the strip of tabs, the path under it, the head of the second page and
//! the quick look.
use super::*;
use crate::icons::Icon;
use crate::solution::{
    look::{breadcrumb, button, editor_group, editor_tab, peek, ButtonStyle, Ink},
    workbench_palette::kind_look,
};

/// What was chosen on the strip in this frame.
#[derive(Default)]
pub(super) struct Picks {
    pub open: Option<(Page, Option<ReturnFocus>)>,
    pub close: Option<Page>,
    pub split: bool,
}

/// The sign of a page's tab: that of its kind, except that a result which disagrees with its claim
/// is marked as the map marks it.
pub(super) fn page_look(w: &SolutionView, page: &Page) -> (Icon, Ink) {
    let disagrees = match page {
        Page::Finding(key, finding) => key
            .resolve(w)
            .is_some_and(|experiment| lineage::disagrees(experiment, finding)),
        _ => false,
    };
    if disagrees {
        (Icon::Conflicts, Ink::Conflict)
    } else {
        kind_look(page.kind())
    }
}

/// A tab of the first group, with its close button.
pub(super) fn tab(
    ui: &mut Ui,
    l: Lang,
    id: egui::Id,
    (icon, ink): (Icon, Ink),
    label: &str,
    name: &str,
    on: bool,
) -> editor_tab::Shown {
    let shown = editor_tab::show(
        ui,
        id,
        &editor_tab::Tab {
            icon,
            ink,
            label,
            name,
            on,
            focused_group: true,
            choose: true,
            close: Some(l.t("Close page", "Zamknij stronę")),
        },
    );
    if on {
        bring_into_view(ui, id, &shown.response);
    }
    shown
}

/// Scrolls the strip to the tab in front when that tab or the width of the strip changes; after
/// that the wheel may move the strip away from it.
fn bring_into_view(ui: &Ui, id: egui::Id, tab: &egui::Response) {
    let key = egui::Id::unique("tab-in-front");
    let now = (id, ui.clip_rect().width().round() as i32);
    if ui.data(|data| data.get_temp(key)) != Some(now) {
        ui.data_mut(|data| data.insert_temp(key, now));
        tab.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
}

pub(super) fn split_tool(ui: &mut Ui, l: Lang, on: bool) -> bool {
    editor_group::tool(ui, Icon::Inspector, l.t("Split", "Podziel"), "Ctrl+\\", on).clicked()
}

/// The control that shows Details again after they were hidden.
pub(super) fn details_tool(ui: &mut Ui, l: Lang, on: bool) -> bool {
    let name = l.t("Show or hide Details", "Pokaż lub ukryj Szczegóły");
    editor_group::tool(ui, Icon::Corners, name, "F4", on).clicked()
}

/// "C-017@2" said in words: the claim and then its version.
pub(super) fn spoken(l: Lang, title: &str) -> (String, Option<String>) {
    let claim = PageKind::Claim.title(l);
    match title.split_once('@') {
        Some((alias, revision)) => (
            format!("{claim} {alias}"),
            Some(format!("{} {revision}", l.t("version", "wersja"))),
        ),
        None => (format!("{claim} {title}"), None),
    }
}

/// The lab, the project and the page. Nothing when that is only the lab: the name would then
/// stand for a second lab row.
fn path(b: &Board<'_>, page: Option<&Page>) -> Option<String> {
    let w = b.w;
    let entry = w.manifest.entry.as_str();
    let node = page.map_or(b.nav.current.node.as_str(), Page::node);
    let leaf = page.map(|page| page.title(b.l, w)).or_else(|| {
        let key = b.nav.current.document.as_ref()?;
        w.view.documents.get(key).map(|d| d.id.clone())
    });
    let mut steps = vec![b.title(entry)];
    let (leaf, version) = match (page, leaf) {
        (Some(Page::Claim(_)), Some(leaf)) => {
            let (claim, version) = spoken(b.l, &leaf);
            (Some(claim), version)
        }
        (Some(Page::ClaimCompare(key)), leaf) => match key.resolve(w).and_then(|experiment| {
            // With the local checks, as the page itself chooses the earlier version.
            let tasks = b.tasks.map(|tasks| tasks.all()).unwrap_or_default();
            let checks = super::claim_compare::checks(w, experiment, tasks);
            let before = super::claim_compare::previous_revision(experiment, &checks)?;
            Some((before, &experiment.evaluation.claim))
        }) {
            Some((before, claim)) => (
                Some(format!("{} {}", PageKind::Claim.title(b.l), claim.alias)),
                Some(format!(
                    "{} {before} {} {}",
                    b.l.t("compare version", "porównanie wersji"),
                    b.l.t("and", "i"),
                    claim.revision
                )),
            ),
            None => (leaf, None),
        },
        (_, leaf) => (leaf, None),
    };
    // A project's own page is named with the project, which then needs no step of its own.
    let own = matches!(page, Some(Page::Workspace(PageKind::Project, _)));
    for step in [
        (node != entry && !own).then(|| b.title(node)),
        matches!(page, Some(Page::Finding(..))).then(|| b.l.t("Results", "Wyniki").to_owned()),
        leaf,
        version,
    ]
    .into_iter()
    .flatten()
    {
        if steps.last() != Some(&step) {
            steps.push(step);
        }
    }
    (steps.len() > 1).then(|| steps.join(" › "))
}

/// The path of the page and the page under it.
pub(super) fn under_path(
    ui: &mut Ui,
    b: &mut Board<'_>,
    page: Option<&Page>,
    draw: impl FnOnce(&mut Ui, &mut Board<'_>),
) {
    let path = path(b, page);
    breadcrumb::over(ui, path.as_deref(), |ui| draw(ui, b));
}

/// The head of the second page: its tab, its path and what can be done with the pane.
pub(super) fn split_head(ui: &mut Ui, b: &Board<'_>, split: &SplitPane) -> Option<SplitAction> {
    let l = b.l;
    let title = split.current.title(l, b.w);
    let (icon, ink) = page_look(b.w, &split.current);
    editor_group::top(
        ui,
        "split-editor",
        |ui| {
            editor_tab::show(
                ui,
                egui::Id::unique(("editor-tab", "split")),
                &editor_tab::Tab {
                    icon,
                    ink,
                    label: &title,
                    name: &title,
                    on: true,
                    focused_group: false,
                    choose: false,
                    close: None,
                },
            );
        },
        |_| {},
    );
    // The second page is drawn after its buttons, so its path stands at the margin.
    if let Some(path) = path(b, Some(&split.current)) {
        breadcrumb::show(ui, &path, None);
    }
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.add_space(8.0);
        for (forward, label) in [
            (false, l.t("Pane back", "Panel wstecz")),
            (true, l.t("Pane forward", "Panel dalej")),
        ] {
            if editor_group::word(ui, label, split.can_step(forward)).clicked() {
                action = Some(SplitAction::Step(forward));
            }
        }
        if editor_group::word(ui, l.t("Activate pane", "Uaktywnij stronę"), true).clicked() {
            action = Some(SplitAction::Activate);
        }
        if editor_group::word(ui, l.t("Close split", "Zamknij podział"), true).clicked() {
            action = Some(SplitAction::Close);
        }
    });
    action
}

/// What the reader chose in the quick look.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Quick {
    Stay,
    Close,
    Open,
}

/// The quick look at the head of the page, which moves down to make room for it. With or without
/// a card it takes one automatic id of the page's `Ui`, so that the widgets below keep theirs and
/// focus, cursors and folds stay where they were.
pub(super) fn quick_look_in_page(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    item: Option<&Page>,
) -> Option<Quick> {
    let Some(item) = item else {
        ui.skip_ahead_auto_ids(1);
        return None;
    };
    Some(ui.scope(|ui| quick_look(ui, l, w, item)).inner)
}

fn quick_look(ui: &mut Ui, l: Lang, w: &SolutionView, item: &Page) -> Quick {
    let screen = ui.ctx().content_rect();
    let name = l.t("Quick look", "Szybki podgląd");
    let claim = match item {
        Page::Claim(key) | Page::ClaimCompare(key) | Page::ClaimImpact(key) => key.resolve(w),
        _ => None,
    };
    let title = match claim {
        Some(experiment) => format!(
            "{name}: {} {}",
            l.t("Claim", "Teza"),
            experiment.evaluation.claim.alias
        ),
        None => format!("{name}: {}", item.title(l, w)),
    };
    let (_, ink) = page_look(w, item);
    let head = peek::Head {
        title: &title,
        name,
        close: l.t("Close quick look", "Zamknij szybki podgląd"),
        ink,
    };
    let height = (screen.bottom() - ui.cursor().top() - 90.0).max(120.0);
    let mut chosen = Quick::Stay;
    let closed = peek::show(ui, &head, |ui| {
        egui::ScrollArea::vertical()
            .id_salt("quick-look")
            .max_height(height)
            .show(ui, |ui| {
                pages::preview(ui, l, w, item);
                thing_card::facts(ui, l, w, item);
                ui.horizontal(|ui| {
                    let open = l.t("Open this page", "Otwórz tę stronę");
                    if button(ui, open, ButtonStyle::Primary).clicked() {
                        chosen = Quick::Open;
                    }
                    let close = l.t("Close", "Zamknij");
                    if button(ui, close, ButtonStyle::Outline).clicked() {
                        chosen = Quick::Close;
                    }
                });
            });
    })
    .0;
    if closed {
        Quick::Close
    } else {
        chosen
    }
}

/// The same card over the window, for a narrow one where a panel stands in place of the page.
pub(super) fn quick_look_over(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    item: &Page,
    parts: &[(PartId, egui::Rect)],
) -> Quick {
    let screen = ui.ctx().content_rect();
    let pane = parts
        .iter()
        .find_map(|(part, rect)| matches!(part, PartId::Page(_)).then_some(*rect))
        .unwrap_or(screen);
    let top = pane.top() + editor_tab::height() + breadcrumb::HEIGHT;
    egui::Area::new(egui::Id::unique("quick-look"))
        .order(egui::Order::Middle)
        .fixed_pos(egui::pos2(pane.left(), top))
        .show(ui.ctx(), |ui| {
            ui.set_width(pane.width().min(screen.right() - pane.left()));
            quick_look(ui, l, w, item)
        })
        .inner
}

#[cfg(test)]
mod tests;
