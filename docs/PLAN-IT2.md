# Iteration 2 plan: the first read-only window (M2 vertical slice)

**Status: plan** · done: the tasks and the first window ([iteration log](ITERATIONS.md)); left: a person has not walked the window by keyboard (X6), no issue

Written 2026-12-15 by the lead after iteration 1. Budget: **3 hours of wall time**.
Team: lead (Opus) + one implementation worker (Sonnet) + one checking worker (Haiku).
Branch: `iter/it2-m2-ui`, based on `iter/it1-wp6-relations` (PR #4). Nothing is merged by agents.

This file is the brief. A worker reads it completely before starting, then reads only the files its
task card names. Everything a worker needs to know about the project is in section 1; if something
is missing there, ask the lead instead of guessing.

---

## 0. One-paragraph goal

A native window, `pulse-ui`, that opens one research repository and answers the PULSE questions on
screen: **what needs my decision** (queue), **what exact evidence supports this record** (inspector
with support, shared support and dependants), and **what was true at an earlier revision** (revision
picker with the retrospective correction). Panels are dockable tabs whose arrangement is saved.
All logic lives in a tested view layer of the core; the window only draws it. Every visible number
traces to a test that compares it with an independent oracle.

**Exit criteria (all must hold to call the iteration done):**

| ID | Criterion | Evidence |
|---|---|---|
| X1 | `cargo run -p pulse-ui --release -- <lab>\origins\half-life-3` opens a window with Queue, Inspector, Evidence and History tabs | lead's manual run + kittest smoke test |
| X2 | The queue lists the 11 records of RA13 in the documented order; filters `needs author` (2) and `ready only` work | view tests against `expected_view.json` |
| X3 | Selecting C-0013 shows support S-0001, S-0003, S-0006, S-0007 and, for S-0001, also C-0006, C-0014, C-0016 | view tests against RA16 edges |
| X4 | Revision picker set to `9444f6d^` shows C-0012 as `reported`, and the correction to `withdrawn` is shown as a distinct overlay, not a replacement | view test (RA12) + snapshot |
| X5 | An id absent at the chosen revision shows an explicit absent state with the revision named; nothing falls back to HEAD | view test + kittest test |
| X6 | Every action of the walkthrough is reachable by keyboard (A15) | `docs/UI-WALKTHROUGH.md` executed in kittest |
| X7 | Layout is saved to the state file and restored on the next start; "Reset layout" exists; the Queue tab cannot be closed (UX rule: never remove the only route to a pending question) | kittest test + state file test |
| X8 | `pulse` core keeps zero GUI dependencies; core CI time does not grow by more than 20 % | `cargo tree -p pulse` + CI times |
| X9 | fmt, clippy `-D warnings`, all tests, `tools/verify.py`, oracles; CI green on ubuntu and windows | CI run |

Out of scope: editing records, agents, LINKZ, the control channel (section 9), graph canvas, charts,
multi-repository workspace view, theming beyond the tokens in 1.8.

---

## 1. Context packet (read this first)

### 1.1 What PULSE is

A local research cockpit ("Research Debugger"). Research repositories use the ResearchGraph format:
folders `claims/ questions/ decisions/ tasks/ iterations/ sources/` of `<X-0000>.md` files with
`---` front matter (`id`, `kind`, `status`, `title`, `needs`, `blocked_by`, `evidence`, `sources`,
`assumes`, ...) and a `## Statement` section; `IDS.txt` lists every identifier. Some repositories
(time-matters) instead keep claims in `registry/*.toml`. **Git is the source of truth (D13)**: PULSE
reads git objects at a commit and never writes to a research repository. Its own state (frozen
selections, cursors, from now on UI layout) is one JSON file.

### 1.2 Repository facts

- `<checkout>`, public `clickbytes/PULSE`. Rust 1.99 on this machine, edition 2021.
- Open PR chain, none merged: #1 plan → #2 core → #3 LAMB submodule → #4 iteration 1 → (#5 this).
- Core crate `pulse` (lib + `pulse` binary). Dependencies: `sha2`, `toml`, `serde_json`; dev `tempfile`.
- Modules in `src/`: `git` (git CLI adapter, shared `cat-file --batch` reader), `record` (load
  snapshot), `relations` (declared edges, prose `cites`), `timeline` (status history, edits),
  `registry` (TOML), `inbox`, `evidence`, `retro`, `since`, `state`, `pins`, `inputs`, `rules`,
  `formats`, `workspace`.
- Functions the view layer will call (all return `serde_json::Value` today):

```rust
pulse::git::Git::open(path) -> Result<Git>;      git.commit(rev) -> Result<String>; git.tags() -> Result<Vec<Tag>>
pulse::inbox::inbox(&git, rev) -> Result<Value>             // items[{id,kind,status,title,sort,needs,waiting_on,ready}], counts, needs_author
pulse::evidence::evidence(&git, rev, id) -> Result<Value>  // record, present, support[{id,kind,status,title,also_supports,missing?}], rests_on_it, cited_in_prose_by
pulse::retro::retrospect(&git, id, at, now) -> Result<Value> // historical, current, corrections{status_changed,statement_changed,support_added,support_removed,withdrawn,absent_at_now}, affected
pulse::timeline::status_history(&git, rev, path) -> Result<Vec<Value>> // [{commit,status}]
pulse::state::State::open(path) / capture / reopen / compare
```

### 1.3 How to build and test

```
cargo fmt; cargo clippy --all-targets -- -D warnings
cargo test                                                   # core
$env:PULSE_TIME_MATTERS="<lab>\physics\time-matters"; cargo test   # + opt-in real registry tests
py -3 -B tools/verify.py        # handoff baseline and doc links; must print PASS
py -3 -B tools/oracle_real.py; py -3 -B tools/oracle_inbox.py   # must leave fixtures/ unchanged
```

Real data: bundles in `fixtures/real/*.bundle` (half-life-3 at `dfb5cec4`, pinned; tests clone them
with `tests/support/mod.rs::bundle`). Live checkouts for manual runs: `<lab>\origins\half-life-3`,
`<lab>\origins\fate-of-carbon`, `<lab>\physics\time-matters`.

### 1.4 Known numbers the window must reproduce (from oracles)

- half-life-3 queue: 11 records (questions open 1, proposed 4; tasks open 6), `needs_author` 2:
  ids Q-0001 Q-0002 Q-0004 Q-0006 Q-0009 T-0001 T-0004 T-0005 T-0006 T-0007 T-0008 (RA13).
- C-0013 support S-0001 S-0003 S-0006 S-0007; S-0001 also supports C-0006 C-0014 C-0016; C-0013 is
  cited in prose by I-0002 (RA16, RA11).
- C-0012 `reported` at `9444f6d^`, `withdrawn` at HEAD, support S-0002, cited only by I-0001 (RA12).
- time-matters registry: 48 open claims (RA14, opt-in).

### 1.5 Rules every agent follows (from `AGENTS.md` and the lab rules)

1. Read-only on research repositories. Write only inside `<checkout>` and the scratchpad
   `<scratch>`.
2. Do not change `prototypes/`, `archive/`, baseline fixtures, or expected files to make a test pass.
3. Do not claim something works on a platform or in a window without having run it. Write what you
   ran and what you saw. "Not run" is an acceptable answer; a guess is not.
4. Only your own files (section 4). Need a change elsewhere: message the lead with the exact diff.
5. No private repository names in public files. No credentials. No network calls at runtime.
6. Commit messages end with `Co-Authored-By: Claude <model> <noreply@anthropic.com>`; the lead commits
   and pushes (workers do not push unless the lead asks).

### 1.6 Pitfalls found in iteration 1 (each cost real time)

- After `cargo fmt`, a text replacement written against the old formatting silently does nothing.
  Re-read the file after formatting; prefer the Edit tool with the exact current text.
- Git Bash `/tmp` is not visible to Windows Python. Use the scratchpad path.
- Files written by Python on Windows get CRLF unless `newline="\n"`; CI on Linux then sees a diff.
- `tools/verify.py` treats any Markdown link syntax in docs as a link, also inside back-ticks, and
  fails if the target file does not exist. Describe example links in words. Run it without a pipe,
  so its exit code is not hidden (this very file first failed that way).
- Run git with `-c safe.directory=*` in temporary clones and worktrees on this machine.
- Paths from repository content are untrusted: a newline or NUL in a path broke the batch protocol.
- A speed-up is code that needs a review: two optimisations in iteration 1 introduced defects.

### 1.7 Stack decision for this iteration (checked on crates.io on 2026-12-15)

| Crate | Version | License | Use |
|---|---|---|---|
| `eframe` | 0.38.1 | MIT/Apache-2.0 | window, event loop, native renderer |
| `egui` | 0.38 | MIT/Apache-2.0 | widgets |
| `egui_dock` | 0.23.0 (needs egui ^0.38, feature `serde`) | MIT | dockable tabs, serialisable layout |
| `egui_kittest` | 0.38.1 | MIT/Apache-2.0 | headless interaction tests via AccessKit; `snapshot` + `wgpu` features for PNG snapshots |

Fallback for docking: `egui_tiles` 0.19 (same egui). Fallback for the whole window: `ratatui` terminal
client over the same view layer (section 8).

### 1.8 Look (from `docs/UX.md` and `prototypes/PULSE_SEED.html`)

Dense desktop layout, dark neutral surfaces, subtle dividers. Tokens from the prototype: panel
`#1b1d24`, line `#343640`, selection violet `#b2a1ff`, positive mint `#57deba`, muted text
`#a1a7b9`, challenge rose `#ff889f`, info sky `#79baff`. Decisions amber is named in UX.md but has no
token in the prototype: use `#e0b052` and say so in the code. **Never colour alone**: status also as
text, absent state also as an icon and the words "absent at <rev>".

### 1.9 Inspiration: PhotoCraft (storytold/photocraft, MIT OR Apache-2.0)

Same stack (egui 0.37, their own fork), architecture worth copying as **patterns**, not code:
- engine first, thin egui UI on top, layering enforced by crate boundaries;
- one command registry used by UI, CLI and automation alike;
- the workspace layout is data, saved on change, restored on start (`dock.rs`, `panel_docking`);
- interaction tests per widget; a loopback control channel with a token file for agents.
We do not depend on their egui fork and do not use the ArtCraft name, logo or brand assets. If any
code is ever copied, it keeps its licence header and gets a row in an `ATTRIBUTION.md` (D22).

---

## 2. Decisions proposed for the owner (recorded as D19–D22 when accepted)

- **D19** GUI stack: eframe/egui 0.38 + egui_dock 0.23 + egui_kittest 0.38 (section 1.7).
- **D20** Crate layout: Cargo workspace; root package `pulse` stays the core (no GUI dependency,
  `default-members = ["."]` so `cargo test` at the root stays the core suite); new member `ui/`
  (`pulse-ui`, binary + lib for tests).
- **D21** View layer in the core (`src/view.rs`): typed, serialisable structs and pure functions;
  the window and a future terminal client both render it. The UI never calls git directly.
- **D22** PhotoCraft is inspiration only; copying code requires licence header + attribution row.

---

## 3. Graph plan

```mermaid
graph TD
  P0[P0 lead: branch, workspace, view contract<br/>0-15 min] --> T1
  P0 --> T2
  P0 --> T3
  T1[T1 Sonnet: stack spike, window + dock + kittest smoke<br/>15-40] --> G1{G1 go / fallback<br/>40}
  T2[T2 lead: view layer src/view.rs<br/>15-60] --> G2
  T3[T3 Haiku: oracle_view.py + expected_view.json<br/>15-45] --> G2{G2 view equals oracle<br/>60}
  G1 --> T4
  G2 --> T4[T4 Sonnet: panels Queue/Inspector/Evidence/History/Revision<br/>60-115]
  T3 --> T5[T5 Haiku: UI-WALKTHROUGH.md keyboard script<br/>45-70]
  G2 --> T6[T6 lead: command registry pulse::command<br/>60-95]
  T6 --> T4
  T4 --> T7[T7 Sonnet: docking + layout persistence + reset<br/>115-140]
  T5 --> T8
  T4 --> T8[T8 Sonnet: kittest walkthrough + snapshots<br/>140-155]
  T7 --> T8
  T2 --> R1[R1 Haiku review: view layer + commands<br/>95-115]
  T6 --> R1
  R1 --> T9[T9 lead: fix R1 findings + frozen selection in view<br/>115-140]
  T8 --> R2[R2 Haiku review: UI code, walkthrough on real data<br/>140-160]
  T9 --> R2
  R2 --> F[F lead: fixes, docs, CI job, PR #5, log<br/>160-180]
```

The same graph as text, for terminals:

```
P0 ─┬─> T1 (Sonnet spike) ──> G1 ──┐
    ├─> T2 (lead view) ────────────┼─> G2 ──┬─> T6 (lead commands) ──┬─> T4 (Sonnet panels) ─┬─> T7 (Sonnet dock) ─┐
    └─> T3 (Haiku oracle) ─────────┘        │                        │                       │                     ├─> T8 (Sonnet kittest) ─┐
                 └─> T5 (Haiku walkthrough) ─┼────────────────────────┼───────────────────────┼─────────────────────┘                        │
                                             └─> R1 (Haiku review) ───┴─> T9 (lead fixes) ────┴──────────────────────> R2 (Haiku review) <──┘
                                                                                                                                    └─> F (lead)
```

Critical path: P0 → T2 → G2 → T4 → T7 → T8 → R2 → F (about 180 min with no slack). Slack exists only
on the Haiku line; that is why the cut list (section 7) matters.

---

## 4. Team, ownership and communication

| Agent | Owns (may edit) | Never edits |
|---|---|---|
| Lead (Opus) | root `Cargo.toml`, `src/**`, `tests/**` (core), `docs/DECISIONS.md`, `docs/ITERATIONS.md`, `docs/CLI.md`, `README.md`, `.github/**`, commits, PRs | — |
| Sonnet | `ui/**` (crate `pulse-ui`, its tests and snapshots) | `src/`, `tests/`, `fixtures/`, `tools/` |
| Haiku | `tools/oracle_view.py`, `fixtures/real/expected_view.json`, `docs/UI-WALKTHROUGH.md`, `docs/REVIEW-UI1.md`, `docs/REVIEW-UI2.md` | `src/`, `ui/`, `tests/` |

- One worker of each kind at a time. Workers report to the lead with the template in section 6.
- The view contract (section 5, T2) is frozen at P0. A worker that needs a change sends the lead the
  exact signature it wants and why; it does not work around the contract inside `ui/`.
- The lead reviews every worker result before integrating, re-runs its evidence, and commits.
- Checkpoints: G1 (40 min), G2 (60), feature freeze (140), close (180). At each the lead updates the
  task table in `docs/ITERATIONS.md` and re-orders or cuts work.

---

## 5. Task cards

Each card: goal, read, write, steps, done when, pitfalls. Times are budgets, not estimates to beat.

### P0 · lead · 0–15 min · set-up and contract

- Create `iter/it2-m2-ui` (done), make the root `Cargo.toml` a workspace with `members = ["ui"]`,
  `default-members = ["."]`; add empty `ui/` crate; add `serde = { version = "1", features = ["derive"] }`
  to the core.
- Write `src/view.rs` with the contract below (bodies `todo!()` allowed only until T2 ends), commit,
  send T1/T3 briefs.

```rust
// src/view.rs — the only API pulse-ui uses. All structs derive Debug, Clone, PartialEq, Serialize, Deserialize.
pub struct Session { /* Git + resolved head; cheap clone */ }
impl Session {
    pub fn open(path: &Path) -> Result<Session>;
    pub fn revisions(&self) -> Result<Vec<Revision>>;        // HEAD first, then tags newest first
    pub fn queue(&self, rev: &RevSpec, f: &QueueFilter) -> Result<QueueView>;
    pub fn inspect(&self, rev: &RevSpec, id: &str) -> Result<Inspector>;
    pub fn retro(&self, id: &str, at: &RevSpec, now: &RevSpec) -> Result<RetroView>;
}
pub struct Revision { pub label: String, pub commit: String /* full id */, pub kind: RevKind /* Head|Tag */ }
pub enum RevSpec { Head, Commit(String) }
pub struct QueueFilter { pub only_author: bool, pub only_ready: bool, pub kinds: Vec<String> /* empty = all */, pub text: String }
pub struct QueueRow { pub id: String, pub kind: String, pub status: String, pub title: String,
                      pub needs: Vec<String>, pub waiting_on: Vec<String>, pub ready: bool, pub source: String /* "records"|"registry" */ }
pub struct QueueView { pub commit: String, pub rows: Vec<QueueRow>, pub total: usize, pub hidden_by_filter: usize,
                       pub unreadable_registry_files: Vec<String> }
pub struct SupportRow { pub id: String, pub kind: Option<String>, pub status: Option<String>, pub title: Option<String>,
                        pub also_supports: Vec<String>, pub missing: bool }
pub enum Presence { Present, Absent { at: String /* short commit */ } }
pub struct Inspector { pub id: String, pub commit: String, pub presence: Presence, pub kind: Option<String>,
                       pub status: Option<String>, pub title: Option<String>, pub statement: Option<String>,
                       pub fields: Vec<(String, String)>, pub support: Vec<SupportRow>, pub rests_on_it: Vec<String>,
                       pub cited_in_prose_by: Vec<String>, pub history: Vec<(String /* commit */, String /* status */)> }
pub struct RetroView { pub then: Inspector, pub now: Inspector, pub status_changed: bool, pub statement_changed: bool,
                       pub withdrawn: bool, pub absent_at_now: bool, pub support_added: Option<Vec<String>>,
                       pub support_removed: Option<Vec<String>>, pub affected: Vec<(String, String, usize)> }
// Pure navigation used by keyboard handling; no I/O.
pub fn next_row(rows: &[QueueRow], selected: Option<&str>) -> Option<String>;
pub fn prev_row(rows: &[QueueRow], selected: Option<&str>) -> Option<String>;
// UI state saved in the state file under key "ui" (version 1).
pub struct UiState { pub version: u32, pub repo: Option<PathBuf>, pub revision: RevSpec, pub selected: Option<String>,
                     pub filter: QueueFilter, pub layout: Option<serde_json::Value> /* opaque, owned by pulse-ui */ }
```

- **Queue order rule** (oracle and code implement it identically): `needs` contains `author` first;
  then kind in the order questions, decisions, tasks, claims, registry claim; then status `open` before
  `proposed`; then id ascending.
- Done when: `cargo check` passes for the workspace, the contract is committed, briefs sent.

### T1 · Sonnet · 15–40 min · stack spike

- Read: sections 1.7, 1.8, 4; `ui/Cargo.toml` from P0.
- Write: `ui/Cargo.toml`, `ui/src/main.rs`, `ui/src/lib.rs`, `ui/tests/smoke.rs`, `ui/SPIKE.md`.
- Steps: window titled "PULSE" with an `egui_dock` area holding four placeholder tabs (Queue,
  Inspector, Evidence, History); dark theme from 1.8; `egui_kittest` test that builds the app state,
  runs one frame and finds the label "Queue" through AccessKit. Measure: clean release build time,
  incremental build time, binary size, core `cargo test` time before and after the workspace change.
- Done when: `cargo run -p pulse-ui` shows the window (lead confirms by running it), smoke test passes
  without a GPU (no snapshot feature), `ui/SPIKE.md` has the four measurements and anything that failed.
- Pitfalls: keep `eframe` default features minimal; do not enable `wgpu` for the normal test target
  (CI has no GPU). Put snapshot support behind a cargo feature `snapshots`.

### G1 · lead · 40 min · go / fallback

- Go if T1's window runs on Windows and the smoke test passes. If the dock crate does not compile with
  egui 0.38 or crashes: switch to `egui_tiles` (15 min budget). If eframe itself fails: section 8.

### T2 · lead · 15–60 min · view layer

- Implement `src/view.rs` over the existing modules; no new git logic. `Inspector` for an id that is
  absent at the revision returns `Presence::Absent` and empty lists, never data from HEAD.
- Tests in `tests/view.rs`: every number of 1.4 through the view API; queue order rule; filters;
  absent state; `next_row/prev_row` at both ends and with an unknown selection; `UiState` round-trip
  through `State` with an unknown future field preserved.
- Done when: G2 — the view equals `expected_view.json` from T3.

### T3 · Haiku · 15–45 min · independent oracle for the view

- Read: sections 1.1, 1.4, 5 (P0 contract and the queue order rule). Do not read `src/`.
- Write: `tools/oracle_view.py` (stdlib, `py -3 -B`, writes with `newline="\n"`),
  `fixtures/real/expected_view.json`.
- Compute from the half-life-3 bundle at `main` with plain regex and git: (a) the ordered queue ids for
  no filter, `only_author`, `only_ready`; (b) for C-0013, C-0012, Q-0001: kind, status, title, sorted
  support ids, for each support the sorted `also_supports`, sorted dependants (transitive, declared
  fields only); (c) C-0012 at `9444f6d^`: status; (d) the revision list labels (HEAD then tags by the
  tagged commit's date, newest first).
- Done when: running it twice gives the same file; reply lists the counts and any rule in the contract
  you found ambiguous.

### T5 · Haiku · 45–70 min · keyboard walkthrough

- Write `docs/UI-WALKTHROUGH.md`: 12–20 numbered steps, each "press X → expect visible text Y", that
  cover X1–X7 on half-life-3 using keyboard only. Proposed keys (Sonnet may change them, the lead
  records the final table): `Ctrl+K` filter text, `J/K` or arrows next/previous row, `Enter` open in
  Inspector, `Tab`/`Shift+Tab` move between panels, `Ctrl+R` revision picker, `A` toggle needs-author,
  `Ctrl+Shift+0` reset layout, `Esc` close picker.
- Done when: each step names one expected string that a kittest query can find.

### T6 · lead · 60–95 min · command registry (PhotoCraft pattern)

- `src/command.rs`: `enum Command { Open(PathBuf), SetRevision(RevSpec), Select(String), SetFilter(QueueFilter),
  Capture(String), Reopen(String) }` and `fn apply(state: &mut UiState, session: &Session, c: Command) -> Result<Effect>`.
  The UI turns key presses and clicks into `Command`s; the CLI gains `pulse ui-state <repo> <commands.json>`
  later (not this iteration). Tests: each command, invalid select, revision that does not exist.
- Done when: T4 uses only `apply` to change state.

### T4 · Sonnet · 60–115 min · panels

- Read: section 5 contract, `docs/UX.md` (Inspector and Timeline rows), 1.8, T5's walkthrough.
- Write: `ui/src/panels/{queue,inspector,evidence,history,revision}.rs`, `ui/src/app.rs`, tests.
- Queue: table with id, kind, status (text + colour), title; header counts "11 shown of 11"; filter
  toggles; selection in violet. Inspector: id, kind, status, title, statement, fields; absent state as
  icon + "absent at <rev>". Evidence: support rows with `missing` marked, "also supports" lists,
  dependants, prose citations under a separate heading "Cited in prose (not reliance)". History:
  status changes with short commits. Revision picker: HEAD + tags; when not HEAD, a banner "Viewing
  <label>; later corrections shown in amber" and the retro overlay in the Inspector.
- Done when: every walkthrough step that does not need docking passes in a kittest test; no direct
  `pulse::git` use in `ui/`.

### R1 · Haiku · 95–115 min · review of view layer and commands

- Re-run T3's oracle against `pulse::view` output; attack: ids with odd case, duplicate ids, empty
  repository, registry-only repository (time-matters), a revision that is a tag on a merge, a filter
  that hides everything, `UiState` from a newer version. Write `docs/REVIEW-UI1.md` in the format of
  `docs/REVIEW-IT1.md` (file:line, input, observed vs expected, severity, run or read).

### T7 · Sonnet · 115–140 min · docking and layout persistence

- `egui_dock` `DockState` serialised into `UiState.layout`; saved when it changes (debounced to once
  per second), restored on start, invalid or newer layout falls back to the default **and says so** in
  the status bar. "Reset layout" command. Queue tab not closable; at window width below 900 px the
  side tabs collapse into a drawer but the Queue stays reachable.
- Done when: kittest test moves a tab, saves, rebuilds the app from the state file and finds the tab in
  the new place; a corrupt layout test shows the status message.

### T9 · lead · 115–140 min · fixes and frozen selection

- Fix R1 findings with regression tests. Add `Command::Capture/Reopen` to the view (uses `State`), so
  the Inspector can pin "this record as it was" next to "now" (A03 through the view).

### T8 · Sonnet · 140–155 min · walkthrough tests and snapshots

- One kittest test per walkthrough step group. With `--features snapshots` (local, GPU) write PNGs to
  `ui/tests/snapshots/` for: queue, inspector C-0013, evidence C-0013, retro C-0012, absent state,
  narrow window. The lead opens each PNG and checks it against 1.8 and the walkthrough.

### R2 · Haiku · 140–160 min · review of the window

- Run the kittest suite and the walkthrough on half-life-3 and fate-of-carbon (34 queue items). Attack:
  very long titles, 9 000-record synthetic repository (generator in `docs/ITERATIONS.md`, T19),
  keyboard-only path to every pending question, layout file from another machine. `docs/REVIEW-UI2.md`.

### F · lead · 160–180 min · close

- Fix R2 findings that are bugs; record the rest. CI: add a job `cargo test -p pulse-ui` (no snapshot
  feature) on ubuntu and windows; check the core job time (X8). Update `docs/DECISIONS.md` (D19–D22),
  `docs/ITERATIONS.md`, `docs/CLI.md` (how to start the window), `README.md`; push; open PR #5 with
  base `iter/it1-wp6-relations`; one line in the workspace `LOG.md` (PR #57 branch, via a worktree).
- Report: elapsed time, finished vs cut tasks, every exit criterion with its evidence or "not met".

---

## 6. Worker report template

```
Task: <id>   Commit or files: <paths>
Ran: <exact commands>            Result: <pass/fail counts, timings>
Saw: <what was on screen / in output, quoted>
Not run / not verified: <list>
Contract questions or requested changes: <exact signature + reason>
Next: <what you would do with 15 more minutes>
```

---

## 7. Timeline and cut list

| Minute | Lead | Sonnet | Haiku |
|---|---|---|---|
| 0–15 | P0 | — | — |
| 15–40 | T2 | T1 spike | T3 oracle |
| 40 | **G1** | | |
| 40–60 | T2 | T1 polish / theme | T3, then T5 |
| 60 | **G2** | | |
| 60–95 | T6 | T4 panels | T5 walkthrough |
| 95–115 | integrate T4 part 1 | T4 | R1 |
| 115–140 | T9 | T7 dock | idle or extra oracle cases |
| 140 | **feature freeze** | | |
| 140–160 | integrate | T8 | R2 |
| 160–180 | F | fixes from R2 in `ui/` | — |

If behind at G2 or at 140 min, cut in this order and record each cut: T9 frozen selection → T7 narrow
width drawer → T7 persistence (keep a fixed dock) → revision picker (keep retro view for C-0012 only)
→ History panel. **Never cut:** queue, inspector, evidence, absent state, view tests against the
oracle, keyboard reachability.

---

## 8. Risks and fallbacks

| Risk | Sign | Response |
|---|---|---|
| Nobody can see the window | the lead cannot look at a running app | kittest AccessKit queries for behaviour; PNG snapshots (local GPU) that the lead opens; owner's own look at the end |
| egui_dock incompatible or buggy | T1 fails to compile or panics | `egui_tiles` 0.19; else fixed `SidePanel` layout and docking moved to iteration 3 |
| eframe fails on this machine | no window in T1 | `ratatui` terminal client over `pulse::view`; the view layer and tests are unchanged |
| CI cannot build the UI on Linux | missing system libraries | `cargo check -p pulse-ui` only on Linux, tests on Windows; say so in the PR |
| Core slowed by workspace change | CI core job +20 % | `default-members`, separate cache key for `ui/` |
| Contract wrong for the UI | Sonnet blocked | message the lead; contract changes only through the lead, with a test |
| Snapshot noise across GPUs | PNG diffs on another machine | snapshots are opt-in and not a CI gate |

---

## 9. Explicitly deferred (with the reason)

- **Control channel** (loopback JSON + token file, PhotoCraft pattern) so agents can inspect UI state
  and take screenshots of a running app: valuable, but kittest covers this iteration's needs; iteration 3.
- Workspace-wide view of 47 projects, graph canvas, charts, editing, agents and LINKZ: later gates (M3+).
- Linux manual run of the window: no Linux desktop here; CI build only.

## 10. Questions for the owner before the start

1. Accept D19–D22 (section 2)?
2. One repository per window for now (recommended), or the workspace switcher already?
3. Should the PR chain #1–#4 be merged first, so iteration 2 starts from `main`?

---

## 11. Re-plan at minute 30 (17:37): phase 2

P0 to T7, G1, G2 and R1 finished by minute 30, far ahead of the timeline in section 7, because the
view layer was mostly a wrapper over tested modules. T8 and R2 part 1 are running. The rest of the
3 hours pulls work forward from section 9, in this order of value:

| ID | Owner | Task | Done when |
|---|---|---|---|
| C1 | lead | `pulse replay <repo> <commands.json>`: applies `pulse::command` commands headless and prints the window state and the views it would draw (the shared command registry reaches the CLI) | test in `tests/view.rs`; documented in `docs/CLI.md` |
| C2 | Sonnet | The window never blocks: view calls run on a worker thread; a frame shows "loading" with the revision named; stale answers for an older request are dropped | kittest test with a slow repository; no frame over 50 ms in the walkthrough |
| C3 | Sonnet | Control channel, off by default: `--control <port> --control-token-file <file>`, loopback only, every request carries the token; requests are `pulse::command::Command` JSON plus `state` (UiState and visible view) and `screenshot` (PNG path); refuses non-loopback addresses | tests with a wrong token, a non-loopback bind, a command and a screenshot; the lead drives the real window through it |
| C4 | Haiku | R2 part 2: the walkthrough by keyboard through the control channel on the real window, with fate-of-carbon and the 9 900-record synthetic repository | `docs/REVIEW-UI2.md` |
| C5 | lead | Large repository timing: time-matters and the synthetic 9 900-record repository through `examples/view_timing.rs` | numbers in `docs/ITERATIONS.md` |

Still out of scope: editing, agents, LINKZ, the graph canvas and the workspace switcher (D23).
