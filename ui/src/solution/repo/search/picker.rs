//! The revision picker: HEAD, the tags and a field for any typed revision. Enter applies it.
use super::{dialog, list_height, look, palette_list, surrender, Cx};
use crate::icons::Icon;
use eframe::egui::{self, Context, Id, Key, Ui};
use pulse::command::Command;
use pulse::view::{RevKind, RevSpec, Revision};

pub(super) fn show(ctx: &Context, cx: &mut Cx<'_>) {
    let response = dialog::search(ctx, Id::unique("repo-picker"), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("repo-picker-rows")
            .max_height(list_height(ui.ctx()))
            .show(ui, |ui| contents(ui, cx))
            .inner
    });
    if response.inner || response.should_close() {
        cx.m.picker_open = false;
        surrender(ctx);
    }
}

/// True when a revision was chosen.
fn contents(ui: &mut Ui, cx: &mut Cx<'_>) -> bool {
    let l = cx.l;
    let mut chosen = false;
    egui::Frame::NONE
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            look::label(ui, l.t("Revision", "Rewizja"));
            if let Some(e) = &cx.m.revisions_error {
                let words = l.t(
                    "Error: cannot list revisions",
                    "Błąd: nie można wczytać listy rewizji",
                );
                let words = look::text(format!("{words}: {e}"), 12.0, false);
                ui.add(egui::Label::new(words.color(look::Ink::Rose.color())).wrap());
            }
        });
    for revision in &cx.m.revisions {
        let words = match revision.kind {
            RevKind::Head => "HEAD",
            RevKind::Tag => revision.label.as_str(),
        };
        let short = revision.commit.get(..7).unwrap_or(&revision.commit);
        let row = palette_list::Row {
            icon: Some(Icon::Head),
            ink: look::Ink::Muted,
            label: words,
            detail: short,
            keys: None,
            badge: None,
            name: words,
            at: in_view(&cx.m.ui.revision, revision),
        };
        if palette_list::row(ui, &row).clicked() {
            cx.out.push(Command::SetRevision(match revision.kind {
                RevKind::Head => RevSpec::Head,
                RevKind::Tag => RevSpec::Commit(revision.label.clone()),
            }));
            chosen = true;
        }
    }
    let id = Id::unique("repo-picker-field");
    let name = l.t("Typed revision", "Wpisana rewizja");
    let hint = l.t(
        "typed revision, e.g. 9444f6d^",
        "wpisz rewizję, np. 9444f6d^",
    );
    let field = palette_list::field(ui, None, &mut cx.m.rev_text, id, hint, name);
    if std::mem::take(&mut cx.m.focus_rev) {
        crate::panels::focus_and_select_all(ui.ctx(), &field, &cx.m.rev_text);
    }
    if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        let typed = cx.m.rev_text.trim();
        if !typed.is_empty() {
            cx.out
                .push(Command::SetRevision(RevSpec::Commit(typed.to_owned())));
            chosen = true;
        }
    }
    ui.add_space(4.0);
    chosen
}

/// A tag is in view when the window shows its commit: the choice is pinned to the commit, not
/// kept by name.
fn in_view(shown: &RevSpec, revision: &Revision) -> bool {
    match shown {
        RevSpec::Head => revision.kind == RevKind::Head,
        RevSpec::Commit(commit) => revision.kind == RevKind::Tag && *commit == revision.commit,
    }
}
