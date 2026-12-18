//! Write a synthetic editorial history tied to this checkout's example input bytes.
use pulse::solution::{
    create,
    relations::{Endpoint, EvidenceRole},
    timeline::{ReviewChange, ReviewEvent, ReviewJournal},
    Mapping, Workspace,
};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected a new file under target/")?;
    let dir = Path::new("target").canonicalize()?;
    let name = Path::new(&path);
    if name.components().count() != 1
        || name.file_name() != Some(name.as_os_str())
        || name.extension().is_none_or(|x| x != "json")
    {
        return Err("give only a JSON filename, e.g. demo-review.json".into());
    }
    let map: Mapping = serde_json::from_str(include_str!("../docs/examples/solution/local.json"))?;
    let w = Workspace::load(
        include_str!("../docs/examples/solution/research.solution.json").into(),
        &map,
    )?;
    let find = |key: &str| {
        w.relationships
            .nodes()
            .find(|e| e.key == key)
            .cloned()
            .ok_or_else(|| format!("missing demo input {key}"))
    };
    let first = find("lab-01/latency/papers/claims/C-0013.md")?;
    let second = find("lab-01/replication/model/study/claims/C-0013.md")?;
    let data = find("measurements/series/a/latency.samples.json")?;
    let event = |id: &str, sequence, occurred_at, claim: &Endpoint, change| ReviewEvent {
        id: id.into(),
        sequence,
        occurred_at,
        claim: claim.clone(),
        change,
        author: "demo-analyst".into(),
        reviewer: "demo-reviewer".into(),
    };
    let journal = ReviewJournal {
        lab_id: w.manifest.lab_id.clone(),
        solution_id: w.manifest.solution_id.clone(),
        events: vec![
            event(
                "observed",
                1,
                100,
                &first,
                ReviewChange::Record {
                    role: EvidenceRole::Supports,
                    basis: vec![data.clone()],
                    reason: "Mediana trzech dostępnych próbek wynosi 18,4 ms.".into(),
                },
            ),
            event(
                "dependent",
                2,
                110,
                &second,
                ReviewChange::Record {
                    role: EvidenceRole::Inconclusive,
                    basis: vec![first.clone(), data.clone()],
                    reason: "Ponowna analiza korzysta z tych samych wejść.".into(),
                },
            ),
            event(
                "delayed",
                3,
                90,
                &first,
                ReviewChange::Correct {
                    supersedes: "observed".into(),
                    role: EvidenceRole::Challenges,
                    basis: vec![data],
                    reason: "Brakuje A-03. Wyniku nie można uogólnić na wszystkie próby.".into(),
                },
            ),
            event(
                "withdrawal",
                4,
                130,
                &first,
                ReviewChange::Withdraw {
                    supersedes: "delayed".into(),
                    reason:
                        "Wycofano zarzut po zawężeniu interpretacji do zarejestrowanych próbek."
                            .into(),
                },
            ),
        ],
    };
    journal.validate(&w.manifest.lab_id, &w.manifest.solution_id)?;
    let output = dir.join(name);
    create(&output, &serde_json::to_vec_pretty(&journal)?)?;
    println!("{}", output.display());
    Ok(())
}
