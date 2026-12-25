//! The optional declarations of `verify accept|dismiss`: what was looked at, what the signature
//! means and what was found. An option that is absent stays absent in the stored record.
use pulse::git::{Error, Result};
use pulse::verification::{ReviewRecord, ReviewResult, ReviewedMaterial, SignatureMeaning};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

fn word<T: DeserializeOwned>(option: &str, value: &str) -> Result<T> {
    serde_json::from_value(value.into())
        .map_err(|_| Error(format!("invalid {option} value {value}")))
}

/// Removes `--reviewed`, `--meaning`, `--result` and `--issue` from the arguments.
pub(super) fn take(args: &mut BTreeMap<&str, &str>) -> Result<ReviewRecord> {
    let reviewed = args
        .remove("--reviewed")
        .map(|list| {
            list.split(',')
                .map(|item| word::<ReviewedMaterial>("--reviewed", item.trim()))
                .collect::<Result<_>>()
        })
        .transpose()?;
    let meaning = args
        .remove("--meaning")
        .map(|value| word::<SignatureMeaning>("--meaning", value))
        .transpose()?;
    let result = match (args.remove("--result"), args.remove("--issue")) {
        (None, None) => None,
        (Some("no_issues_found"), None) => Some(ReviewResult::NoIssuesFound),
        (Some("issues_found"), Some(issue)) => Some(ReviewResult::IssuesFound {
            issues: vec![issue.into()],
        }),
        (Some("issues_found"), None) => {
            return Err(Error("--result issues_found requires --issue".into()))
        }
        (_, Some(_)) => return Err(Error("--issue requires --result issues_found".into())),
        (Some(value), None) => return Err(Error(format!("invalid --result value {value}"))),
    };
    Ok(ReviewRecord {
        reviewed,
        meaning,
        result,
    })
}
