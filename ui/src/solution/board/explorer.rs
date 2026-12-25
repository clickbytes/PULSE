mod actions;
mod details;
mod files;
mod names;
mod topic;
mod view;

use super::*;
use std::sync::Arc;
use workbench::ClaimKey;

pub(super) use actions::source;
pub(super) use actions::{active_target, dispatch, lost_pin, open_page, Dispatch};
pub(super) use details::{connections, draw as details, pane, title, Surface};
pub(super) use names::naming;
pub(super) use view::{Action, Attention, Intent, SavedTree, State, TreeReturn};

pub(super) fn binding_availability(w: &SolutionView, repo: &str, root: &str) -> Option<bool> {
    match files::scope_status(w, repo, root) {
        files::SourceStatus::Available => Some(true),
        files::SourceStatus::Unmapped | files::SourceStatus::Unavailable(_) => Some(false),
        files::SourceStatus::UnknownSubroot => None,
    }
}

#[derive(Clone)]
struct Node {
    target: TreeTarget,
    title: String,
    /// The id, when the title is a written short name.
    code: Option<String>,
    summary: Option<String>,
    children: Vec<Arc<Node>>,
}

impl Node {
    fn label(&self, l: Lang) -> &str {
        match &self.target {
            TreeTarget::Group(_, group) if topic::known(group) => topic::group_title(l, group),
            _ => &self.title,
        }
    }
}

impl Node {
    fn new(target: TreeTarget, title: impl Into<String>) -> Self {
        Self {
            target,
            title: title.into(),
            code: None,
            summary: None,
            children: Vec::new(),
        }
    }
}
