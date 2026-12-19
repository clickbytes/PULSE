mod actions;
mod details;
mod files;
mod topic;
mod view;

use super::*;
use std::sync::Arc;
use workbench::ClaimKey;

pub(super) use actions::source;
pub(super) use actions::{active_target, dispatch, lost_pin, open_page, Dispatch};
pub(super) use details::{draw as details, title, Surface};
pub(super) use view::{Action, Intent, SavedTree, State, TreeReturn};

#[derive(Clone)]
struct Node {
    target: TreeTarget,
    title: String,
    summary: Option<String>,
    children: Vec<Arc<Node>>,
}

impl Node {
    fn label(&self, l: Lang) -> &str {
        match &self.target {
            TreeTarget::Group(_, group) => topic::group_title(l, group),
            _ => &self.title,
        }
    }
}

impl Node {
    fn new(target: TreeTarget, title: impl Into<String>) -> Self {
        Self {
            target,
            title: title.into(),
            summary: None,
            children: Vec::new(),
        }
    }
}
