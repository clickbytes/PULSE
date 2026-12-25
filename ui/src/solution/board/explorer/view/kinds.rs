//! The sign and the colour of every kind of tree row.
use super::*;

pub(super) fn ink(target: &TreeTarget) -> Ink {
    match target {
        TreeTarget::Lab | TreeTarget::Study(_) => Ink::Project,
        TreeTarget::Claim(_) => Ink::Claim,
        TreeTarget::Question(_) => Ink::Question,
        TreeTarget::Experiment(_) => Ink::Experiment,
        TreeTarget::Run(..) => Ink::Run,
        TreeTarget::Finding(..) => Ink::Finding,
        TreeTarget::Dataset(_) | TreeTarget::DeclaredData(..) | TreeTarget::View(..) => Ink::Data,
        TreeTarget::Binding(..)
        | TreeTarget::Directory(..)
        | TreeTarget::File(..)
        | TreeTarget::Document(_) => Ink::Other,
        TreeTarget::Group(..) => Ink::Muted,
    }
}

pub(super) fn icon(target: &TreeTarget) -> crate::icons::Icon {
    use crate::icons::{self, Icon, Thing};
    let thing = match target {
        TreeTarget::Lab => Thing::Lab,
        TreeTarget::Study(_) => Thing::Project,
        TreeTarget::Claim(_) => Thing::Claim,
        TreeTarget::Question(_) => Thing::Question,
        TreeTarget::Experiment(_) => Thing::Experiment,
        TreeTarget::Run(..) => Thing::Run,
        TreeTarget::Finding(..) => Thing::Result,
        TreeTarget::Dataset(_) | TreeTarget::DeclaredData(..) | TreeTarget::View(..) => Thing::Data,
        TreeTarget::Binding(..) | TreeTarget::Directory(..) => Thing::Folder,
        TreeTarget::File(..) | TreeTarget::Document(_) => Thing::File,
        TreeTarget::Group(_, group) if group.starts_with(describe::MISSING) => Thing::Hypothesis,
        TreeTarget::Group(_, group) => match group.as_str() {
            "claims" => Thing::Claim,
            "questions" => Thing::Question,
            "experiments" => Thing::Experiment,
            "runs" => Thing::Run,
            "findings" => Thing::Result,
            "data" => Thing::Data,
            "documents" => Thing::File,
            // The two groups that are not a kind of thing have signs of their own.
            "decisions" => return Icon::Decisions,
            "sources" => return Icon::Network,
            _ => Thing::Folder,
        },
    };
    icons::of(thing)
}

/// The sign of a row. A result that disagrees with its claim has the warning triangle the
/// mockup draws for it; every other row has the sign of its kind.
pub(in crate::solution::board::explorer) fn icon_in(
    w: &SolutionView,
    target: &TreeTarget,
) -> crate::icons::Icon {
    if let TreeTarget::Finding(key, finding) = target {
        let disagrees = key.resolve(w).is_some_and(|experiment| {
            lineage::claim_findings(experiment)
                .any(|relation| &relation.source == finding && relation.role == "challenges")
        });
        if disagrees {
            return crate::icons::Icon::Conflicts;
        }
    }
    icon(target)
}
