# The main window: start dialog and docked shell

**Status: plan** · done: S1, S1b, S2, S3; left: S4 and S6 done in part, S5 not done; this window is to be replaced by the one-window work ([#33](https://github.com/clickbytes/PULSE/issues/33)).

Written 2026-12-16. Slice 1 (the project list and the start dialog) was reviewed in [REVIEW-SHELL1.md](REVIEW-SHELL1.md). S2 and S3 gave the activity rail, the four-region default layout, the region toggles, and the Explorer with the projects and the records of the open project. After the owner's screenshot of the prototype (16a6e98):
- the rail has drawn icons, and a breadcrumb strip sits over the dock;
- the Explorer is in sections (Projects, Records, Knowledge);
- a first document, Relations, draws the declared links around the selected record (`Session::graph`; ui/src/graph.rs), with a 1 or 2 hop switch.

It is about the window on a repository of records; the window of a lab is described in [UX.md](UX.md). The reference is [PULSE_SEED.html](../prototypes/PULSE_SEED.html). What this window does today is in [ARCHITECTURE.md](ARCHITECTURE.md#as-built-iterations-1-to-3).

## 1. What the owner asked for

- A start window where the user picks a project from "our projects".
- A project can be added from any place on disk. A projects folder can also be added: some projects live in it, others elsewhere.
- A main screen with docked panels on the left, the right and the bottom, laid out as an IDE, as in the prototype.

## 2. Terms

| Term | Meaning |
|---|---|
| Project list | The user's own list. It lives in the window's state file, never in a research repository. |
| Pinned project | A folder added on its own, from anywhere on disk. It is listed even when it is missing, so it can be fixed or removed. |
| Projects folder (root) | A folder whose direct subfolders that are git repositories are listed on their own. Nothing below depth 1 is listed. |
| Entry | One row of the start dialog: name, path, origin (pinned, from a root, or both), health (repository, missing, not a repository). |

The prototype's "HQ / lab switcher" maps onto roots: a lab is a projects folder. Lab names, and a lab per window, come later (step S5).

## 3. Layers

```mermaid
flowchart LR
  subgraph core["pulse (core, no GUI)"]
    P["projects: ProjectList, scan()"]
    V["view: Session, queue, inspect, retro"]
    C["command: registry"]
  end
  subgraph ui["pulse-ui (window)"]
    S["start dialog"]
    SH["shell: header, rail, docks, status"]
    W["worker thread"]
    ST["state file: ui + layout {dock, recent, projects}"]
  end
  S --> P
  S -->|open| V
  SH --> C --> V
  W --> V
  S --- ST
  SH --- ST
```

- `pulse::projects` holds the list and its scan. It reads the filesystem only, never runs git and never writes. Tests in `tests/projects.rs`.
- The project list is shell state, like `recent`: it is stored in the state file's `layout` value under `projects` (`{"roots": [...], "pinned": [...]}`). D32 already lets the shell own the state file (decision D40 below).
- Opening an entry uses the existing `Model::open_repo`, so the open path, its errors (D24 to D26, U9) and F5 stay as they are.
- One open repository per window stays (D23). The start dialog chooses which one; a window over several projects is step S5.

## 4. The start dialog (slice 1)

```
┌ PULSE ─────────────────────────────────────────────────────────────┐
│ Projects                                   [filter: ____________]  │
│                                                                    │
│ ▸ half-life-3         <projects>/origins/half-life-3 pinned · root │
│   time-matters        <projects>/physics/time-matters  physics       │
│   fate-of-carbon      <projects>/origins/fate-of-carbon origins      │
│   old-thing           <gone>/old-thing                 pinned · missing
│                                                                    │
│ Add: [path ______________________________] [Project] [Folder]      │
│ Folders: <projects>/origins ✕  <projects>/physics ✕                    │
│ ↑↓ move · Enter open · Del remove pinned · Ctrl+O this dialog      │
└────────────────────────────────────────────────────────────────────┘
```

- It is shown when no repository is open, and from Ctrl+O or the Open button over an open one. Esc closes it when a repository is open.
- The list is the scan of the project list: pinned first, then each root's repositories by name. The filter matches name and path, case ignored.
- ↑ and ↓ move the selection, Enter opens it, and a click opens. Delete removes a pinned entry; a root is removed with its ✕.
- Add takes a typed path. "Project" pins it, "Folder" adds it as a root. Errors appear under the field: "not a folder", "already in the list".
- A missing or non-repository entry is shown with its health and cannot be opened; it can be removed.
- When the list is empty, the dialog says how to add the first project and still offers the recent repositories.
- A typed path that is opened, not added, still works as today (the old Open card), so nothing is lost.
- The scan runs when the dialog opens and after each change. It reads at most one directory per root, on a short-lived thread of its own (S1b); the dialog shows the last list until the answer arrives, and a newer scan supersedes an older one.
- There is no native file picker, because that needs a new dependency (O10 below).

## 5. The docked shell (planned)

```
┌ header: PULSE · lab ▾ · project ▾ · revision ▾ · [Ctrl+K search] · back/fwd · ? ┐
├──┬──────────────┬───────────────────────────────────┬───────────────────────────┤
│R │ Explorer     │ Documents (tabs)                  │ Inspector                 │
│a │ projects     │ Queue · claim C-0013 · retro …    │ selection preview         │
│i │ claims tree  │                                   │ Evidence                  │
│l │ (Ctrl+B)     │                                   │                           │
│  ├──────────────┴───────────────────────────────────┴───────────────────────────┤
│  │ Bottom: History · decisions · log (Ctrl+J)                                   │
├──┴──────────────────────────────────────────────────────────────────────────────┤
│ status: lab · project · HEAD · pending decisions · demo/stale                   │
└─────────────────────────────────────────────────────────────────────────────────┘
```

- **Fixed frame (egui panels, not docked):** the header, the activity rail and the status bar. They never move, so a route to a pending question is never lost (UX.md).
- **Docked area (one `egui_dock::DockState<Tab>`):** four regions are made at first start. Every tab can be dragged between regions, split and closed, and the layout is saved as today (`layout.dock`).
  - left: Explorer;
  - centre: documents;
  - right: Inspector and Evidence;
  - bottom: History, later decisions and log.
- **Region toggles:** Ctrl+B hides or shows the left region and Ctrl+J the bottom one. egui_dock 0.23 has no collapsible region, so a hidden region's tabs are kept in the shell (`hidden: Vec<(Region, Vec<Tab>)>`) and put back where they were. A test checks that toggling twice gives back the same layout.
- **Tabs gain kinds:** `Tab` grows from four fixed panels to `Explorer`, `Queue`, `Inspector`, `Evidence`, `History` plus documents that carry an id (`Document(Doc::Claim(id))`). Documents can be opened from Explorer and the queue. The state file reader keeps accepting the current four-tab layouts.
- **Narrow width:** the existing narrow layout stays, and the side regions become drawers (UX.md).
- **Rail:** Research (the default), Queue, LINKZ (disabled with its reason until M4), Dev (hidden). Each item shows a pending count.
- **Commands:** every key is in `CATALOG`, so the help lists it: `open_projects` (Ctrl+O), `toggle_left` (Ctrl+B), `toggle_bottom` (Ctrl+J), and later `open_document`. Today the shell handles these as window-only entries, as it does F5 and Ctrl+W. Driving them through the control channel needs `pulse::command` variants, which is a follow-up.

## 6. Steps

```mermaid
flowchart TD
  S1["S1 project list in core + start dialog<br/>(this session)"] --> S2["S2 shell frame: header, rail, status;<br/>dock with four regions"]
  S2 --> S3["S3 Explorer tab: projects and claims tree;<br/>Ctrl+B / Ctrl+J toggles"]
  S3 --> S4["S4 documents: claim tabs, two revisions side by side"]
  S2 --> S5["S5 labs: roots named as labs; header lab switcher"]
  S1 --> S5
  S4 --> S6["S6 command palette Ctrl+K over ids, terms, commands"]
```

| Step | Done when |
|---|---|
| S1 | Adding a pinned project and a root, restarting, and opening an entry by keys works in a kittest test; `tests/projects.rs` covers the scan rules. **Met** (4f60a6e and later), except that the control channel has no project commands yet. |
| S1b | The scan runs off the UI thread (R-SH1, SH1-6: 846 ms for 5000 folders in a debug build). The view worker exists only while a repository is open, and the start dialog runs without one, so this needs its own short-lived thread. Done (2026-12-17, a7c218d): `Model::rescan_projects` starts the thread, `poll_scan` takes the newest answer each frame, and `is_pending` counts the scan so tests settle on it. Adding and removing still change the saved list at once. |
| S2 | The default layout has the four regions, an old saved layout still loads, and the walkthrough and attack still pass (16/16, 20/20). **Met** in 1413684 and the next commit: the four regions, Explorer (projects), the rail, and the Ctrl+B and Ctrl+J toggles (test `ctrl_b_and_ctrl_j_...`). The real window on Windows passed walkthrough 16/16 and attack 20/20 with exit code 0 on the new layout. |
| S3 | Explorer lists the open project's claims; Ctrl+B and Ctrl+J toggle and restore. **Met**: `Session::outline` (Haiku; 98 records in half-life-3 at HEAD, counted outside the core) is read on the worker only while an Explorer tab is in the dock. Groups of more than 12 records start folded, and a click selects the record (test `the_explorer_lists_...`). The toggles came with S2. |
| S4 | **Partial.** [Record documents](UI-WALKTHROUGH.md#current-record-document-route) open beside Queue and keep their own record ID while the selection changes. Relations follows the selection unless opened from a document. The [workspace review](RESEARCH-WORKSPACE-REVIEW.md) covers navigation and return behavior. The saved layout still stores a panel as a plain name and a record tab as `{"kind":"Inspector","record":"C-0013"}`. Saved positions remain valid. On restart the narrow dock rebuilds record tabs from the wide dock. Ctrl+B toggles Explorer in the lower tab group. All tabs share one revision. Comparing two revisions side by side remains proposed. |
| S5 | The header shows the lab, and the dialog groups entries by lab. |
| S6 | Ctrl+K finds a claim id, a term and a command. **Partly met** (8ba6485): a list under the search field offers records by id or title and runnable commands (`ui/src/suggest.rs`, `ui/tests/suggest.rs`). Terms inside record bodies are not searched. |

## 7. Decisions and open questions

- **D40 (proposed with S1):** the project list is shell state, stored in the state file under `layout.projects`. Discovery is filesystem-only, at depth 1, and never runs git or writes. It belongs to `pulse::projects` so that it is tested without a window.
- **O10 (owner):** should the window use a native folder picker (the `rfd` crate, a new dependency)? Until then a typed path is used.
- **O11 (owner):** should a root list nested repositories (depth 2), such as `<projects>/physics/*`, which sits one level under `<projects>`? Today the answer is to add `<projects>/physics` as its own root.
- **R-SH1 (closed by S1b):** a root on a slow drive made the dialog's scan slow on the UI thread; the scan now runs on its own thread.
