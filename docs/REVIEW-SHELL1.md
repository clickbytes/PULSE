# Review of 4f60a6e: start dialog over the project list (SH1)

Scope: `git show 4f60a6e`, checked against docs/SHELL.md sections 3 and 4 and D40 in docs/DECISIONS.md. The committed sources were exported with `git archive` into a scratch copy, so the shared tree and the lead's working-tree edits were not read or changed. Budget: 30 minutes.

Runs (scratch copy at commit 4f60a6e, debug build, CARGO_TARGET_DIR under the scratchpad):
- `cargo test -p pulse --test projects`: 17 passed.
- `cargo test -p pulse-ui --test projects_dialog`: 2 passed.
- Scratch checks, not added to the tree: `C:/Users/ppotepa/AppData/Local/Temp/claude/s/643139544036/scratchpad/r1-4f60/ui/tests/sh1_scratch.rs` (A1 to A5) and `C:/Users/ppotepa/AppData/Local/Temp/claude/s/643139544036/scratchpad/r1-4f60/tests/sh1_scratch_core.rs` (S1 to S4). Logs: `.../scratchpad/r1-sh1-scratch.log` and `.../scratchpad/r1-sh1-core.log`.

Line references are to the committed files: `src/projects.rs`, `ui/src/lib.rs`, `ui/src/panels.rs`.

## Findings, most severe first

| ID | kind | where | input | observed or expected | [run] or [read] |
|---|---|---|---|---|---|
| SH1-1 | bug | ui/src/panels.rs `open_card`: the row frame gets `.interact(Sense::click())` after its x button is drawn. egui 0.38.1 (`hit_test.rs` `find_closest_within`) gives a tie to the later widget, so the row frame wins the click. | Click the x of a pinned, healthy row (A1). Same on a row with origin Both (A2). | Observed: the repository opens (session set), the row stays, and the note still says "added project". Expected: the row is removed and nothing opens. With the mouse, no row can be removed. | [run] A1, A2 |
| SH1-3 | bug (wrong project) | ui/src/lib.rs `handle_keys` dialog branch: Enter opens the typed path only when `path_field_focused`; otherwise it calls `open_selected_project()`. | Type path B in the path field, Tab to the Open button, press Enter. The highlighted row is A. | Observed: A opens (status "opened ...A"). Expected: B opens, as the Open button says. Enter also never presses Add project or Add folder; it opens the highlighted row instead. | [run] A4 |
| SH1-2 | bug (spec gap) | ui/src/lib.rs, ui/src/panels.rs: no Delete handler. `git grep Key::Delete 4f60a6e -- ui/src` finds nothing. | Select a pinned row, press Delete. | Expected (docs/SHELL.md section 4: "Delete removes a pinned entry"): the entry is removed. Observed: nothing. With SH1-1, a pinned entry cannot be removed in the window at all. | [read] |
| SH1-4 | bug (data loss, rare trigger) | src/projects.rs `check_new` stores `identity(p)`, the canonical path. `plain()` leaves a non-UTF-8 path unchanged. ui/src/lib.rs `ui_value`: `serde_json::to_value(&self.model.projects).unwrap_or(Value::Null)`. | Windows: a folder whose name has an unpaired surrogate, pinned through a junction to it. | Observed: `add_pinned` accepts it; `to_value` fails; the state file is saved with `projects: null`; on reload the list is empty, so every pinned entry and root is lost. Expected: refuse the path with a message, and never write null over the list. | [run] S2 |
| SH1-5 | bug | ui/src/lib.rs `handle_keys`: the global key block (Ctrl+R, Ctrl+K, Ctrl+S, Ctrl+W, F5, Ctrl+Shift+0) runs before the dialog branch, and the branch does not stop it. | Repository open, Ctrl+O, then Ctrl+R. | Observed: `picker_open` is true, so the revision picker opens over the dialog. Expected: the dialog takes the keys. By reading, Ctrl+W (closes the focused tab) and F5 also reach the panels behind. The panel keys J, K, Home, End and Tab do not reach them, because the dialog branch returns first. | [run] A5 (Ctrl+R); the rest [read] |
| SH1-6 | risk | src/projects.rs `scan()`, called at startup, at Ctrl+O, at the Open button, and after each add or remove. It costs one canonicalize per repository plus a stat per child. | A root with 5000 folders, 2500 of them repositories, debug build. | Observed: 846 ms on the UI thread (`add_root` alone takes 0.19 ms). R-SH1 says to move the scan to the worker once it is measured above one frame. Release timing not measured. | [run] S1 |
| SH1-7 | risk | src/projects.rs `remove()` removes the identity from both lists. ui/src/lib.rs `remove_project` then prints "removed ... from the list". | A pinned project inside a projects folder (Origin::Both), its x, once SH1-1 is fixed. | Observed by reading: the pin is removed, the folder still finds the child, so the row stays as Root under a note that says it was removed. Expected: the note says the row is still listed under the folder, or the x is not offered for Both. | [read] |
| SH1-8 | risk | src/projects.rs `remove()` also drops a pinned entry with the same path. A root's x in ui/src/panels.rs calls it. | A state file (hand-edited or older) with one path in both `roots` and `pinned`; click the root's x. | Observed: one call removes both (S4). Expected: only the entry that was clicked. `check_new` refuses such a pair when adding, so this needs a hand-made state file. | [run] S4 |
| SH1-9 | risk | src/projects.rs `repositories_under`: the name is `to_string_lossy()`, the path keeps the OsString. ui/src/lib.rs `open_selected_project` opens `e.path.display()`, which is lossy. | A child folder with an unpaired surrogate in its name, holding `.git`. | Observed: listed as "b" plus a replacement character, with a path that is not UTF-8 (S3). Opening sends the lossy text, so the open fails, or, if a folder with a U+FFFD name exists, that folder opens. Expected: refuse the entry, or open by its real path. The listing part is [run]; the open part is [read]. | [run] S3; [read] |
| SH1-10 | risk | ui/src/lib.rs: `project_sel` is an index into `visible_projects()`, not an identity. | Highlight the third row, then click Add project with a new pinned folder (pinned rows come first). | Observed by reading: the highlight moves to the row that was above, and Enter opens it. Expected: the selection stays on the same entry. | [read] |
| SH1-11 | risk (tests) | tests/projects.rs and ui/tests/projects_dialog.rs. | Not an input. | `removing_a_projects_folder...` calls `remove_project` directly, not the x. No test presses an x, Delete, Enter on a focused button, Enter in the path field, Ctrl+R with the dialog open, or uses a non-UTF-8 name. The 17 and 2 tests would not catch SH1-1 to SH1-5. | [read] |
| SH1-12 | risk | ui/src/lib.rs `draw`: the dialog is an `egui::Window` with no modal layer. | Dialog open over a repository; click a queue row outside the dialog. | Observed by reading: the click reaches the panel behind, and the dialog stays open. The spec does not say whether the dialog is modal; decide. | [read] |
| SH1-13 | nit | ui/src/lib.rs `handle_keys`: ArrowDown and ArrowUp are consumed in the filter field, so the caret cannot move with them. The first ArrowDown in the path field both leaves the field and moves the selection one row. | ArrowDown from the path field. | Expected, probably: leaving the field only. | [read] |
| SH1-14 | nit | ui/src/lib.rs `handle_keys`: `else if enter { open_selected_project }`. | Enter with an empty path field focused. | Opens the highlighted row without any visible sign. Decide whether it should do nothing. | [read] |
| SH1-15 | nit | ui/src/lib.rs `with_state` runs the scan once at startup; the start screen never rescans. | A folder created while the start screen is shown. | The list is stale until Ctrl+O or a change. Section 4 says the scan runs when the dialog opens. | [read] |
| SH1-16 | nit | src/projects.rs `repositories_under`: `name.starts_with('.')` only. | A Windows folder with the hidden attribute that holds `.git`. | Listed. Section 4 says "hidden folders skipped"; decide whether hidden means the attribute. | [read] |
| SH1-17 | nit | src/projects.rs `from_value` accepts relative paths. | Hand-edited state with a relative pinned path. | `identity()` and `health()` resolve it against the process working directory, so it shows as missing or as another folder. Expected: drop it or make it absolute on load. | [read] |
| SH1-18 | nit | ui/src/lib.rs `handle_keys` runs before the filter field applies this frame's typed text. | A character and Enter in the same frame. | Enter acts on the filter text of the previous frame. Rare; needs same-frame input (a scripted control channel could do it). | [read] |

## Checked and correct

- Depth 1: `repositories_under` reads only the root's own entries and never recurses, so symlink or junction loops cannot recurse. Test `discovery_lists_direct_repositories_only` passes.
- Hidden dot-folders are skipped: `hidden_children_are_skipped` passes.
- `.git` as a directory or as a file counts (`is_repository_accepts_a_git_directory_or_file` passes). Plain folders and files are not listed.
- A missing root reports "missing" and its pinned projects still list (test passes). A root that is a file reports "cannot be read" (test passes). `add_*` refuses a file, a missing folder and a duplicate (test passes).
- De-duplication by canonical path: a trailing `.`, case on Windows, a repeated root read once, and a pinned project under a root shown once as Both (tests pass).
- Nested roots: a repository is listed once, under the first root in list order (test passes).
- Junction children are followed and listed, and their canonical identity de-duplicates them (test passes).
- Order: pinned first, then roots in list order, names sorted case-insensitively (test passes).
- `from_value`: non-array fields become empty, non-string and empty items are skipped, unknown fields are ignored, a non-object gives an empty list (test passes). A state file without `projects` loads: `layout.get("projects")` is read only when present (lib.rs around line 921). [read]
- The scan writes nothing: `scan_changes_nothing_on_disk` passes. The scan uses only `read_dir`, `metadata`, `canonicalize` and `exists`, and never runs git. [read]
- Trailing separators and relative paths given to `add_*` are canonicalized to absolute paths (`add_stores_an_absolute_canonical_path` passes; trailing separator by reading).
- A missing or non-repository entry is refused with its reason, and nothing opens (test 1 checks "is missing"; the rest by reading).
- Selection after remove: `rescan_projects` clamps the index to the last visible row, and a filter change resets it to 0. [read]
- Enter in the filter field opens the highlighted visible entry: test 1 passes (filter "half", then Enter opens half-life-3).
- Esc closes the dialog over an open repository (test 1 passes).
- The list is saved with no repository ever opened: test 1 adds projects, saves, restarts, and the list is back before any repository is opened (passes). `on_exit` also calls `save_now`.
- A root's x removes the folder and its repositories from the list and leaves the disk alone: A3 shows roots empty and `alpha/.git` still on disk.
- A click on a row opens it: A1 shows the row frame receives the click (this is the cause of SH1-1).
- The dialog branch returns before the panel keys, so J, K, Home, End and Tab do not reach the panels while the dialog is open. [read]
- `scroll_to_me` is called on the selected row inside the ScrollArea, once per arrow press, so the row should scroll into view. [read, not run]

## Not run

- A fix for SH1-1; the x on a Both row after such a fix (SH1-7).
- Enter in the path field with text (positive control) and ArrowDown from the path field.
- The scroll position after ArrowDown in a long list. No assertion on scroll offset was written.
- Mouse click-through behind the dialog (SH1-12).
- Ctrl+W, Ctrl+S, F5 and Ctrl+Shift+0 with the dialog open (SH1-5 beyond Ctrl+R).
- Loading an old state file without `projects` (read only; the persistence tests were not run).
- Real junction loops, UNC paths, a slow or offline share, a permission-denied root, names over 255 characters, the Windows hidden attribute.
- Scan time in a release build (SH1-6 is debug only), and scan time with a root that is a slow share.
- Opening a repository with a non-UTF-8 name (SH1-9 open part).
- The 1-second autosave window: a crash within a second of an edit loses it.
- The full workspace test suite, clippy, and the rest of `pulse-ui`. Only the two named test files and the scratch checks were run.

## Lead's status (2026-12-16)

| ID | Status |
|---|---|
| SH1-1 | Fixed: the row's click is registered before its contents (`scope_builder` with a click sense), so Remove wins its own clicks. Test `sh1_1_...` fails on the old code. |
| SH1-2 | Fixed: Delete removes the selected pinned project when no text field has focus. Test `sh1_2_...`. |
| SH1-3 | Fixed: the dialog takes Enter only from its two text fields or when nothing has focus; a focused button keeps it. Test `sh1_3_...`. |
| SH1-4 | Fixed: the list is written as text, lossily, so one non-UTF-8 path cannot write `null` over it. No test (needs a junction to a name with an unpaired surrogate). |
| SH1-5 | Fixed: while the dialog is over an open repository the shell keys (Ctrl+K, Ctrl+R, Ctrl+S, Ctrl+W, F5, Ctrl+Shift+0) wait; F1, Ctrl+O and Esc work. Test `sh1_5_...`. |
| SH1-6 | Open, as R-SH1: 846 ms for a root of 5000 folders in a debug build. Moving the scan to the worker is a step S1b in docs/SHELL.md. |
| SH1-7 to SH1-18 | Open nits and risks, recorded. |
