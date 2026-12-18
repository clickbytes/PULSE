use pulse::solution::{
    relations::{Category, Direction, EntityKind, RelationKind, Relationship, RelationshipIndex},
    Local, Mapping, Mention, Provider, Workspace,
};
use serde_json::json;
use std::{
    fs,
    hint::black_box,
    mem::size_of,
    path::Path,
    time::{Duration, Instant},
};

const DOCUMENTS: usize = 10_000;
const ALIAS_COPIES: usize = 64;
const AMBIGUOUS_REFERENCES: usize = 256;

fn fixture(
    root: &Path,
    documents: usize,
    copies: usize,
    references: usize,
) -> (String, Mapping, String, Mapping, usize) {
    let main = root.join("main");
    let claims = main.join("claims");
    fs::create_dir_all(&claims).unwrap();
    let mut bytes = 0;
    for i in 0..documents {
        let id = format!("C-{i:04}");
        let citation = if (1..=references).contains(&i) {
            "C-0000".into()
        } else {
            format!("C-{:04}", i.saturating_sub(1))
        };
        let marker = if i % 100 == 0 { "SYNTHETIC NEEDLE" } else { "" };
        let text = format!(
            "---\nid: {id}\ntitle: Generated {i}\n---\n## Statement\nReference {citation}. {marker}\n"
        );
        bytes += text.len();
        fs::write(claims.join(format!("{id}.md")), text).unwrap();
    }

    let mut manifest = json!({
        "formatVersion": 1,
        "framework": "research-boilerplate",
        "labId": "scale",
        "solutionId": "synthetic",
        "entry": "study",
        "repositories": [{"id": "main", "name": "Main"}],
        "nodes": [{
            "id": "study", "kind": "research", "name": "Generated",
            "bindings": [{"repo": "main", "role": "main", "root": "."}]
        }]
    });
    let map = Mapping::from([(
        "main".into(),
        Local {
            provider: Provider::Folder,
            path: main,
        },
    )]);
    let baseline = manifest.to_string();
    let mut ambiguous_map = map.clone();
    for i in 1..=copies {
        let id = format!("copy-{i}");
        let path = root.join(&id);
        fs::create_dir_all(path.join("claims")).unwrap();
        fs::write(
            path.join("claims/C-0000.md"),
            "---\nid: C-0000\n---\nAlias copy.\n",
        )
        .unwrap();
        manifest["repositories"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": id, "name": id}));
        manifest["nodes"][0]["bindings"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "repo": id, "role": "records", "root": "."
            }));
        ambiguous_map.insert(
            id,
            Local {
                provider: Provider::Folder,
                path,
            },
        );
    }
    (baseline, map, manifest.to_string(), ambiguous_map, bytes)
}

fn timed<T>(run: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = run();
    (result, start.elapsed())
}

fn report(name: &str, samples: &mut [Duration]) {
    samples.sort_unstable();
    let millis = |duration: Duration| duration.as_secs_f64() * 1_000.0;
    let percentile = |p: usize| samples[(p * samples.len()).div_ceil(100) - 1];
    println!(
        "{name}: n={} min={:.3} ms p50={:.3} ms p95={:.3} ms max={:.3} ms",
        samples.len(),
        millis(samples[0]),
        millis(percentile(50)),
        millis(percentile(95)),
        millis(samples[samples.len() - 1])
    );
}

fn exercise(name: &str, raw: &str, map: &Mapping, expected: usize) {
    let load = || Workspace::load(raw.to_owned(), map).unwrap();
    let (mut workspace, first) = timed(load);
    println!("{name} first load: {:.3} ms", first.as_secs_f64() * 1_000.0);
    let mut repeated_loads = Vec::new();
    for _ in 0..3 {
        drop(workspace);
        let (next, elapsed) = timed(load);
        workspace = next;
        repeated_loads.push(elapsed);
    }
    report(&format!("{name} repeat loads"), &mut repeated_loads);
    assert_eq!(workspace.view.documents.len(), expected);
    assert!(workspace.view.unavailable.is_empty());

    let scope = workspace.manifest.scope("study");
    let mut search = Vec::new();
    for i in 0..30 {
        let hits = i % 2 == 0;
        let query = if hits {
            "Synthetic Needle"
        } else {
            "Absent Phrase"
        };
        let (result, elapsed) = timed(|| workspace.view.search(&scope, black_box(query)));
        assert_eq!(result.len(), if hits { DOCUMENTS / 100 } else { 0 });
        search.push(elapsed);
    }
    report(&format!("{name} mixed hit/miss search"), &mut search);

    let mut index_build = Vec::new();
    let mut neighborhoods = Vec::new();
    let mut edge_count = 0;
    let mut stored_edges = 0;
    let mut ambiguous_entries = 0;
    for _ in 0..9 {
        let (index, elapsed) = timed(|| RelationshipIndex::from_workspace(&workspace, []).unwrap());
        index_build.push(elapsed);
        let endpoint = index
            .endpoints(EntityKind::Document, "scale/study/main/claims/C-0000.md")
            .next()
            .unwrap();
        let (_, elapsed) = timed(|| {
            for _ in 0..1_000 {
                black_box(index.neighbors(endpoint, None, 0, 20).unwrap());
            }
        });
        neighborhoods.push(elapsed);
        edge_count = index
            .nodes()
            .map(|node| index.neighbors(node, None, 0, 0).unwrap().total)
            .sum::<usize>()
            / 2;
        stored_edges = index.stored_edges();
        ambiguous_entries = index.ambiguous_entries();
    }
    report(&format!("{name} relationship builds"), &mut index_build);
    report(
        &format!("{name} 1000 bounded neighborhoods"),
        &mut neighborhoods,
    );

    let target_count: usize = workspace
        .view
        .documents
        .values()
        .flat_map(|doc| doc.links.values())
        .map(|link| match link {
            Mention::Missing => 0,
            Mention::Resolved { .. } => 1,
            Mention::Ambiguous { candidates } => *candidates,
        })
        .sum();
    assert_eq!(
        target_count,
        DOCUMENTS - 1 + (expected - DOCUMENTS) * AMBIGUOUS_REFERENCES
    );
    assert_eq!(edge_count, expected + target_count);
    if expected > DOCUMENTS {
        assert_eq!(
            ambiguous_entries,
            expected - DOCUMENTS + 1 + AMBIGUOUS_REFERENCES
        );
    }
    println!(
        "{name} docs={expected} mention_targets={target_count} logical_edges={edge_count} stored_edges={stored_edges} ambiguous_entries={ambiguous_entries} explicit_edge_struct_bytes>={}",
        stored_edges * size_of::<Relationship>(),
    );
}

#[test]
#[ignore = "opt-in synthetic scale measurement"]
fn git_free_solution_scale() {
    let tmp = tempfile::tempdir().unwrap();
    let (raw, map, ambiguous_raw, ambiguous_map, bytes) =
        fixture(tmp.path(), DOCUMENTS, ALIAS_COPIES, AMBIGUOUS_REFERENCES);
    println!(
        "generated {DOCUMENTS} Markdown files ({bytes} bytes), plus {ALIAS_COPIES} alternate aliases, {AMBIGUOUS_REFERENCES} applicable citations, temporary root {}",
        tmp.path().display()
    );
    exercise("unique aliases", &raw, &map, DOCUMENTS);
    exercise(
        "bounded ambiguity",
        &ambiguous_raw,
        &ambiguous_map,
        DOCUMENTS + ALIAS_COPIES,
    );
}

#[test]
fn logical_pairs_scale_independently_of_shared_storage_and_pages() {
    let outgoing = Category {
        direction: Direction::Outgoing,
        kind: RelationKind::AmbiguousMention,
    };
    let incoming = Category {
        direction: Direction::Incoming,
        ..outgoing
    };
    let documents = 40;
    for (copies, references) in [(2, 4), (13, 4), (2, 16), (13, 16)] {
        let tmp = tempfile::tempdir().unwrap();
        let (_, _, raw, map, _) = fixture(tmp.path(), documents, copies, references);
        let workspace = Workspace::load(raw, &map).unwrap();
        let index = RelationshipIndex::from_workspace(&workspace, []).unwrap();
        let logical_edges = index
            .nodes()
            .map(|node| index.neighbors(node, None, 0, 0).unwrap().total)
            .sum::<usize>()
            / 2;
        assert_eq!(index.ambiguous_entries(), copies + 1 + references);
        assert_eq!(
            logical_edges - index.stored_edges(),
            (copies + 1) * references
        );
        let source_key = "scale/study/main/claims/C-0001.md";
        let target_key = "scale/study/main/claims/C-0000.md";
        for (key, category, expected) in [
            (source_key, outgoing, copies + 1),
            (target_key, incoming, references),
        ] {
            let focus = index.endpoints(EntityKind::Document, key).next().unwrap();
            let mut keys = Vec::new();
            for offset in (0..expected).step_by(2) {
                let page = index.neighbors(focus, Some(category), offset, 2).unwrap();
                assert_eq!(page.matching, expected);
                let rows = page
                    .categories
                    .iter()
                    .find(|row| row.category == category)
                    .unwrap();
                keys.extend(rows.rows.iter().map(|row| {
                    if category.direction == Direction::Outgoing {
                        row.target.key.clone()
                    } else {
                        row.source.key.clone()
                    }
                }));
            }
            assert_eq!(keys.len(), expected);
            assert!(keys.windows(2).all(|pair| pair[0] < pair[1]));
        }
    }
}

#[test]
fn aliases_page_across_buckets_without_losing_missing_references() {
    let tmp = tempfile::tempdir().unwrap();
    let (_, _, raw, map, _) = fixture(tmp.path(), 8, 2, 4);
    for repo in ["copy-1", "copy-2"] {
        fs::write(
            map[repo].path.join("claims/C-0002.md"),
            "---\nid: C-0002\n---\nAlias copy.\n",
        )
        .unwrap();
    }
    let focus_path = map["main"].path.join("claims/C-0001.md");
    let original = fs::read_to_string(&focus_path).unwrap();
    fs::write(
        &focus_path,
        format!("{original}Also C-0002 and missing C-9999. C-0002 repeated.\n"),
    )
    .unwrap();
    let workspace = Workspace::load(raw, &map).unwrap();
    let key = "scale/study/main/claims/C-0001.md";
    let doc = &workspace.view.documents[key];
    assert!(matches!(doc.links["C-9999"], Mention::Missing));
    assert_eq!(doc.links.len(), 3);
    assert!(workspace
        .view
        .mention_candidates("study", "C-9999")
        .is_empty());
    let json = serde_json::to_value(doc).unwrap();
    assert_eq!(
        json["links"]["C-0000"],
        serde_json::json!({"status":"ambiguous","candidates":3})
    );
    assert_eq!(
        json["links"]["C-9999"],
        serde_json::json!({"status":"missing"})
    );
    let index = &workspace.relationships;
    let focus = index.endpoints(EntityKind::Document, key).next().unwrap();
    let category = Category {
        direction: Direction::Outgoing,
        kind: RelationKind::AmbiguousMention,
    };
    let page = index.neighbors(focus, Some(category), 2, 3).unwrap();
    assert_eq!(page.matching, 6);
    let rows = &page
        .categories
        .iter()
        .find(|row| row.category == category)
        .unwrap()
        .rows;
    assert_eq!(
        rows.iter()
            .map(|row| row.target.key.as_str())
            .collect::<Vec<_>>(),
        [
            "scale/study/main/claims/C-0000.md",
            "scale/study/copy-1/claims/C-0002.md",
            "scale/study/copy-2/claims/C-0002.md",
        ]
    );
}
