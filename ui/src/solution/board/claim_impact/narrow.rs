//! What a narrower range would leave outside, computed from sample positions only.
use super::{Link, Point};

const TOLERANCE: f64 = 1e-12;

#[derive(Debug, PartialEq)]
pub(super) enum Choice {
    NotChosen,
    Unreadable,
    Empty,
    NotNarrower,
    Range(f64, f64),
}

/// Read the two typed ends. An empty end keeps the present one.
pub(super) fn choice(from: &str, to: &str, present: (f64, f64)) -> Choice {
    if from.trim().is_empty() && to.trim().is_empty() {
        return Choice::NotChosen;
    }
    let read = |text: &str, otherwise: f64| {
        let text = text.trim();
        if text.is_empty() {
            return Some(otherwise);
        }
        text.replace(',', ".")
            .replace('−', "-")
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
    };
    let (Some(from), Some(to)) = (read(from, present.0), read(to, present.1)) else {
        return Choice::Unreadable;
    };
    if from > to {
        Choice::Empty
    } else if from < present.0 - TOLERANCE
        || to > present.1 + TOLERANCE
        || (from <= present.0 + TOLERANCE && to >= present.1 - TOLERANCE)
    {
        Choice::NotNarrower
    } else {
        Choice::Range(from, to)
    }
}

/// The scope a draft starts with for a chosen range.
pub(super) fn scope_text((from, to): (f64, f64)) -> String {
    format!("s ∈ [{from}, {to}]")
}

/// The identifiers of the points outside, or `None` when there are no points or
/// one of them has no position, so nothing can be told.
pub(super) fn outside(points: &[Point], range: (f64, f64)) -> Option<Vec<&str>> {
    if points.is_empty() {
        return None;
    }
    let mut outside = Vec::new();
    for point in points {
        let at = point.at?;
        if at < range.0 - TOLERANCE || at > range.1 + TOLERANCE {
            outside.push(point.id.as_str());
        }
    }
    Some(outside)
}

#[derive(Debug, PartialEq)]
pub(super) enum Verdict {
    CannotTell,
    AllInside(usize),
    SomeOutside { outside: usize, of: usize },
    AllOutside(usize),
}

pub(super) fn verdict(link: &Link, range: (f64, f64)) -> Verdict {
    let of = link.points.len();
    match outside(&link.points, range).map(|points| points.len()) {
        None => Verdict::CannotTell,
        Some(0) => Verdict::AllInside(of),
        Some(outside) if outside == of => Verdict::AllOutside(of),
        Some(outside) => Verdict::SomeOutside { outside, of },
    }
}

/// Whether a point that makes the result disagree stays inside the range.
pub(super) fn disagreement_stays(link: &Link, range: (f64, f64)) -> Option<bool> {
    outside(&link.decisive, range).map(|outside| outside.len() < link.decisive.len())
}
