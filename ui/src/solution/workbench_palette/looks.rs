//! The picture and colour of a page and of a command, on tabs and in the search box.
use super::*;
use crate::icons::Icon;
use crate::solution::look::Ink;

pub(in crate::solution) fn kind_look(kind: PageKind) -> (Icon, Ink) {
    match kind {
        PageKind::Start => (Icon::Labs, Ink::Muted),
        PageKind::Lab | PageKind::Project => (Icon::Projects, Ink::Project),
        PageKind::Claim => (Icon::Target, Ink::Claim),
        PageKind::Impact => (Icon::Alert, Ink::Claim),
        PageKind::Compare => (Icon::Inspector, Ink::Muted),
        PageKind::Finding => (Icon::Check, Ink::Finding),
        PageKind::Run => (Icon::History, Ink::Run),
        PageKind::Data => (Icon::Grid, Ink::Data),
        PageKind::Record | PageKind::Object => (Icon::Evidence, Ink::Other),
        PageKind::Formula => (Icon::Experiments, Ink::Muted),
        PageKind::History => (Icon::History, Ink::Muted),
        PageKind::Followups => (Icon::Tasks, Ink::Muted),
        PageKind::Graph => (Icon::Relations, Ink::Muted),
        PageKind::Review => (Icon::Queue, Ink::Muted),
        PageKind::Help => (Icon::Help, Ink::Muted),
        PageKind::Framework => (Icon::Grid, Ink::Muted),
    }
}

/// The picture of a row: of the page it goes to, or of what the command does.
pub(super) fn row(action: &Action) -> (Icon, Ink) {
    let icon = match action {
        Action::OpenPage(kind) => return kind_look(*kind),
        Action::OpenProjected(page) => return kind_look(page.kind()),
        Action::OpenDocument(_) => return kind_look(PageKind::Record),
        Action::OpenPoint(_) => return kind_look(PageKind::Data),
        Action::Part(_) => Icon::Evidence,
        Action::Layout(_) | Action::Split | Action::ClosePage => Icon::Inspector,
        Action::OpenSelected | Action::PeekSelected => Icon::Open,
        Action::FindSelected => Icon::Search,
        Action::FixSelected => Icon::Alert,
        Action::ShowParts | Action::OpenSettings => Icon::Grid,
        Action::Back | Action::Forward | Action::Reload => Icon::History,
        Action::SeenChanges => Icon::Check,
    };
    (icon, Ink::Muted)
}
