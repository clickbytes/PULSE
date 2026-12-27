# Review of debt batch wave 1, worker B's part (commit d49519a)

**Status: record** of 2026-12-17 · not updated

Scope: `src/view.rs` and the one line in `src/registry.rs` (`#[derive(Debug)]` on `Claim`), `tests/view.rs` (module `graph_cache`), `ui/src/graph.rs` (`header_counts` and its unit test), `ui/tests/relations.rs`, and the additive icon API in `ui/src/widgets.rs` and `ui/src/icons.rs`. Items SH3-5, SH3-7 and SH3-10 (core).

Independence limit: I did not write this code, but I worked beside it in the same batch (worker A of the same wave, same checkout, same model), and I wrote the other half of the commit. I read the committed state with `git show d49519a`. No code or test file was edited.

Overall: the cache is correct as far as I can show by reading. The cached answers are built by the same rules as before (first record per id, first claim per id, declared edges only, same ordering), locks are never held across a git read, and a failed registry read is not stored. The weak parts are the tests (the LRU order and the "first claim" rule are not pinned by any test that could fail), and SH3-10 is only half done: the window still has its own exact-match copies of the predicate.

## Findings

| # | Severity | Confidence | Where | Summary |
|---|---|---|---|---|
| 1 | Medium | High | `tests/view.rs` `the_cache_keeps_the_most_recently_used_commits_only`, `a_commit_asked_again_stays_while_older_ones_leave` | No test distinguishes LRU from FIFO; the second test is vacuous (one commit only) |
| 2 | Medium | High | `ui/src/explorer.rs:228`, `ui/src/panels.rs:15` (at d49519a) | SH3-10 is not closed: two exact-match copies of the "needs author" rule remain in the window, and nothing uses `QueueRow::needs_author` there |
| 3 | Medium | Medium | `tests/view.rs` (cold and warm test) | "First claim / first record per id" is not tested against an oracle: no duplicated claim id or duplicated record id in the graph path, and the cold-vs-warm test compares new code with itself |
| 4 | Low | High | `src/view.rs` `registry_claims` | "A failed registry read is never cached" holds by code, but no test makes the read fail; `registry_reads` counts successes only |
| 5 | Low | High | `ui/src/graph.rs` `header_counts`, `src/view.rs` `GraphView` | `limit` and `records` default to 0 when an old answer is read; "the nearest 0 shown" is not reachable today but nothing guards it |
| 6 | Low | High | `ui/tests/relations.rs` `a_truncated_relations_header_names_the_limit_of_the_view` | The expected text is built from `g.limit`, which is 60; the old code printed "the nearest 60 shown", so the test passes on the old code |
| 7 | Info | High | `src/view.rs` `analysis`, `registry_claims` | Two threads can do the same cold work (load one commit, read one registry); the result is equal and the first insert wins, so it is waste, not a wrong answer |
| 8 | Info | Medium | `src/view.rs` | Every lock uses `.expect(..)`; a poisoned lock turns every later request into a panic (caught by the worker). The critical sections are a few map operations, so it is not reachable in practice |
| 9 | Info | High | `src/view.rs` `registry_reads`, `cached_commits`, `ANALYSIS_CACHE_MAX` | Public API added mainly for tests and the timing example; documented, small, read-only; acceptable, see the note |

## Details

### 1. The LRU order is not pinned (Medium, high confidence)

`AnalysisCache::get` touches on a hit, `insert` evicts from the front of `recent`, and the code is right. What the tests check is only the size.
- `the_cache_keeps_the_most_recently_used_commits_only` asks about 11 commits in order and asserts `cached_commits() <= 8`, then re-asks commit 0 and asserts the count is still 8. A FIFO cache, or one that evicts a random entry, passes it. It never checks which commit stayed.
- `a_commit_asked_again_stays_while_older_ones_leave` uses one commit (HEAD of a repository with one commit). Its own comment says filling the cache is "not possible", so it only shows that repeated requests do not grow the cache or re-read the registry. The name promises more than it tests.

Failure scenario that no test catches: someone removes the `touch` call from `get`. The cache is then FIFO. The commit the user is looking at (HEAD, asked for on every frame the Relations tab needs a graph) is evicted after 8 other commits are visited, and its registry is read again. Every test still passes.

Fix to suggest: in a scratch repository with 9 or more commits, ask commit 0, then commits 1 to 7, re-ask commit 0, then ask commit 8; assert (via `registry_reads` of an id that needs the registry, or a new read-only probe) that commit 0 was not read again and commit 1 was.

### 2. SH3-10 still has two copies in the window (Medium, high confidence)

The commit adds `QueueRow::needs_author` (case-insensitive) and uses it in the core's queue order and filter. In the window at d49519a:
- `ui/src/explorer.rs:228`: `fn needs_author(r) -> r.needs.iter().any(|n| n == "author")`, used for the Knowledge badge.
- `ui/src/panels.rs:15`: `is_author`, the same exact match, used for the "Needs author" chip count.

The review item's expected outcome was "one predicate in view.rs". The core now has one, but the window does not call it. The chip count, the Knowledge badge and the queue filter disagree for a `needs` entry such as `Author`. The core emits lower case, so it is not reachable with today's data; it is a latent disagreement, not a visible bug. No test covers the window side. (These files now belong to worker B's wave 2, so this is for them.)

### 3. "First per id" is not tested against the old behaviour (Medium, medium confidence)

By reading, the new code is equivalent to the old:
- records: `records.entry(r.id).or_insert(i)` over `snap.records` in order; the old code did the same with references.
- claims: `first.entry(c.id).or_insert(i)` over `reg.claims` in order; old `inspect` used `find` (first), old `graph` used `or_insert` (first). Same.
- declared edges and `near`: built in the order of `an.edges`, filtered by `e.1 != "mentions"`, as before.

The tests do not prove it. `a_cold_and_a_warm_cache_give_the_same_answers` compares the new code's cold answer with the new code's warm answer and with a second new session; all three come from the same code, so a wrong rule used in both would pass. No test in `graph_cache` has two claims with one id or two records with one id. The older `review_ui1_duplicates_case_and_problems` covers duplicate records for `inspect`, not the graph or a duplicated registry claim.

Failure scenario: a later edit builds `first` with `insert` (last wins). Cold and warm agree with each other; the graph and `inspect` of a duplicated claim id now show the last claim. Nothing fails.

### 4. Failed registry read is not tested (Low, high confidence)

`registry_claims` returns early with `?` from `registry::load` before it increments the counter or stores anything, so an error is not kept. Next call tries again. This is the right behaviour. There is no test: a repository whose registry file is unreadable at a commit (a TOML that does not parse, say) would show that the second call also fails, and that `registry_reads` stays 0. Note that `registry_reads` counts successful reads only, which the doc comment ("how many times the registry was read from git") does not say.

A separate behaviour kept from the old code: if the registry read fails, `graph` fails as a whole even when the only node needing it is an absent id. Not a regression.

### 5. `limit` and `records` default to 0 (Low, high confidence)

Both fields have `#[serde(default)]`. Is a `GraphView` ever read back?
- It derives `Serialize` and `Deserialize`. In the whole tree the only `from_value` of a `GraphView` is the test `an_older_graph_answer_without_the_new_fields_still_reads`.
- `Session::graph` is called only by the window's worker (`ui/src/worker.rs`). The result goes to the model in memory. `control_state` in `ui/src/lib.rs` serialises `ui`, `queue`, `inspector`, `retro` and `revisions`, not the graph. The state file stores `UiState` and the layout, not view answers. The CLI does not call `graph`.

So an old answer cannot reach the header today. If one did (a future control command that replays a stored answer), `header_counts` would print "0 records" and, when `truncated`, "the nearest 0 shown". The test shows the fields read as 0 but not what the header then says. A cheap guard: when `limit == 0`, omit the number, and when `records == 0 && !nodes.is_empty()`, count `present` nodes.

### 6. The truncated-header UI test passes on old code (Low, high confidence)

The test builds its expected string from `g.limit`. `limit` is `GRAPH_MAX_NODES`, 60, and the old header was the literal "the nearest 60 shown". The two strings are equal, so the test does not distinguish old from new. The first header test (`..._counts_records_and_not_absent_ids`: "2 records" with 3 nodes) does fail on old code (it printed `nodes.len()`, 3), and `header_tests::the_header_takes_the_record_count_and_the_limit_from_the_view` uses limit 25 and would fail on old code (it does not compile there, since the fields are new). Because `limit` is a constant, the literal could be restored and no UI test would notice; the unit test covers `header_counts` only.

### 7. Concurrent cold work (Info)

`analysis` releases the lock before `record::load`, then re-takes it to insert. Two threads (the worker and the UI thread share session clones through `Session` being `Clone`) that ask for a new commit at the same time both load it; `AnalysisCache::insert` calls `get` first and returns the first stored `Arc`, so both callers end up sharing one `Analysis` and one set of lazy parts. The same holds for `registry_claims`: both may read, both store equal values, the later store wins; callers hold equal `Arc<RegistryClaims>`. Results are equal; only the counter can show 2 reads. Not held across git.

Eviction while another thread holds an `Arc<Analysis>`: safe; that holder finishes with its copy, and the next request builds a new one.

### 8. Lock poisoning (Info)

`.expect("analysis cache")` and `.expect("claims cache")` would panic on every later call if a thread ever panicked while holding the lock. The locked sections are `HashMap`/`VecDeque` operations and an `Option` clone, so a panic inside them is not realistic. Mentioned because the worker's `catch_unwind` would otherwise hide it as a series of "internal error" answers.

### 9. The test-only public API (Info)

`registry_reads()`, `cached_commits()` and `ANALYSIS_CACHE_MAX` are `pub`. The integration tests in `tests/` are a separate crate, so `pub(crate)` or `cfg(test)` would not compile them; a feature flag would be the alternative. Each has a doc comment that says it is a diagnostic, and none changes state. I judge it acceptable. The counter costs one relaxed atomic add per registry read.

`paint_icon_typed`, `kind_icon_typed`, `chevron_icon` in `widgets.rs` are additive, used by the section and sub bands in the same commit, and tested (`the_typed_kind_lookup_agrees_with_the_named_one`, `the_chevron_is_the_one_the_string_form_names`, `the_named_and_the_typed_paint_draw_the_same_thing`). `paint_icon_typed` is a one-line wrapper over `icons::paint`; it is justified only as the migration target of wave 2.

## Checked and correct

- Cold and warm answers: for `graph`, `inspect` and `outline` the cached index and claims produce the same values as the old per-request code, by reading the diff line by line (record index, `declared`, `near` order, claim lookup, node and edge construction, truncation).
- Eviction does not change an answer: an evicted commit is rebuilt from git, which is immutable per commit. The test `the_cache_keeps_the_most_recently_used_commits_only` does check the re-read answer.
- `refresh` replaces `analyses` with a fresh default cache (`self.analyses = Arc::default()`), so the cache and the claims inside it are dropped; clones made before keep their own old cache until they are replaced (the window calls `set_session` on the worker). The `registry_reads` counter is shared and not reset, as the test expects.
- The LRU code: `get` touches on a hit; `insert` re-checks `get` (and so touches) before storing, so two threads inserting one commit keep the first and do not duplicate it in `recent`; eviction pops the front until the length is at most 8; `map` and `recent` stay the same size.
- No lock is held while git is read: `analysis` locks for the lookup and again for the insert; `registry_claims` locks for the clone check and again for the store.
- `GraphView.records` counts nodes with `present`, which includes registry claims and excludes `absent` ids; it is computed after truncation, so it matches the nodes in the answer. The header's links count is the edges between kept nodes, including those to an absent node, which the graph draws; "N records" now matches the nodes that are clickable (`n.present` gates selection in graph.rs).
- `QueueRow::needs_author` is case-insensitive and exact otherwise (`"authors"` does not match); the core's order and filter both call it; same as the old inline expressions.
- No `GraphView` is persisted or sent over the control channel (finding 5).

## Not run

- No concurrency test: I did not run two threads against one `Session`; points 7 and the insert race rest on reading.
- No mutation check of the tests (I did not remove `touch`, change `or_insert`, or restore the literal "60" to see whether a test fails); findings 1, 3 and 6 follow from reading what the tests assert.
- No test with a failing registry (finding 4).
- No timing of the graph with and without the cache; the SH3-5 timing claim was not re-measured.
- The UI tests (`ui/tests/relations.rs`, the `header_tests` and icon unit tests) were not re-run by me; I judged what they assert.

## What I ran

- `cargo test --test view` in the root crate (the working tree at the time, whose `src/view.rs` and `tests/view.rs` are B's committed ones): 52 passed, 0 failed.
- `git show d49519a -- <path>` and `git show d49519a:<path>` for every file above; `git grep` on `d49519a` for the callers of `graph`, `GraphView`, `registry::load`, `needs_author` and the author predicate in the window.

## Outcome (lead, 2026-12-17)

| # | Outcome |
|---|---|
| 1 | Fixed: test `graph_cache::eviction_takes_the_least_recently_used_commit_not_the_oldest` pins the order through `registry_reads`. Mutation check: with the `touch` in `AnalysisCache::get` removed (a FIFO cache) the test fails ("c0 stayed", 10 reads instead of 9); restored, no diff. |
| 2 | Fixed in cd40fcd: the window's two copies are gone and use `QueueRow::needs_author`; the lead found a third copy in the inbox count of the CLI and moved it to the same rule (`inbox::names_author`); see REVIEW-SHELL3 SH3-10. |
| 3 | Fixed: test `graph_cache::a_duplicated_registry_id_shows_its_first_claim_cold_and_warm`: a registry listing `R-0001` twice gives the first claim to the Inspector and to the graph node, with a cold and a warm cache. A first draft with the id `D1-001` failed because that id is not record-shaped (D39) and so never becomes a graph edge; the Inspector part passed. |
| 4 | Kept, no test: a registry that fails to parse fails the same way on every read of an immutable commit, so caching or not caching the error gives the same answers; only the cost differs. |
| 5 | Kept: not reachable. A `GraphView` lives only in the worker and the model; it is not in the state file, the control `state` answer or the CLI. If it is ever persisted, the header must treat `limit == 0` as unknown. |
| 6 | Kept: the unit test `header_tests::the_header_takes_the_record_count_and_the_limit_from_the_view` uses a limit of 25 and fails on the old literal. |
| 7 to 9 | Accepted as described. |

## Lead's review of worker A's part of wave 1 (d49519a)

Not independent: the lead planned the change and briefed worker A. Read: `ui/src/worker.rs`, the `Drop` and `install` paths of `ui/src/model.rs`, `apply_requests`, `apply_action` and `PanelAction::phase` in `ui/src/shell.rs`, `ui/src/keys.rs`.

| # | Finding | Outcome |
|---|---|---|
| L1 | Ctrl+W queued `CloseFocused` on the start screen (only Ctrl+B and Ctrl+J were guarded, SH2-3). With a queue in place of a flag, each held press would close one more tab after the next open. | Fixed before the commit: guarded by an open session; test `polish2::ctrl_w_on_the_start_screen_queues_nothing` (three presses queue nothing). |
| L2 | `Worker::shutdown` treats `Disconnected` as "the thread ended (a panic outside a view call)". On `Quit` the thread returns from the loop, so its body's `session` drops first and the captured sender after it: `Disconnected` is also the normal Quit path, and it still comes after the repository is released. | Correct; the comment is narrower than the behaviour. No change. |
| L3 | Closing the window waits up to 5 s per worker when a view call is stuck. | Accepted bound (the plan's choice). |
| L4 | The two test hooks (`Job::TestSleep`, `Model::inject_worker_sleep`) are `#[doc(hidden)]` and follow the existing `Job::TestPanic`. | Accepted. |
