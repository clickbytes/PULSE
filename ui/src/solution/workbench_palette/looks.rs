//! The picture and colour of a page and of a command, on tabs and in the search box.
use super::*;
use crate::icons::Icon;
use crate::solution::look::Ink;

pub(in crate::solution) fn kind_look(kind: PageKind) -> (Icon, Ink) {
    match kind {
        PageKind::Start => (crate::icons::of(crate::icons::Thing::Lab), Ink::Muted),
        PageKind::Lab => (Icon::Folder, Ink::Project),
        PageKind::Project => (crate::icons::of(crate::icons::Thing::Project), Ink::Project),
        PageKind::Claim => (crate::icons::of(crate::icons::Thing::Claim), Ink::Claim),
        PageKind::Impact => (Icon::Conflicts, Ink::Claim),
        PageKind::Compare => (Icon::Inspector, Ink::Muted),
        PageKind::Finding => (crate::icons::of(crate::icons::Thing::Result), Ink::Finding),
        PageKind::Run => (crate::icons::of(crate::icons::Thing::Run), Ink::Run),
        PageKind::Data => (crate::icons::of(crate::icons::Thing::Data), Ink::Data),
        PageKind::Record | PageKind::Object => {
            (crate::icons::of(crate::icons::Thing::File), Ink::Other)
        }
        PageKind::Formula => (Icon::Code, Ink::Muted),
        PageKind::History => (Icon::Clock, Ink::Muted),
        PageKind::Followups => (Icon::Flask, Ink::Muted),
        PageKind::Graph => (Icon::Branch, Ink::Muted),
        PageKind::Review => (Icon::Queue, Ink::Muted),
        PageKind::Help => (Icon::Flask, Ink::Muted),
        PageKind::Framework => (Icon::Cube, Ink::Muted),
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
        Action::Layout(LayoutCommand::Show(panel)) => panel.icon(),
        Action::Layout(LayoutCommand::Toggle(Place::Right)) => Icon::Expand,
        Action::Layout(LayoutCommand::Enlarge(_)) => Icon::Corners,
        Action::Layout(_) | Action::Split => Icon::Inspector,
        Action::ClosePage => Icon::Close,
        Action::OpenSelected | Action::PeekSelected => Icon::Open,
        Action::FindSelected => Icon::Search,
        Action::FixSelected => Icon::Conflicts,
        Action::ShowParts => Icon::Grid,
        Action::OpenSettings => Icon::Gear,
        Action::Back => Icon::Back,
        Action::Forward => Icon::Forward,
        Action::Reload => Icon::Play,
        Action::SeenChanges => Icon::Check,
    };
    (icon, Ink::Muted)
}
