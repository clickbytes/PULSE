# Review of the panel abstraction (commit 04c1456)

**Status: record** of 2026-12-17 · not updated

Scope: `ui/src/shell.rs`, `model.rs`, `keys.rs`, `lib.rs`, `worker.rs`, the record-tab part of `inspector.rs`, the opening paths in `explorer.rs` and `suggest.rs`, and `ui/tests/record_tab.rs` and `persist.rs`. Read-only review by reading the code; I did not run a failing test for finding 1 (I was told not to edit `ui/`), so its confidence rests on the code alone.

Overall: the split of `lib.rs` is clean, `TabId` and its serde form are sound for good input, and `PanelAction` is a fair replacement for the old Cells. The weak part is the record-tab state in the model: it is not reset where every other cache is.

## Findings

| # | Severity | Confidence | Where | Summary |
|---|---|---|---|---|
| 1 | High | High | `model.rs:405-430` (`install`) | Opening another repository does not clear `records` or `pending_record`: stale answers from the old repository are shown, and `is_pending` can stay true for ever |
| 2 | Medium | High | `inspector.rs:274-285` | A record tab at an old revision shows "later corrections shown in amber", but record tabs never show corrections |
| 3 | Medium | Medium | `shell.rs:52-77` | A saved layout can hold a record tab of any kind, an empty id or the same record twice; none is rejected |
| 4 | Low | High | `shell.rs:557-585`, `lib.rs:386-440` | Closing a record tab affects only the dock that is drawn; the other dock keeps it |
| 5 | Low | Medium | `shell.rs:557-585` | Ctrl+W after the tab was closed with its own X reports "C-0013 is not open" |
| 6 | Low | High | `model.rs:773-785` | A record tab keeps showing the old revision's answer while the new one loads, under the new revision's banner |
| 7 | Low | High | `explorer.rs` (double click) | A double click also selects the record (two single clicks), unlike Shift+Enter |
| 8 | Low | Medium | `lib.rs:364`, `model.rs:593` | `want_records` is set at the start of the frame, so a deferred `state` can be answered before a tab opened in the same frame has loaded |
| 9 | Info | High | structure | Half-migrated: two routes for "open record", and several one-shot flags still live in `Model` |
| 10 | Info | High | tests | Gaps: open another repository with record tabs, revision change, F5, narrow dock, bad layouts |

## Details

### 1. Record state survives `open_repo` (high)

`Model::install` (model.rs:405-430) resets `queue`, `base`, `inspector`, `retro`, `outline`, `graph` and their `pending_*` fields, then replaces the worker. It does not touch `records` or `pending_record`. The same reset in `refresh_head` (model.rs:543-544) does clear both, which shows the omission is a slip.

Failure scenario A (stale data): a record tab for `C-0013` is open and loaded at `Head`. The user opens another project from the Explorer. The dock layout is kept, so the tab stays. `records["C-0013"]` still holds the old project's answer with `RevSpec::Head`, and `refresh` compares only the revision (model.rs:780), so it never reloads. The tab shows the old project's record as if it were in the new project.

Failure scenario B (never settles): a record load is in flight (`pending_record = Some`) when the project is opened. The old worker is told to quit and a new worker is spawned. The answer never reaches the new worker's channel, so `pending_record` is never taken. `refresh` loads no further record (`pending_record.is_none()` is false), and `is_pending` is true for ever. `is_settled` is then false for ever, so every control `state` request answers `busy`: the same symptom as CI-WIN-BUSY, with a different cause.

Fix: in `install`, add `self.records.clear(); self.pending_record = None;`. Better, put the cache reset in one function used by `install`, `refresh_head` and the `Stopped` branch so the lists cannot drift apart again.

### 2. Banner in a record tab (medium)

`inspector_body` draws "Viewing {rev}; later corrections shown in amber" whenever `m.ui.revision != Head`, also for `own = false`. A record tab shows no retro data (`m.retro` is filtered by `own`), so the sentence promises something the tab cannot show. Fix: in a record tab show "Viewing {rev}" only.

### 3. Layout input (medium)

`TabRepr::Record { kind: Tab, record: String }` accepts `{"kind":"Queue","record":"X"}`. The viewer then draws a second Queue panel titled "X", which is not closeable (`is_closeable` tests `kind`). It also accepts `"record": ""`, and the same record twice. The tab id is `("pulse-tab", title)`, so two tabs with the same title collide in egui. A record id that is not a record is harmless (the answer says absent), and I found no panic path. Fix: in `From<TabRepr>` (or a `TryFrom`) accept a record only with `kind == Inspector` and a non-empty id, and drop duplicates after loading; derive the egui id from kind and record, not from the title alone. A layout that fails to load already falls back to the default with a message, so rejecting is safe.

### 4. Wide and narrow docks diverge on close (low)

`open_record_tab` adds the tab to both docks, but closing (`close_focused_tab`, or the tab's X) removes it only from the drawn dock. Closing in the narrow window leaves the tab in the wide dock; widening brings it back and starts a load. Fix: close in both docks in `close_focused_tab`; for the X button, implement `TabViewer::on_close` to remove the record from the other dock.

### 5. Ctrl+W after an X close (low)

`last_dock_focus` is not cleared when the tab is closed by its X, so Ctrl+W looks for it, fails, and sets an error. Fix: clear or reset `last_dock_focus` to the Queue when the focused tab no longer exists (check in `sync_focus_from_dock`).

### 6. Old answer under a new banner (low)

On a revision change the old `records` entries stay until the one-at-a-time loader replaces them (the same "old answers stay" policy as the Inspector, but here the loader also waits for the previous request to return). The tab shows the old revision's data under the new revision's banner for the length of one or more round trips. Fix: draw a "loading" line when `records[id].0 != ui.revision` (the model already has the data to say so), or hide the stale answer.

### 7. Double click selects (low)

A double click is two clicks, and the first `Select` is sent, so the selection moves. The doc (S4) says record tabs are independent of the selection, and Shift+Enter keeps it. Fix: either document it or ignore the click that starts a double click (act on `double_clicked()` only after the frame, or restore the selection).

### 8. `want_records` timing (low)

`want_records` is computed before `refresh` and before the dock is drawn. A tab opened later in the same frame is missing from it when `flush_deferred` runs, so `is_settled` can be true before the load starts. The control `state` JSON does not include record answers, so nothing visible breaks. Fix: recompute `want_records` after `open_record_tab`, or leave a comment saying it is deliberate.

### 9. Structure

- `PanelAction` is a sound design for what panels need after drawing (`&Model` in the viewer, actions out). The scroll one-shots moved from `Cell::take` to an action that clears the flag after the frame; I found no frame where that changes behaviour (`apply_actions` runs before `finish_frame`, so a selection change in the same frame is not lost).
- Half-migrated: "open this record" has two routes, `ExplorerOut.open_record` and `Model.open_record`. The first fits the Explorer; the second exists because `suggest` has `&mut Model`. One `PanelAction::OpenRecord(String)` would serve both. `toggle_region`, `close_focused`, `refresh_requested`, `reset_layout` and `open_dialog` are one-shot flags in `Model` too; they are set from `&mut Model` code, so they are not a bug, but a reader will wonder why some requests are actions and some flags.
- The worker is correct for one in-flight record: `Kind::Record` has its own generation slot (index 8, matching `KINDS`), `Done::Inspect` is reused and routed by `Kind`, and `refresh_head` cancels it and clears the pending field. Serial loading with N record tabs costs N frames and N round trips; acceptable.
- Contracts: `control_state` is unchanged, so docs/CONTROL-CHANNEL.md is intact. docs/SHELL.md S4 matches the saved form (`{"kind":"Inspector","record":".."}`) and lists the known limits.

### 10. Test gaps

`record_tab.rs` covers open, reopen, close, round trip and Shift+Enter well. Missing, in order of value:
1. A record tab open, then `open_repo` of a second repository (finding 1); assert `records` is empty and `is_settled` becomes true.
2. A record tab, then `set_revision`, then `refresh_head` (F5): the answer matches the new revision and the pending field clears.
3. The narrow window (width < 900): open, close and widen (finding 4).
4. A layout with a bad record tab (finding 3).
5. A record tab for an id that does not exist (absent answer, no loop).

## Outcome (lead, 2026-12-17, e9f5ad6)

| # | Outcome |
|---|---|
| 1 | Fixed: `Model::reset_view_state` is the one reset for `install` and `refresh_head`; test `opening_another_repository_drops_the_record_answers` |
| 2 | Fixed: a record tab shows "Viewing <rev>" alone |
| 3 | Fixed: a record only with kind Inspector and a non-empty id; a layout with a bad record tab is refused whole and the default layout loads (the same as any other bad layout); duplicates are dropped; egui ids from kind and record |
| 4, 5 | Fixed: a record tab closes in both docks; focus returns to the Queue when the focused tab is gone. The X path has no test of its own; it shares the helper with Ctrl+W |
| 6 | Fixed: answers of another revision are dropped, so the tab shows the empty state until the new answer arrives (a "loading" line is not drawn yet) |
| 7 | Kept: the first click of a double click must select, because egui cannot tell it from a single click without delaying every selection. Shift+Enter keeps the selection |
| 8 | Fixed: `want_records` is computed at the end of the frame |
| 9 | Fixed in d49519a (debt batch): `PanelAction::OpenRecord` is the one route; `toggle_region`, `close_focused`, `refresh_requested` and `reset_layout` are actions queued with `Model::request` and applied by `PulseApp::apply_action` at the same point of the frame as before (`apply_requests` by phase: refresh at frame start, region and record after the dock, close at frame end, layout reset at finish). `open_dialog` stays a field: it is state that the card and Ctrl+O read and toggle, not a one-shot request. The lead's review found Ctrl+W queuing a close on the start screen, which a queue would repeat once per press; fixed with test `polish2::ctrl_w_on_the_start_screen_queues_nothing`. Test of the one route: `record_tab::the_explorer_and_ctrl_k_open_the_same_record_by_one_route` |
| 10 | Tests added for opening another repository, a revision change and F5, the narrow dock, a bad layout and an unknown id (`ui/tests/record_tab.rs`, `persist.rs`) |
