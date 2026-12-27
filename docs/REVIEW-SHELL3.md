# Review of commit 16a6e98 (SH3)

**Status: record** of 2026-12-16 · not updated

Scope: commit 16a6e98, "Main window after the prototype: rail icons, breadcrumbs, a sectioned Explorer, and a Relations graph of the selected record". Reviewed in a `git archive 16a6e98` export (scratchpad `r3`); the shared tree was not touched and nothing was committed.

Tags: `[run]` = reproduced by a scratch test in the export (not added to the tree); `[read]` = from the code, not run.

Method notes: `cargo test -p pulse-ui` in the export: 104 passed, 0 failed, 1 ignored (the 104 include the 6 scratch tests below). Scratch tests live only in the export:
- `ui/src/graph.rs`, module `scratch_review3` (4 unit tests on `columns` and `layout`; run with `--nocapture` for the observed values).
- `ui/tests/scratch_review3.rs` (2 kittest tests: absent selection; revision change).

## Findings, most severe first

| ID | kind | where | input | observed or expected | check |
|---|---|---|---|---|---|
| SH3-1 | bug | ui/src/graph.rs `relations`, arm `Some((k, Ok(g))) if k.1 == id` (the revision in `k.0` is never compared); ui/src/lib.rs `refresh`, graph block (nothing clears `graph` on a revision change) | Select Q-0010 at HEAD, open Relations, then SetRevision 9368822, where Q-0010 is absent | Observed: the tab still reads "Relations of Q-0010" with HEAD's graph (`commit dfb5cec`). `refresh` does not ask again, since `present` is false at the new revision, and the header has no commit, so nothing marks the graph as old. Expected: the graph of the viewed revision, or "Q-0010 is not a record at 9368822". | [run] scratch `sh3_revision_change_keeps_the_graph_of_another_revision` |
| SH3-2 | bug | ui/src/graph.rs `relations`, the `_` arm (shows "loading relations of X" whenever `graph` does not match the selection); ui/src/lib.rs `refresh`, graph asked only when the Inspector says present | Select an absent id (`Command::Select("C-9999")`: the control channel, or a saved selection; the Explorer lists only present records). Also: the Inspector fails for the selection, or the worker Stopped | Observed: "loading relations of C-9999…" with `is_pending()` false, `graph` None and `pending_graph` None. It stays until the selection changes. After Stopped the same text stays, with the status "restart the window". Expected: a line that the record is absent or failed, and "loading" only while `pending_graph` is set. | [run] absent case (scratch `sh3_absent_selection_relations_tab_says_loading_forever`); Inspector error and Stopped [read] |
| SH3-3 | risk | ui/src/graph.rs `columns`, side rule (lines 46-51: a node keeps the side of the first hop that reaches it) | Centre C names A; B names A (B rests on A, not on C). Then X names C and X names W | Observed: A at -1 and B at -2, so B is drawn in the "what it rests on" column. W (a dependency of X) lands at +2, in the "what rests on it" column. The legend (line 138) says left = what it rests on, right = what rests on it. Expected: the side follows the relation at hop 2 and beyond, or the legend and module doc say the side is inherited from the first hop. Deterministic (SH3-C), so this is a meaning problem, not a random one. | [run] scratch `sh3_dependent_of_a_left_node_lands_left`, `sh3_dependency_of_a_right_node_lands_right` |
| SH3-4 | risk | ui/src/panels.rs `breadcrumbs` (1206-1245) | Window below `NARROW_WIDTH` (900 px) with a long folder name, revision label and selected id | Not run. The left-hand labels are not bounded, and the History and Explorer buttons sit in a right-to-left group laid out after them, so they may get no width and be clipped. Expected: buttons stay visible; truncate the labels first. | [read]; not run |
| SH3-5 | risk | src/view.rs `Session::graph` (747-753); the cost of each request | Any graph request in which a listed node is absent or a claim, on a repository with many registry files | Each request calls `registry::load`, which opens a new `git cat-file` batch and reads every registry file, on the worker thread. The `records` and `near` maps are rebuilt per call (O(records + edges)). The `analyses` cache keeps one entry per commit and is never bounded. Not timed. Expected: keep the claim list beside `Analysis` per commit. | [read]; not timed |
| SH3-6 | nit | ui/src/lib.rs `is_settled` (560-580) | A control client waits for `settled` while Relations is open | `is_settled` never looks at `graph`, so it reports settled while the graph is absent or stale (SH3-1). Expected: include the graph key when the Relations tab is open. | [read] |
| SH3-7 | nit | ui/src/graph.rs `relations`, header and truncation note (119-136) | A truncated graph (60 nodes kept), or a graph with absent ids | The text "the nearest 60 shown" is a literal, not tied to `GRAPH_MAX_NODES`. "N records" counts absent ids and claims as records. Expected: take the number from the view; count only present records. | [read] |
| SH3-8 | nit | ui/src/panels.rs `rail_item` (1099-1116) and `rail` | Click "Research (this view)"; the disabled LINKZ | LINKZ never reports clicked (correct, see the checked list). The `on_disabled_hover_text` call is dead code: the response is never disabled, so only the later `on_hover_text` has an effect (harmless). "Research (this view)" is enabled and reports a click, but `rail` ignores the result, so the click does nothing. Expected: disable it or say so. | [read] |
| SH3-9 | nit | ui/src/explorer.rs `records` (161-177) | The Queue is still loading and the Explorer is open | `outline` is None and `pending_outline` is None until the Queue and base answer (`refresh` waits), so the section body is empty, with no "reading records" line. Expected: show the line while `outline` is None. | [read] |
| SH3-10 | nit | ui/src/explorer.rs `needs_author` (278-280); ui/src/panels.rs `is_author` (13-15); src/view.rs filter (375, `eq_ignore_ascii_case`) | A `needs` entry other than lower-case "author" | The Explorer count and the chip count use the same exact match; the filter matches case-insensitively. They disagree only if the core emits another case; it emits lower case, so not reachable today. Expected: one predicate in view.rs. | [read] |
| SH3-11 | nit | ui/src/explorer.rs `group` (183-185) | Two projects that both have a kind (e.g. `claims`) | Fold ids are `("outline", kind)` under the section, so the fold state is shared across projects, not kept per project. Decide whether that is wanted; it is not a defect as written. | [read] |

## Checked and correct

- Node click: an absent node never selects (`n.present` gate, graph.rs line 229); the centre click is inert (`!center`); a present neighbour selects (the existing `the_relations_tab_draws_the_neighbours_and_a_click_selects` test).
- Edge drawing and divide by zero: `(b - a).normalized()` returns the zero vector for zero length (emath 0.38.1 `normalized`: `if len <= 0.0 { self }`). A self loop gives `[0, 0]` with no NaN (scratch `sh3_zero_length_edge_and_layout_do_not_panic`). Layout gives each column a distinct x and each index a distinct y, so two nodes share a point only if `nodes` repeats an id, which the core does not produce.
- Determinism: `columns` sorts each frontier by (id, column); the core sorts edges by (from, field, to). Reversed edge input gives identical columns (scratch `sh3_order_of_edges_and_both_sides`).
- Truncation and hops: `Session::graph` sorts by (depth, id) with the centre first, computes `truncated` before cutting to 60, and keeps only edges whose ends are both kept. `hops` clamps to 1..=3 (0 gives 1, 9 gives 3), as the doc comment says.
- A late answer for an earlier record cannot land under the current `pending_graph` key: `Worker::poll` drops answers whose generation was superseded (`worker.rs`).
- `is_pending` includes `pending_graph`. F5 (`refresh_head`) and opening another project (`open_repo`) clear `graph` and `pending_graph`. Stopped clears `pending_graph`.
- The graph is asked only when a Relations tab is in either dock (`want_graph`) and the record is present at the revision.
- Explorer knowledge counts read the unfiltered `m.base`, as the chips do. The Ready count uses the same predicate as the Ready filter. Counts show "?" while pending and "count unavailable" on error.
- Explorer projects: non-repository rows do not open (the `ok` gate); the open row comes from `mark_open_project` on open and on rescan; "+ Add project" sets `add_project`, and the shell opens the dialog (`add_project_asks_for_the_projects_dialog`).
- Fold ids: the three section salts are distinct; kind headers use `("outline", kind)` inside the records section, so they are unique within the list.
- Rail: LINKZ is disabled, so `clicked = enabled && ...` is never true, and its accessible state is disabled (`WidgetInfo` gets `enabled = false`). The bottom-up block holds Help and Explorer.

## Not run

- The real window and its rendering (no GPU): edge arrows, field labels and the truncation layout at 60 nodes were read, not drawn. No fixture with 60 nodes was built.
- Narrow breadcrumbs (SH3-4), at any width.
- The Inspector-error and Stopped cases of SH3-2 (read only).
- Timing of `Session::graph` on a large repository (SH3-5).
- A revision change into a revision where the record is present: the graph is stale until the answer arrives (brief); not timed.
- SH3-6 (`is_settled`) and SH3-10 (case) as observed behaviour; both are read only.
- `cargo test --workspace` (the core crate's tests): not run here; only `cargo test -p pulse-ui`.

## Lead's status (2026-12-16)

| ID | Status |
|---|---|
| SH3-1 | Fixed in d8b3814, before the review finished: the tab shows an answer only for this record at this revision. When the record is absent at the new revision, SH3-2's message applies. |
| SH3-2 | Fixed: an absent record, an Inspector error or a stopped worker is said, not "loading". Test `sh3_2_...` fails on the old panel. |
| SH3-3 | Wording fixed: the line under the title and the `columns` doc say "what it names, and onward" and "what names it, and onward". The layout rule is unchanged. |
| SH3-4 to SH3-11 | Open, recorded (2026-12-16). Closed in the debt batch (2026-12-17, d49519a), rows below. |
| SH3-4 | Fixed in d49519a. The finding was stale for `breadcrumbs`, which no longer holds the History and Explorer buttons; the same clash was in `top_bar`, where a long folder name pushed "Open…" over the chips at 800 px. The top bar now lays out its right cluster first and truncates the folder and revision labels (full text on hover). Test `debt::a_long_folder_name_leaves_the_header_buttons_in_a_narrow_window` (fails on the old layout). |
| SH3-5 | Fixed in d49519a: the registry claims and the graph index are kept per commit beside `Analysis`; the cache keeps the 8 most recently used commits; `refresh` drops it; no lock is held while git is read. A graph request on a repository with 20 registry files and an absent id went from 28.6 ms to 0.01 ms (debug, warm). Tests in `tests/view.rs` module `graph_cache`. |
| SH3-6 | Fixed in d49519a: `is_settled` waits for a graph answer of this record, revision and hop count while Relations is in either dock. Tests `debt::the_window_is_not_settled_while_the_graph_answer_is_missing_or_stale`, `debt::only_the_narrow_dock_holding_relations_also_holds_settled_back`. |
| SH3-7 | Fixed in d49519a: `GraphView` carries `limit` and `records` (present records only); the header takes both from the view. Tests in `tests/view.rs`, `ui/tests/relations.rs` and the `header_tests` unit test. |
| SH3-8 | Fixed in d49519a: "Research (this view)" is a selected label with role Label, not a button; the dead `on_disabled_hover_text` was already gone. Test `debt::the_current_view_in_the_rail_is_not_a_button_and_a_click_changes_nothing`. |
| SH3-9 | Fixed in d49519a: the Explorer says "reading records…" while the tree is missing. Test `explorer::the_records_section_says_it_is_reading_until_the_tree_arrives`. |
| SH3-10 | Fixed in d49519a and cd40fcd: `inbox::names_author` (any letter case) is the one rule. `QueueRow::needs_author` (queue order and filter), the window's Explorer badge and chip, and the inbox count of the CLI use it. That count (`pulse inbox`, `pulse workspace --inbox`) was a third, case-sensitive copy, found by the lead in wave 2 (REVIEW-UI1 U5 had asked for the casefold there); `tools/oracle_inbox.py` casefolds too, and `expected_inbox.json` is unchanged. Tests `graph_cache::the_inbox_author_count_ignores_letter_case_like_the_queue` (fails on the exact match) and `explorer::the_author_count_of_the_explorer_the_chip_and_the_filter_agree`. |
| SH3-11 | Decided and fixed in d49519a: fold state is kept per project (the fold id holds the project path). Test `explorer::folding_a_kind_in_one_project_leaves_it_open_in_another`. |
