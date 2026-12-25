//! A value printed next to its limit: rounded only as far as the two stay apart.
use pulse::{rules::Method, verification::Observation};

#[cfg(test)]
mod tests;

/// Both numbers, with enough decimals that a value off the limit never reads as equal to it.
pub(super) fn pair(value: f64, limit: f64) -> (String, String) {
    let short = |number: f64, digits: usize| {
        let text = format!("{number:.digits$}");
        let text = text.trim_end_matches('0').trim_end_matches('.');
        match text {
            "-0" => "0".to_owned(),
            text => text.to_owned(),
        }
    };
    (2..=12)
        .map(|digits| (short(value, digits), short(limit, digits)))
        .find(|(v, t)| t.parse::<f64>() == Ok(limit) && v.trim_start_matches('-') != t)
        .unwrap_or_else(|| (value.to_string(), limit.to_string()))
}

fn unit(method: Method, number: &str) -> String {
    match method {
        Method::ExpV1 => format!("{number}%"),
        Method::BudgetV1 => format!("{number} ms"),
    }
}

/// A limit on its own, exactly as it is set.
pub(super) fn limit(method: Method, limit: f64) -> String {
    unit(method, &limit.to_string())
}

/// A stored value and its limit, each with its unit; no value stays `None`. A sign is shown only
/// below zero, as in the titles of the problems list.
pub(super) fn observed(observation: &Observation) -> (Option<String>, String) {
    let carry = |number: String| match observation.method {
        Some(method) => unit(method, &number),
        None => format!("{number} {}", observation.unit),
    };
    match observation.value {
        Some(value) => {
            let (value, set) = pair(value, observation.threshold);
            (Some(carry(value)), carry(set))
        }
        None => (None, carry(observation.threshold.to_string())),
    }
}

/// A value and its limit with their unit; a value above zero carries a plus sign.
pub(super) fn against(method: Method, value: f64, limit: f64) -> (String, String) {
    let (shown, limit) = pair(value, limit);
    let sign = if value > 0. && shown != "0" { "+" } else { "" };
    (
        unit(method, &format!("{sign}{shown}")),
        unit(method, &limit),
    )
}
