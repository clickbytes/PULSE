//! The short name and plain summary a lab file may give a question, claim or experiment.
use super::{
    actions::{experiment_ref, question},
    *,
};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::solution::board) struct Naming<'a> {
    pub name: Option<&'a str>,
    pub summary: Option<&'a str>,
    /// The claim's words were written for this other version, so they are not shown.
    pub written_for: Option<i64>,
}

impl<'a> Naming<'a> {
    fn of(name: &'a Option<String>, summary: &'a Option<String>) -> Self {
        Self {
            name: name.as_deref(),
            summary: summary.as_deref(),
            written_for: None,
        }
    }
}

pub(in crate::solution::board) fn naming<'a>(
    w: &'a SolutionView,
    target: &TreeTarget,
) -> Naming<'a> {
    match target {
        TreeTarget::Question(id) => question(w, id)
            .map_or_else(Naming::default, |(_, question)| {
                Naming::of(&question.name, &question.summary)
            }),
        TreeTarget::Experiment(id) => experiment_ref(w, id)
            .map_or_else(Naming::default, |reference| {
                Naming::of(&reference.name, &reference.summary)
            }),
        TreeTarget::Claim(key) => claim(w, key),
        _ => Naming::default(),
    }
}

fn claim<'a>(w: &'a SolutionView, key: &ClaimKey) -> Naming<'a> {
    let Some((experiment, written)) = key
        .resolve(w)
        .zip(experiment_ref(w, &key.experiment).and_then(|reference| reference.claim.as_ref()))
    else {
        return Naming::default();
    };
    if written.revision != experiment.evaluation.claim.revision {
        return Naming {
            written_for: Some(written.revision),
            ..Default::default()
        };
    }
    Naming::of(&written.name, &written.summary)
}
