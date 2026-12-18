//! Resolve both ends in the same graph as the selected journal cut.
use super::{relations::*, Error, Result};

#[derive(Default)]
pub(super) struct Query {
    pub to: Option<String>,
    pub options: PathOptions,
}

impl Query {
    pub fn parse(&mut self, key: &str, value: &str) -> Result<()> {
        let o = &mut self.options;
        let number = || {
            value
                .parse::<usize>()
                .map_err(|_| Error(format!("invalid {key}")))
        };
        match key {
            "--to" => self.to = Some(value.into()),
            "--direction" => {
                o.direction = match value {
                    "incoming" => PathDirection::Incoming,
                    "outgoing" => PathDirection::Outgoing,
                    "both" => PathDirection::Both,
                    _ => return Err(Error("choose incoming, outgoing or both".into())),
                }
            }
            "--kind" => {
                o.kinds.clear();
                for name in value.split(',') {
                    match name {
                        "evidence" | "circular" => {
                            use EvidenceRole::*;
                            for role in [Supports, Challenges, Inconclusive, OutsideScope] {
                                o.kinds.insert(if name == "evidence" {
                                    RelationKind::Evidence(role)
                                } else {
                                    RelationKind::CircularEvidence(role)
                                });
                            }
                        }
                        "mention" => {
                            o.kinds.insert(RelationKind::Mention);
                        }
                        "ambiguous" => {
                            o.kinds.insert(RelationKind::AmbiguousMention);
                        }
                        "measurement" => {
                            o.kinds.insert(RelationKind::MeasurementLineage);
                        }
                        "contains" => {
                            o.kinds.insert(RelationKind::Contains);
                        }
                        _ => return Err(Error(format!("unknown relationship kind {name}"))),
                    }
                }
            }
            "--max-depth" => o.max_depth = number()?,
            "--max-nodes" => o.max_nodes = number()?,
            "--max-edges" => o.max_edges = number()?,
            _ => return Err(Error(format!("unknown option {key}"))),
        }
        Ok(())
    }

    pub fn run(self, index: &RelationshipIndex, from: &str) -> Result<PathReport> {
        let to = self
            .to
            .ok_or_else(|| Error("--to endpoint required".into()))?;
        index.find_path(
            &resolve(index, from)?,
            &resolve(index, &to)?,
            &self.options,
            || false,
        )
    }
}

fn resolve(index: &RelationshipIndex, selector: &str) -> Result<Endpoint> {
    let (kind, key) = match selector.split_once(':') {
        Some(("study", k)) => (EntityKind::Study, k),
        Some(("document", k)) => (EntityKind::Document, k),
        Some(("measurement", k)) => (EntityKind::Measurement, k),
        _ => (EntityKind::Document, selector),
    };
    let mut candidates = index.endpoints(kind, key);
    let first = candidates
        .next()
        .ok_or_else(|| Error(format!("endpoint unavailable: {selector}")))?;
    if candidates.next().is_some() {
        return Err(Error(format!("multiple revisions for {selector}")));
    }
    Ok(first.clone())
}
