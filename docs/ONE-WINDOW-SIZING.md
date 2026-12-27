# One window for a repository of records and for a lab: size of the work

**Status: plan** · done: #46 to #56, the repository drawn in the frame of the lab window behind `PULSE_NEW_FRAME=1` (`ui/src/solution/repo/`); left: #57, the new frame as the only one.

The column "New window today" and the other words "today" are of 2026-12-26, before the tasks were done. This is the analysis behind the epic #33, made on 2026-12-26 by reading the code at the merge of pull request #44. Nothing was compiled or run for it. "New window" means the lab window (`ui/src/solution/`). In the tables, "there" means the ability works today in a form a repository of records could use once it stands in that frame; most "move" rows have no counterpart that reads a repository. The open work and the questions for the owner are in the issues, not here.

## 0. The main finding

The new window is drawn from a loaded lab (`SolutionView`): `Board` in `ui/src/solution/board.rs` holds it, and the tree, tabs, pages and Details read it. The old window is drawn from `Model` (`ui/src/model.rs`, `worker.rs`), which answers from git at a chosen revision: queue, inspector, outline, graph, later corrections. So #33 is not "open a repository as a one-project lab": that would lose revisions, the queue and the reliance view (not checked: whether `source::read` could ever read an older revision for this). The proposal is a second, smaller face of the workbench in `ui/src/solution/repo/`, built from the same parts (`look::*`, `look::workbench::frame`, `workbench_layout`) and fed by the unchanged `Model`, `Command` and control channel. It must live under `solution/` because the look parts are `pub(in crate::solution)`.

## 1. Inventory of the old window

### 1.1 Frame and layout

| # | Ability | Old code (file, function) | New window today | Proposal |
|---|---|---|---|---|
| 1 | Default places: Explorer left, Queue centre, Inspector and Evidence right, History below | `shell.rs` `default_dock`, `lib.rs` `draw` | `look::workbench::frame`, `workbench_layout::Layout` | move |
| 2 | Drag a tab to any place, split a region, float a tab | `lib.rs` `draw` (egui_dock `DockArea`), `shell.rs` `Viewer` | nothing (fixed places, one editor split) | drop: the fixed places and the editor split replace it |
| 3 | Drag the borders to resize; side columns kept within limits | `shell.rs` `clamp_sidebar`, `clamp_inspector` | `frame` scales the sides; no drag seen | move (check first whether the lab window can resize; if not, both faces need it) |
| 4 | Hide or show the left region, Ctrl+B | `shell.rs` `PulseApp::toggle`, `keys.rs` | `layout_bindings` Toggle(Left) | there |
| 5 | Hide or show the bottom region, Ctrl+J | same | `layout_bindings` Toggle(Bottom) | there |
| 6 | Narrow window (under 900 px): one column of tabs, Ctrl+B shows Explorer | `shell.rs` `narrow_dock`, `toggle`, `sync_narrow_record_tabs` | `workbench_layout::compact_rail`, `frame` narrow | there (the frame); the content must be checked narrow |
| 7 | Reset the layout, Ctrl+Shift+0 and command | `shell.rs` `apply_action` ResetLayout | `LayoutCommand::Reset` | there |
| 8 | Activity rail: Research mark, Projects, LINKZ (disabled stub), Help, Explorer, History | `panels.rs` `rail` | `workbench_layout::rail` | move (LINKZ stub: drop, it does nothing) |
| 9 | Top bar: logo, repository name, long names cut with hover | `panels.rs` `top_bar` | `title_bar`, `command_center` | move |
| 10 | Top bar: "Open…" button | `top_bar` | More menu "Projects" leads to the old card (`controls.rs` `more`) | move |
| 11 | Top bar: revision button `label · commit` | `top_bar` | nothing yet | move |
| 12 | Top bar chips "Needs author · N" and "Ready", with a failed count shown as error | `top_bar`, `filter_chip` | nothing yet | move |
| 13 | Breadcrumbs: kind and selected id; open document or relations target | `panels.rs` `breadcrumbs` | `look::breadcrumb` | move |
| 14 | Status bar: folder, revision, message, "Error:" line | `panels.rs` `status_bar` | `look::status_bar` | move |
| 15 | Status bar: "HEAD moved to …; F5 reads it" | `model.rs` `head_note`, `lib.rs` `check_head_when_due` (focus and every 10 s) | nothing yet | move |
| 16 | Status bar: which panel has the keys | `status_bar` | nothing | drop: the frame shows focus on the part itself |

### 1.2 Opening and projects

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 17 | Start screen when no repository is open | `panels.rs` `start_screen`, `open_card` | lab setup and startup list only | move |
| 18 | Open dialog over an open repository (Ctrl+O, rail, top bar, palette) | `lib.rs` `draw` ("Open" window), `keys.rs` | nothing (Ctrl+O is not bound in the lab window) | move |
| 19 | Project list with origin and health ("missing", "not a repository") | `panels.rs` `card_body`, `model.rs` `rescan_projects`, `poll_scan` | nothing yet | move |
| 20 | Filter the project list | `card_body` | nothing yet | move |
| 21 | Open a typed path (field, Enter, button) | `card_body`, `model.rs` `open_repo` | setup form opens a lab file only | move |
| 22 | Add project (pin) and Add folder (scan) | `model.rs` `add_project` | nothing yet | move |
| 23 | Remove a pinned project (button, Delete) or a projects folder | `model.rs` `remove_project` | nothing yet | move |
| 24 | Recent repositories (5) | `card_body`, `model.rs` `install_source` | recent labs in preferences | move |
| 25 | "Research solution…" and Ctrl+Shift+O: switch to the lab window | `card_body`, `lib.rs` `draw` | More menu "Projects" goes the other way | move |
| 26 | Arrows, Enter and Delete in the project list | `keys.rs` `handle_keys` | nothing yet | move |

### 1.3 Explorer (left)

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 27 | PROJECTS section: open project first, click another to open it | `explorer.rs` `projects`, `open_row` | nothing yet | move (into the Open dialog and a switcher in the panel head) |
| 28 | "Add project" row | `explorer.rs` `projects` | nothing yet | move (with row 18) |
| 29 | RECORDS tree by kind with totals; kinds over 12 start folded; fold state per project | `explorer.rs` `records`, `group` | `Board::record_list` (`board/pages.rs`), explorer tree (lab only) | move |
| 30 | Click a record selects, double click opens its tab | `group` | tree and list rows open pages | move |
| 31 | KNOWLEDGE counts: Needs author, Ready (unfiltered) | `explorer.rs` `knowledge` | nothing yet | drop: the same two counts stand on the Queue filters |

### 1.4 Queue

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 32 | Table ID, STATUS, TITLE with kind icon, groups "Needs you" and "Waiting", "N shown of M" | `panels.rs` `queue` | `look::table`; review queue shows lab items only | move |
| 33 | Chips of other needs on a row | `queue`, `other_needs` | nothing yet | move |
| 34 | Click selects, double click opens a tab; the selected row is scrolled into view | `queue` | nothing yet | move |
| 35 | J/K, Up/Down, Home, End over rows | `keys.rs` | tree keys only (`explorer/view.rs`) | move |
| 36 | A and E toggle the two filters | `keys.rs` | nothing yet | move |
| 37 | Unreadable files: count and list on hover | `queue`, `problems_text` | "warnings" in the More menu | move |
| 38 | Loading line, error line, two different empty messages; old rows greyed while loading | `queue` | `look::empty` | move |
| 39 | Badge with the number of queue rows on the Queue tab | `shell.rs` `Viewer::badge` | panel counts (`workbench_layout::Counts`) | move |

### 1.5 Inspector (selection preview)

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 40 | Id, kind, title, status, record warnings, lead paragraph as plain text | `inspector.rs` `inspector_body`, `header`, `first_paragraph` | Details of lab things (`explorer/details.rs`) | move |
| 41 | "Viewing <rev>; later corrections shown in amber" and "later correction: status" | `inspector_body` (`m.retro`) | nothing yet | move |
| 42 | "N status changes" link to History | `inspector.rs` `history_link` | nothing yet | move |
| 43 | Buttons "Open in tab" and "Show relations" | `inspector_body` | Details head tool Open (`DetailsTool`) | move |
| 44 | DIRECT RELATIONS in both directions, clickable | `inspector.rs` `relations_list`, `relation_run`, `linked_id` | Details connections (lab) | move |
| 45 | FIELDS grid; ids and lists as links and chips | `inspector_body`, `field_value` | document page "Metadata" card (`board/document.rs`) | move |
| 46 | Absent record box "<id> is absent at <rev>" | `inspector.rs` `absent_box` | nothing yet | move |

### 1.6 Record document tab

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 47 | A tab per record, one per id, closable; several at once | `shell.rs` `open_record_tab`, `close_record_tab`, `drop_duplicate_records` | `editor_strip::tab`, `board.rs` `draw_tabs` | there (the strip); move the content |
| 48 | Full document: title, id, kind, status, body by "##" sections, or statement | `inspector/document.rs` `show`, `markdown_sections` | `Board::document` (lab documents) | move |
| 49 | All record fields | `document_body` | Metadata card | move |
| 50 | Supporting records with status or "missing at this revision" | `document_body` | relationships card (lab) | move |
| 51 | Click the commit to copy it | `widgets.rs` `copy_identifier` | `widgets::identifier` | there |
| 52 | "Select record" and "Show relations · id" buttons; warnings | `document.rs` `show` | nothing yet | move |
| 53 | The document stays on its own record whatever is selected; scroll per repository, commit and id | `record_inspector`, `document.rs` | page state per tab | move |

### 1.7 Evidence

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 54 | "Rests on (n)" with kind, title, status, "missing", "also supports" | `inspector.rs` `rests_on` | nothing for records | move |
| 55 | "Rests on it (n)" | `rests_on_it` | where-used (lab only) | move |
| 56 | "Cited in prose (not reliance)" | `cited_in_prose` | mentions (`widgets::mentions`, lab) | move |
| 57 | Keys over sources, Enter selects, cursor scrolled into view | `keys.rs` (Tab::Evidence), `model.rs` `move_ev_cursor` | nothing yet | move |
| 58 | Three columns when wider than 700 px | `inspector.rs` `evidence` | none | drop: Details is a narrow column |

### 1.8 History

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 59 | Status timeline of the selected record (commit, status, newest first, count) | `inspector.rs` `history` | `history_page` shows experiment history; `look::timeline` | move |

### 1.9 Relations graph

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 60 | Graph of the selected record, or of a document's record; nodes by kind, labelled edges | `graph.rs` `relations` | `map_page` draws lab evidence only; `look::graph` | move (as a page) |
| 61 | 1 hop or 2 hops; counts; "?" help | `relations` | nothing yet | move |
| 62 | Zoom out, Fit, zoom in; scroll; zoom keeps the centre | `graph.rs` `zoom_buttons`, `relations` | to check in `look::graph` | move |
| 63 | Click a node selects; hover lists what it names; legend | `relations`, `legend` | `look::legend` | move |
| 64 | "Back to document" and Esc | `relations`, `keys.rs` | Back, Alt+Left | there (history), Esc: move |
| 65 | Enter on a document tab opens its relations | `keys.rs` (Tab::Inspector) | nothing yet | move |

### 1.10 Search, palette, revision

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 66 | Filter field: typing filters the queue | `panels.rs` `top_bar` | Find panel searches lab documents | move |
| 67 | Ctrl+K focuses it, text selected | `keys.rs` | Ctrl+K opens Find (`navigation.rs` `search_keys`) | move |
| 68 | Suggestion list: up to 8 records by id or title; arrows, Enter selects, Shift+Enter opens a tab | `suggest.rs` `items`, `keys`, `run`, `show` | palette Ctrl+P (`workbench_palette.rs`) lists lab pages | move |
| 69 | Suggestions run window commands (filters, revision, capture, reset, open, regions, refresh) | `suggest.rs` `RUNNABLE` | palette commands mode | move |
| 70 | Enter on a full identifier selects it, also outside the queue; otherwise "not an identifier" | `top_bar` | nothing yet | move |
| 71 | Esc restores the filter that Ctrl+K found | `suggest.rs` `restore_filter` | Esc restores the panel (`search_keys`) | move |
| 72 | Revision picker (Ctrl+R): HEAD, tags, typed revision | `panels.rs` `revision_picker` | nothing yet | move |
| 73 | F5: read HEAD again, or retry a path that failed to open | `model.rs` `refresh_head` | F5 reloads the lab (`mod.rs` `draw`) | move |
| 74 | Capture the selection at this revision, Ctrl+S | `keys.rs`, `pulse::command::apply` Capture | receipts and bookmarks are lab things | move |

### 1.11 Other keys, help, developer tool

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 75 | F1 or "?": list of keys from the command catalogue | `panels.rs` `help_overlay` | F1 opens the Help page | move ("?" too) |
| 76 | Tab and Shift+Tab move between panels | `keys.rs`, `PANEL_ORDER` | egui focus order | drop: normal focus order with a visible ring replaces panel focus |
| 77 | Shift+Enter opens the selected record in a tab | `keys.rs` | F12 "Open selected" | move |
| 78 | Ctrl+W closes the focused tab; refused for the Queue | `shell.rs` `close_focused_tab` | Ctrl+W `Action::ClosePage` | there |
| 79 | Esc closes picker, dialog, help, and takes focus from fields | `keys.rs` | per dialog | move |
| 80 | Theme DevTool (debug builds): F12 window, F11 A/B, `devtool …` commands, profiles, JSON, font load | `devtool.rs`, `suggest.rs` | not drawn in the lab window (`draw` returns first); F12 already means "Open selected" | move (one call to `devtool::show`; new keys) |

### 1.12 Saved state

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 81 | Repository, revision and its typed label come back | `lib.rs` `with_launch`, `pulse::view::UiState` | state file shared | there |
| 82 | Selection and filters come back | same | same | there |
| 83 | Dock arrangement, open record tabs, active tab | `lib.rs` `ui_value`, `shell.rs` `encode_layout` | `prefs.layouts` (places only) | move (places and open tabs; old dock: read record tabs once, then drop) |
| 84 | Recent repositories, pinned projects, projects folders | `ui_value` (`layout.recent`, `layout.projects`) | carried next to `layout.solutions` | there (keep the keys) |
| 85 | Unreadable state is said and left unchanged; a failed save is said; saved at most once a second and on exit | `lib.rs` `with_launch`, `save_now` | same file and code | there |

### 1.13 Command line and environment (`ui/src/main.rs`)

| # | Ability | New window today | Proposal |
|---|---|---|---|
| 86 | Repository path argument (one only); no argument opens the last one | same code | there |
| 87 | `--map`, `--state`, `--size`; unknown option refused | same code | there |
| 88 | `--control`, `--control-token-file`, `--control-write-root` | same code; see section 3 | there |
| 89 | `PULSE_WINDOW_OFFSCREEN`, `PULSE_RENDERER`, `WGPU_ADAPTER_NAME`, `PULSE_SLOW_FRAME_MS` | same code | there |

### 1.14 Control channel

| # | Ability | Old code | New window today | Proposal |
|---|---|---|---|---|
| 90 | `state`: ui, queue, inspector, retro, revisions, answered when views have settled | `lib.rs` `control_state`, `flush_deferred` | refused ("repository controls are inactive") | there once the repository face is not "solution active"; extend (section 3) |
| 91 | `command`: set_revision, select, select_next, select_prev, set_filter, set_filter_text, two filter toggles, capture, reset_layout | `lib.rs` `control_command` | refused | there (same) |
| 92 | `screenshot` | `lib.rs` `service_control` | works | there |

**Count: 92 rows: 68 move, 19 there, 5 drop** (rows 2, 16, 31, 58, 76; row 8 also drops the LINKZ stub). Rows marked with two words count by the first.

## 2. How the two faces are chosen today

- Start: `ui/src/main.rs` `main` calls `PulseApp::with_state` or `with_mapped_solution_state`; both go to `lib.rs` `with_launch`. The path is the argument, else `saved.repo`. `solution::is_manifest` (any `.json` file) sends it to `Studio::open`, else `PulseApp::new` opens it as a repository. With no argument, a saved last lab is reopened (`reopen_research`), and with no saved repository a registered lab starts (`start_if_registered`).
- Each frame: `lib.rs` `draw`: if `model.solution.active` (a flag of `Studio`), `solution.draw` draws the new window and returns early (keys, model refresh, DevTool and help of the old face are skipped). Otherwise the old face: `handle_keys`, `Model::refresh`, then `panels::start_screen` when there is no session, else top bar, rail, breadcrumbs and dock.
- Switches: lab to repository by "Inspect Git record" (`inspect`, `entered_records`) and More > Projects (`active = false`); back by Ctrl+Shift+O, Alt+Left, "Back to Research", "Research solution…".
- Shared: one state file (`pulse::state::State`) holding `UiState` (repo, revision, selection, filters) and an opaque `layout` value: `dock`, `recent`, `projects`, `solutions` (the lab preferences, including language `pl` and `layouts` per lab). The theme and `Model.recent` are shared; the lab window's tabs and history are its own.
- **Smallest change:** in `draw`, where the old face draws top bar, rail, breadcrumbs and dock, call one function `solution::repo::draw(ui, &Model, &mut RepoFrame, &mut out, &mut acts)` when a new field `PulseApp::repo_frame` is set. Its first version puts the existing functions into the new places: `panels::explorer` left, `panels::queue` and `panels::history` as two bottom panels, `panels::inspector` and `panels::evidence` in Details, `panels::record_inspector` and `graph::relations` as tabs. `solution.active` stays false, so commands, keys, the worker and the control channel go on unchanged. `want_records`, `want_graph` and `want_outline` must then come from the new tab list instead of the docks. Nothing is lost on the first day except docking; each panel is restyled later in its own file.
- The flag stays off by default (tests set it; `PULSE_NEW_FRAME=1` for off-screen runs) until the last issue.
- Saved state trap: `with_launch` rejects a dock without a Queue tab, and `split_layout` treats an object without `dock` as a dock. The new keys must be added beside the old ones, and the switch issue must change both readers.

## 3. Control channel

Today: three operations (`state`, `command` with the ten `Command` variants, `screenshot`), in `ui/src/control.rs` (protocol, strict field list, limits) and `lib.rs` `service_control`. All except `screenshot` are refused while the lab window is shown.

| Command | Meaning in the new window over a repository |
|---|---|
| select, select_next, select_prev | same: queue selection, shown in Details |
| set_filter, set_filter_text, toggle_author_filter, toggle_ready_filter | same: the queue filters |
| set_revision | same |
| capture | same |
| reset_layout | same, resets the places of the frame |

In the lab window none of them has a meaning, and they should stay refused there.

What an off-screen check still needs:
1. `state` gets a `window` part: face (lab or repository), places (which panel, open or closed), tabs, active tab. Without it a check can only compare pictures.
2. `{"op":"open","target":{"record":"C-0013"}}`, also `{"relations":"C-0013"}` and `{"page":"help"}`: today nothing in the channel can open a tab (double click only).
3. `{"op":"show","panel":"history"}` for the bottom and left panels.
4. "Click a row" is covered by `select` plus `open`; no click by screen position is proposed (it would need layout knowledge in the client and widens what the channel can do).
5. Pictures: `screenshot` is enough.

Changes touch `docs/CONTROL-CHANNEL.md`, `tools/control_client.py` (walkthrough and attack), `tools/windows_window.ps1`, `tools/linux_window.sh`, `ui/tests/control.rs`. Opening pages of a lab through the channel is left out.

## 4. Order of work

1. Frame and switch (issue 1). Everything else depends on it: it creates the files the others own.
2. Then, in any order and at once: Records panel (2), Queue (3), Details (4), History (5), tabs and documents (6), Relations (7), Open and projects (8). Each owns its own files.
3. Search, commands and revision (9) after 3 and 6 are written (it opens tabs and filters the queue); its files are separate, so it may be written at the same time against the interface of issue 1.
4. Keys, status bar and help (10) after 3, 4 and 6, because the keys act on their lists.
5. Control channel (11) after 1 and 6; it is the only one of 2-11 that edits `ui/src/lib.rs`.
6. The new frame becomes the only one (12), after all.

## 5. The issues

The epic is #33. Its tasks, in the order of work (elsewhere in this document "issue 1" to "issue 12" mean these tasks by their place in this list):

1. #46 Open a plain repository in the new frame, behind a switch
2. #47 Draw the records tree in the left panel
3. #48 Show the queue in the bottom panel
4. #49 Show the selected record and its evidence in Details
5. #50 Show the status history in the bottom panel
6. #51 Show a record document as a page with tabs
7. #52 Show the relations graph as a page
8. #53 Open and switch projects in the new look
9. #54 Search records, run commands and choose a revision from the top bar
10. #55 Keep the keys, status line and help of the old window
11. #56 Drive the new frame through the control channel
12. #57 Make the new frame the only one and remove the old window

Task 1 creates every file under `ui/src/solution/repo/` and is compiled before the others start. Tasks 2 to 8 own one file each. Each task writes its own test file `ui/tests/repo_<name>.rs` that repeats, against the new frame, every check the old tests make for that ability; the old tests stay until the last task.

## 6. Risks

1. **The interface of issue 1 is wrong and every later issue works around it.** Early sign: a second issue needs an edit in `repo/mod.rs` or `lib.rs`.
2. **The old tests cannot be moved without becoming weaker** (they look up dock tabs, `open_record_tab`, names of old widgets). Early sign: the first `repo_*.rs` file needs a check left out; count these in issue 2 before going on.
3. **Seven issues written without compiling meet at once.** Early sign: compile errors after issue 1 alone; compile issue 1 before the others are started.
4. **Keys clash** (Ctrl+K, F5, F12, Esc, Alt+Left mean different things in the two faces). Early sign: the key table of issue 10 has two meanings for one key.
5. **The saved window state of the owner is lost or reported unreadable.** Early sign: the round-trip test of issue 1 (old file, new face, old face) fails.
