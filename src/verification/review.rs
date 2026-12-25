//! What a reviewer declares with an assessment. PULSE stores the declaration and does not verify
//! it. A field that was not given stays absent: nothing is filled in for older records.
use super::{storage, Error, Result};
use rusqlite::Transaction;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[cfg(test)]
mod tests;

/// The first store version whose assessments can hold these fields. An older build refuses such a
/// store instead of rewriting a task without them.
pub(super) const STORE_VERSION: u32 = 4;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewedMaterial {
    RawData,
    Analysis,
    Interpretation,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureMeaning {
    Reviewed,
    Approved,
    Authored,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReviewResult {
    NoIssuesFound,
    IssuesFound { issues: Vec<String> },
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ReviewRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed: Option<BTreeSet<ReviewedMaterial>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meaning: Option<SignatureMeaning>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<ReviewResult>,
}

impl ReviewRecord {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub(super) fn validate(&self) -> Result<()> {
        if self.reviewed.as_ref().is_some_and(BTreeSet::is_empty) {
            return Err(Error("verification requires the reviewed material".into()));
        }
        if let Some(ReviewResult::IssuesFound { issues }) = &self.result {
            if issues.is_empty() || issues.iter().any(|issue| issue.trim().is_empty()) {
                return Err(Error("verification requires the issues found".into()));
            }
        }
        Ok(())
    }

    /// Call inside the transaction that writes the assessment.
    pub(super) fn mark_store(&self, tx: &Transaction<'_>) -> Result<()> {
        if !self.is_empty() {
            tx.pragma_update(None, "user_version", STORE_VERSION)
                .map_err(storage)?;
        }
        Ok(())
    }
}
