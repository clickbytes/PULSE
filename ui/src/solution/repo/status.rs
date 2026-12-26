//! The status line, across the foot: the revision in view, what was last said, a moved HEAD and
//! where the keys are.
use super::{tab_name, Cx};
use crate::solution::{
    look::{status_bar, Ink},
    widgets::Lang,
};
use crate::{icons::Icon, theme, Model, Tab, TabId};
use eframe::egui::{self, Ui};
use pulse::view::RevSpec;

#[derive(Default)]
pub(super) struct State {}

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    let l = cx.l;
    let place = place(cx.m);
    let said = said(l, cx.m);
    let moved = head_note(l, cx.m);
    let keys = keys_at(l, cx);
    let item = |text, hint, icon, tone| status_bar::Item {
        icon,
        text,
        hint,
        tone,
        click: false,
    };
    let mut items = Vec::new();
    if let Some((words, path)) = &place {
        items.push(item(words.as_str(), path.as_str(), Some(Icon::Head), None));
    }
    if let Some((words, error)) = &said {
        items.push(item(words.as_str(), "", None, error.then_some(Ink::Rose)));
    }
    if let Some(words) = &moved {
        items.push(item(words.as_str(), "", None, Some(Ink::Amber)));
    }
    let end = items.len();
    if let Some(words) = &keys {
        items.push(item(words.as_str(), "", None, None));
    }
    egui::Panel::bottom("statusbar")
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(theme::CHROME()))
        .show(ui, |ui| {
            status_bar::show(ui, &items, end);
        });
}

/// The folder with the revision in view, and the full path.
fn place(m: &Model) -> Option<(String, String)> {
    let path = m.repo.as_ref()?;
    let commit = m.short_commit();
    let mut revision = m.revision_label();
    if !commit.is_empty() {
        revision = format!("{revision} {commit}");
    }
    let folder = crate::panels::folder_name(path);
    Some((format!("{folder} / {revision}"), path.display().to_string()))
}

/// The last message and whether it is an error.
fn said(l: Lang, m: &Model) -> Option<(String, bool)> {
    let said = m.status.as_str();
    // "viewing <commit>" while the window follows HEAD says nothing the line does not show.
    let quiet =
        m.ui.revision == RevSpec::Head && !m.status_is_error && said.starts_with("viewing ");
    if said.is_empty() || quiet {
        return None;
    }
    let words = worded(l, said);
    Some(if m.status_is_error {
        (format!("{}: {words}", l.t("Error", "Błąd")), true)
    } else {
        (words, false)
    })
}

// The old model makes these messages and has no language; this table goes with the old window.
/// The fixed messages in the reader's language; anything else is shown as written.
fn worded(l: Lang, said: &str) -> String {
    const WHOLE: &[(&str, &str)] = &[
        ("layout reset", "układ przywrócony"),
        ("nothing is selected", "nic nie jest zaznaczone"),
        ("no state file is open", "brak otwartego pliku stanu"),
        (
            "no repository is open",
            "żadne repozytorium nie jest otwarte",
        ),
        (
            "the view worker stopped; restart the window",
            "wątek odczytu zatrzymał się; uruchom okno ponownie",
        ),
    ];
    const START: &[(&str, &str)] = &[
        ("viewing ", "widok: "),
        ("opened ", "otwarto: "),
        ("HEAD is now ", "HEAD to teraz "),
        ("cannot list revisions: ", "nie można wypisać wersji: "),
        (
            "no repository is open (",
            "żadne repozytorium nie jest otwarte (",
        ),
    ];
    if !l.0 {
        return said.into();
    }
    if let Some((_, polish)) = WHOLE.iter().find(|(english, _)| *english == said) {
        return (*polish).into();
    }
    if let Some((id, commit)) = said
        .strip_prefix("froze ")
        .and_then(|rest| rest.split_once(" at "))
    {
        return format!("zamrożono {id} w wersji {commit}");
    }
    START
        .iter()
        .find_map(|(english, polish)| {
            let rest = said.strip_prefix(english)?;
            Some(format!("{polish}{rest}"))
        })
        .unwrap_or_else(|| said.into())
}

/// As `Model::head_note`, in the reader's language.
fn head_note(l: Lang, m: &Model) -> Option<String> {
    let commit = pulse::git::Git::short(m.head_moved.as_ref()?);
    (m.ui.revision == RevSpec::Head).then(|| {
        if l.0 {
            format!("HEAD przesunął się na {commit}; F5 go odczyta")
        } else {
            format!("HEAD moved to {commit}; F5 reads it")
        }
    })
}

/// Where the keys are. A panel that is hidden or covered is not named: the page in front is.
fn keys_at(l: Lang, cx: &Cx<'_>) -> Option<String> {
    cx.m.repo.as_ref()?;
    let on_screen = |tab: &TabId| {
        if tab.record.is_some() || tab.kind == Tab::Relations {
            cx.pages_shown
        } else {
            cx.shown.contains(&super::panel_of(tab.kind))
        }
    };
    let tab = Some(cx.focused)
        .filter(|tab| on_screen(tab))
        .or_else(|| cx.pages.active.as_ref().filter(|tab| on_screen(tab)))?;
    let name = match (&tab.record, tab.kind) {
        (Some(id), _) => format!("{} · {id}", l.t("Document", "Dokument")),
        (None, Tab::Relations) => match cx.m.graph_id() {
            Some(id) => format!("{} · {id}", tab_name(l, tab)),
            None => tab_name(l, tab).into(),
        },
        (None, _) => tab_name(l, tab).into(),
    };
    Some(format!("{name} · Tab / Shift+Tab"))
}
