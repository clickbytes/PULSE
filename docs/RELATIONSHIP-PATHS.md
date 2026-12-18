# Find a path through solution relationships

`RelationshipIndex::find_path(&from, &to, &options, cancelled)` performs a read-only breadth-first search in one loaded index. The endpoint must match its entity kind, scoped key and revision. A self-query returns a found path with zero steps. An endpoint whose exact revision is unavailable is rejected. Passing a historical journal graph searches the edges active at that cut.

`PathOptions` selects outgoing edges, incoming edges or both and carries an explicit set of relation kinds. The default uses outgoing mentions, measurement lineage and the four ordinary evidence roles. Study membership, ambiguous mentions and circular evidence are opt-in. An evidence-only query can select the desired evidence roles directly. Each found step includes its direction of travel and the original relationship, including its type and review provenance. A route describes graph reachability. Shared inputs, mentions and circular links carry their recorded meanings throughout the route.

The search returns a shortest permitted path. It breaks ties by category and then by the existing neighborhood row order. A relationship may be traversed backwards only when incoming traversal is enabled. Exact endpoint identity determines whether an endpoint has already been visited, so cycles and multiple edge types do not cause repeated traversal of the same endpoint.

| Result | Interpretation |
|---|---|
| Found | One route through the chosen directions and relation kinds. |
| No path | The permitted search was exhausted in this index. |
| Limited | At least one of the node, edge or depth limits prevented complete exploration. At the maximum depth, any eligible row is treated as possible unexplored continuation. |
| Cancelled | The caller requested cancellation. The report retains counts gathered before the search stopped. |

The default budgets are 512 discovered endpoints, 4,096 examined rows and 12 hops. Callers may set up to 10,000 endpoints, 50,000 rows and 128 hops. Hard limits include the start endpoint. Zero edges or hops is valid. Invalid budgets fail before traversal. The stats report discovered endpoints, neighborhood headers read, rows examined, known rows filtered by direction or kind, and known eligible rows left unexamined. Those last two counts apply to neighborhoods whose headers were read. They do not include unseen neighborhoods, and one relationship can appear under two headers when both directions are enabled.

Graph edges stay in the shared index. Search reads pages of at most 100 rows and checks cancellation before each page and each row. A search worker can pass a closure reading an atomic flag. The current call does CPU work on an already loaded projection and needs no source fetch. Unmounted repositories and missing historical inputs can limit the relationships known to that projection. Use the existing source and review availability diagnostics alongside a path report.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
rtk proxy cargo test --offline --target-dir target/solution-build --test solution_paths
rtk proxy cargo test --offline --target-dir target/solution-build --lib lazy_fifty_thousand_candidate_rows
```

The tests cover exact revisions, shortest-path tie order, qualified provenance, inverse travel, membership opt-in, cycles, withdrawal at a journal cut, isolation, limits and cancellation with a shared ambiguous bucket of 50,000 candidate rows. [Path tests](../tests/solution_paths.rs) · [Lazy bucket test](../src/solution/relations/paths.rs)

## CLI

```powershell
cargo run -p pulse -- solution path docs/examples/solution/research.solution.json --map docs/examples/solution/local.json --select lab-01/latency/papers/claims/C-0013.md --to lab-01/replication/model/study/claims/C-0013.md --direction both --kind measurement
```

This finds two steps through the shared series. A plain key selects a document. Prefix a key with `document:`, `study:` or `measurement:` to select the type explicitly. For example, start at `study:lab-01/sol-01/latency` with `--kind contains`. Use `--direction outgoing` (default), `incoming` or `both`. A comma-separated `--kind` list replaces the defaults. Names are `measurement`, `mention`, `evidence`, `contains`, `ambiguous` and `circular`. Set budgets with `--max-nodes`, `--max-edges` and `--max-depth`. Add both `--journal FILE` and `--at SEQUENCE` to search an editorial cut. Always inspect the unavailable inputs and problems alongside the returned path.

## Window

Expand a document, measurement or study relationship panel and choose **Start path here**. Choose the direction and relationship types in the search panel. Open another endpoint and use **Find path here**. Each step retains its own direction, source and destination. The inspector explains the original relationship, even when walking backwards. The UI offers ordinary evidence, measurements, mentions and optional membership. For a deliberate inspection of circular or ambiguous links use the CLI filters above.

The search runs on a worker over the loaded read-only index. Clear the path to discard a pending result. Loading a new solution or changing the attached journal discards the previous path. [Window coverage](../ui/src/solution/reviews/tests.rs) checks direction, the two hops through shared measurements and invalidation on refresh.
