# Review of SHELL S2 and S3 (SH2)

**Status: record** of 2026-12-16 · not updated

Scope: commits 1413684, 7d6ddd2 and e7f883a, against docs/SHELL.md steps S2 and S3. Reviewed in a `git archive e7f883a` export (scratchpad `r2`); the shared tree was not touched and nothing was committed.

Tags: `[run]` = reproduced by a scratch test in the export (not added to the tree); `[read]` = from the code, not run.

Method notes: `cargo test -p pulse-ui` passes (90 passed, 1 ignored, 12 binaries). `cargo test -p pulse --test view outline` passes 6/6. Scratch tests live only in the export: `ui/tests/r2_scratch.rs` (its toggle and restart lines ran without a session, so they are invalid and were rerun), `ui/tests/r2_scratch2.rs`, `ui/tests/r2_scratch3.rs`.

## Findings, most severe first

| ID | kind | where | input | observed or expected | check |
|---|---|---|---|---|---|
| SH2-1 | bug | ui/src/lib.rs `PulseApp::toggle`, `ui_value`, `with_state`; doc comment on `hidden_left` | Ctrl+B hides Explorer, the state is saved, the window restarts | Observed: after the restart Explorer is absent, `hidden_left` is None, status "Layout restored"; Ctrl+B then says "no Explorer tab to hide". The hidden tabs are not in the saved dock. Expected: the region comes back after a restart. The comment "a restart shows every region" is false. | [run] R2-F |
| SH2-2 | bug | ui/src/lib.rs `with_state` (layout load); panels.rs `rail`; `Tab::is_closeable` | A saved layout from before S2 (four tabs, no Explorer), or closing the Explorer tab with X or Ctrl+W | Observed: the layout loads with no Explorer, and nothing adds it back. The rail has R (no action), P (Ctrl+O) and a disabled L. Ctrl+B only says to use Ctrl+Shift+0, which resets the whole layout. Expected: S2 says old layouts still load; the Explorer should be added when missing, or the rail should be able to show it. | [run] load (R2-G); [read] rail and close |
| SH2-3 | bug | ui/src/lib.rs `draw`: the session-None early return runs before `model.toggle_region.take()`; `handle_keys` | Ctrl+B on the start card (no project open), then open a project | Observed: `toggle_region` stays `Some(Left)` on the start card, and on the first frame after a project opens the left region is hidden. Expected: the key does nothing on the start card, or the request is cleared. | [run] R2-J |
| SH2-4 | bug | ui/src/lib.rs `PulseApp::toggle` edits `self.dock`; `draw` draws `dock_narrow` below `NARROW_WIDTH` (900) | Window 800 px wide, Ctrl+J | Observed: the wide dock loses History, the drawn narrow dock keeps it, nothing changes on screen, but the status says "bottom region hidden (Ctrl+J shows it)". The region is missing after widening. Ctrl+B in narrow hides the wide Explorer silently, since Explorer is not in `dock_narrow`. Expected: act on the drawn dock, or say the key does not apply in narrow. | [run] Ctrl+J (R2-H); Ctrl+B [read] |
| SH2-5 | risk | ui/src/panels.rs `explorer`, lines 1035 and 1040 | Explorer visible, 300 project folders | `std::fs::canonicalize` runs for every entry on every frame, including rows scrolled out of view. Measured: about 40 µs per call, 11.9 ms per frame for 300 entries (debug test binary; std is prebuilt, so release is probably lower but not measured). An unmounted drive or a slow share can stall the UI thread. Expected: canonicalize once, at scan time on the worker, or compare normalised paths computed there. | [run] cost (R2-I); stall [read] |
| SH2-6 | risk | ui/src/lib.rs `open_repo` -> `install` -> `Session::open` | Click a project in the Explorer | The click does not wait for the worker: the old worker gets Quit, and its late answer is dropped with its channel. But `Session::open` (git reads) runs on the UI thread during the frame. Not timed. The `worker.rs` header says a frame never waits for git. | [read] |
| SH2-7 | risk | ui/src/lib.rs `rescan_projects` (lines 238-239; called by Ctrl+O, rail P, the dialog) | Ctrl+O with a folder holding many projects | Observed: `self.projects.scan()` runs on the UI thread. docs/SHELL.md S1b says the scan runs on the worker (846 ms for 5000 folders). Expected: as documented, or the doc corrected. Not timed. | [read] |
| SH2-8 | risk | ui/src/lib.rs `refresh` (outline submit); panels.rs `outline_tree` (no key check) | Change the revision with Explorer open | Observed: for at least one frame the Explorer shows the previous revision's 98 records under the new revision, with no loading line. After the answer it shows 8 (the first commit). Expected: "reading records" while the key differs, or a key check in `outline_tree`. | [run] R2-K |
| SH2-9 | risk | ui/src/lib.rs `draw`, line 1175 (`want_outline` read from `self.dock`) | Narrow window while Explorer is still in the wide dock | Observed: `want_outline` is true and the outline is read (98 records), though no Explorer is drawn. Expected: read only when the drawn dock shows Explorer, as S3 says. Cost is one read per revision, so low. | [run] R2-H2 |
| SH2-10 | nit | ui/src/lib.rs `toggle` (slot taken, filter leaves nothing, silent return) | Ctrl+B (hide), Ctrl+Shift+0, then Ctrl+B | Observed: the stale slot is consumed by the first press, which hides nothing and sets no status; a second press hides. No duplicate tabs: hide, reset, Ctrl+J, Ctrl+J leaves the dock with zero History tabs and the slot holding one. Expected: reset clears `hidden_left` and `hidden_bottom`. | [run] R2-E2, R2-E3 |
| SH2-11 | nit | ui/tests/projects_dialog.rs `ctrl_b_and_ctrl_j_hide_and_restore_the_side_regions` | The test's own sequence | The test compares sorted lists of tab lists per leaf, not node paths. A restore that puts Explorer on the other side, or in another leaf order, would pass. Expected: compare each tab's node path too. For the order B, L, B, L the node paths did match in a scratch run. | [read]; [run] R2-C2 |
| SH2-12 | nit | ui/src/lib.rs `handle_keys` and `Model::toggle_region` (one `Option`) | Ctrl+B and Ctrl+J consumed in the same frame | Read: a single slot, so the second assignment overwrites the first and one region would not toggle. Not reproduced: raw key events queued into one frame hid both regions in kittest. Unverified in the real window. | [read]; [run] did not reproduce |
| SH2-13 | nit | ui/src/panels.rs `rail`; docs/SHELL.md section 5 | The rail | "R" does nothing. The doc lists a Queue item and a pending count per item; neither is built. LINKZ stays disabled (see checked list). | [read] |
| SH2-14 | nit | ui/src/worker.rs `KINDS`, `gens`, `Kind as usize` | A future `Kind` variant | Correct today: `KINDS` has 7 entries in enum order and `gens` is sized from it. Nothing checks that `KINDS` lists every variant in enum order, so a missing entry gives an index panic or a wrong generation slot. | [read] |
| SH2-15 | nit | src/view.rs `Session::outline` sort | Records Q-2 and Q-10 | Sorted as plain strings, so Q-10 comes before Q-2. The S3 text says "sorted by id"; the test checks only the same string order. Decide whether natural order is wanted. | [read] |
| SH2-16 | nit | ui/src/lib.rs `handle_keys`, Ctrl+B and Ctrl+J (no focus check) | Ctrl+B while the Queue filter or the dialog path has focus | Toggles the region, as Ctrl+W and F5 already do. Likely acceptable; the doc should say so. | [read] |
| SH2-17 | nit | ui/src/panels.rs `explorer`, click handling | Click a Missing or NotARepository entry | Ignored silently (the `ok` check). `open_selected_project` gives a note for the same case. | [read] |

## Checked and correct

- `default_dock`: four regions as documented (Explorer left, Queue centre, Inspector and Evidence right, History bottom); the `split_*` return order matches the code. Geometry not checked visually (see Not run). [read]
- A layout saved with Explorer loads in this build. [run] R2-G
- An old four-tab layout loads (Queue present, so the check passes), with no Explorer (consequence in SH2-2). [run] R2-G
- Ctrl+B on a leaf that holds the Queue is refused and Explorer stays. [run] R2-A
- Ctrl+B after closing Explorer changes nothing and says so. [run] R2-B
- Hide, restore, hide, restore for B, L, B, L gives the same node paths as the default layout. [run] R2-C2
- Two Ctrl+B presses in separate steps give two toggles; the first is not lost. This is not a true same-frame test. [run] R2-D2
- Ctrl+Shift+0 while hidden does not duplicate tabs (the filter in `toggle` drops tabs already present). [run] R2-E3
- LINKZ stays disabled: `add_enabled(false, ...)` gives no click, no focus, and the disabled hover text. [read]
- `is_pending` with outline: an Explorer closed mid-job settles with no hang; the worker `Stopped` branch clears `pending_outline`. [run] R2-L; [read] the branch
- F5 clears the outline, resubmits, and shows the same 98 records again. [run] R2-K1
- Opening another project: `install` clears `outline` and `pending_outline` and drops the old worker, so an old answer cannot reach the new project. [read]
- Generation check: each submit bumps the generation, and the one live answer matches `pending_outline`. [read]
- Outline cost: about 24 ms per call in the debug build, on the worker, once per revision change (not per frame). [run] R2-M
- `Session::outline`: the six `tests/view.rs` outline tests pass (98 records, agreement with `inspect` for all of them). [run]
- The ui suite passes (90 passed, 1 ignored). [run]

## Not run

- The walkthrough (16/16) and attack (20/20) on a real Windows window, and the snapshot tests (they need a GPU and the `snapshots` feature).
- Mouse drag of Explorer into the Queue's leaf (simulated through the dock API instead).
- Narrow-width Ctrl+B and the drawer model of UX.md (not built).
- Timing of `Session::open` (SH2-6) and of the project scan on the UI thread (SH2-7).
- `canonicalize` in release and on a slow or unmounted path (SH2-5).
- Duplicate ids between a record and a registry claim in the outline.
- Whether the default split fractions (0.17, 0.72, 0.6, 0.55) match PULSE_SEED.html.
- The core test suite beyond `view outline`.
- Ctrl+B typed into a text field in the real window (SH2-16).

## Lead's status (2026-12-16)

| ID | Status |
|---|---|
| SH2-1 | Fixed: the saved layout has hidden regions put back. Test `sh2_1_...` fails on the old code. |
| SH2-2 | Fixed: Ctrl+B or Ctrl+J with no Explorer or History tab brings it back. Test `sh2_2_...`. |
| SH2-3 | Fixed: the toggle keys are read only with a repository open. Test `sh2_3_...`. |
| SH2-4 | Fixed: in the narrow layout the toggles refuse with "widen the window to hide or show regions". No test. |
| SH2-5 | Fixed in 05d8ff8: the open project is marked when the list or the repository changes. |
| SH2-6 to SH2-9 | Open risks, recorded. SH2-7 is S1b in docs/SHELL.md; SH2-6 is D37 (opens run on the UI thread). |
| SH2-10 to SH2-17 | Open nits, recorded. |
