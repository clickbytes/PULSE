# Fact check of today's documents (REVIEW-CLOSE2)

Date: 2026-12-15. Checked at HEAD `0d71233` on branch `iter/it3-closing` (the status snapshot said `eae082b`; HEAD had moved to `0d71233` before the check ran). Reviewer: independent fact check, iteration 3, budget 30 minutes. Each claim is marked true, false, partly true, or cannot verify, with the evidence. Paths are relative to the repository root. No commits were made, and no file other than this one was written in the shared tree.

Scope: `README.md` (paragraph and table rows changed in `1333c92`), `docs/ARCHITECTURE.md` ("As built"), `docs/OWNER-DECISIONS.md` (all), `docs/ACCEPTANCE.md` (status paragraph), `docs/IMPLEMENTATION-REPORT.md` ("Later" note), `docs/DECISIONS.md` (D24 to D38), `docs/ITERATIONS.md` (iteration-3 section), plus `docs/OPEN-ITEMS.md` counts, which the iteration-3 section cites.

## Checks run

| # | Check | Result |
|---|---|---|
| 1 | `gh pr list --repo clickbytes/PULSE --state all` | Six PRs, all OPEN, all MERGEABLE. #5 and #6 are drafts. Bases: #1 main, #2 docs/real-repo-plan, #3 feat/m0-m1-real-repos, #4 feat/lamb-submodule, #5 iter/it1-wp6-relations, #6 iter/it2-m2-ui. |
| 2 | `gh pr view N --json statusCheckRollup` for #1 to #6 | #2, #3, #4 and #5 have SUCCESS on ubuntu-latest and windows-latest (#5 also has `ui` on both). #1 and #6 report no checks. |
| 3 | `gh run list` and `gh run view 49631178123` (failed run) | Each pushed commit from `2e78ba5` to `eae082b` (and `1333c92`) has a successful `ci` run, except `07bb1a5`. In `07bb1a5` the failing job is `ui (windows-latest)`, where `no_frame_waits_for_git ... FAILED`. The runs for `bfd2993` and `0d71233` were still in progress. |
| 4 | `git archive HEAD` into the scratchpad, then `cargo test --workspace` with `CARGO_TARGET_DIR` in the scratchpad (`target-head`) | Exit 0. 197 tests passed, 0 failed, 1 ignored (`tests/control.rs`, 34 passed and 1 ignored). Log: `C:\Users\ppotepa\AppData\Local\Temp\claude\s\643139544036\scratchpad\head-test.log`. The root package has 117 tests at HEAD (10 unit and 107 integration). |
| 5 | awk over the `docs/OPEN-ITEMS.md` table (56 rows, status in column 8, class in column 4) | 39 closed (37 closed, 1 closed under Xvfb, 1 closed as not reproduced), 17 open. Open by class: OPEN-BUG 0, OPEN-RISK 2, OPEN-NIT 2, ACTUALLY-FIXED 1, DEFERRED-BY-DECISION 12. All classes: 1 bug, 9 risk, 18 nit, 7 actually fixed, 21 deferred. |
| 6 | Code and test reads (grep and `sed -n`) | Evidence cited per claim below. |
| 7 | `curl https://crates.io/api/v1/crates/egui_dock` | HTTP 403 from this environment, so the latest release could not be checked. |

Nothing was built in the shared tree. The only build was the scratch copy in check 4.

Caveat on the working tree: at the time of the check `docs/ITERATIONS.md` and `src/retro.rs` had uncommitted changes (`git status`), and `.github/workflows/ci.yml`, `tools/windows_window.ps1` and `.claude/` were not mine. The ITERATIONS text quoted here is the working-tree text, and the test run in check 4 used `HEAD` only, so `src/retro.rs` changes are not covered by it.

## False claims

**F1. `docs/ARCHITECTURE.md`, "As built", bullet 1: "the only file PULSE writes is the state file."** False.
- The state file is written at `src/state.rs:72-83` (`create_dir_all`, `File::create` on a temporary file, then `rename`).
- The control channel also writes files, when `--control` is given: a token file (`ui/src/control.rs:147-149` generates it, written around `:293-317`), a port file `control.port` (`:323-324` names it, `:588` writes it), and screenshots through `write_shot` (`:441-471`, with `create_dir_all`, `OpenOptions` and `hard_link`). Also a log file, `control.log` (`:160-176`, kept to its last 1 MiB).
- Fix: "the state file. With `--control`, the window also writes the token file, the port file, the log and screenshots (under `--control-write-root`)."

**F2. `docs/DECISIONS.md`, D29: a gitfile pointing at the enclosing repository, and colon paths in `.gitmodules`, "are recorded risks, not handled cases".** False for both cases the row names.
- Gitfile: `src/workspace.rs:82-85` returns the state "points at the workspace repository" for a `.git` file that points at the workspace's git directory. `tests/review.rs:1274-1286` (`it4_n7_a_gitfile_pointing_at_the_workspace_is_not_a_project`) asserts that state.
- Colon paths: `tests/review.rs:1292` (`it4_n9_a_path_that_leaves_the_workspace_is_named_not_dropped`) asserts that such a path is not read and is named in the report.
- The bare-directory case is not checked (cannot verify).

**F3. `docs/DECISIONS.md`, D25: "A rewritten root is ... reported as 'commit absent', never guessed."** False as worded.
- The phrase "commit absent" appears in no code or test (grep of `src`, `ui/src`, `tests`, `ui/tests`). Its only occurrence in `docs/` is this row.
- The code's wording is "`{path}` is absent at `{rev}`" (`src/state.rs:120`) and "record absent at the frozen commit" (`src/state.rs:175`).
- The rewritten-root behaviour itself is not tested by name (cannot verify). The identity rule is true: `repo_id` is the first root commit (`src/state.rs`, `repo_id` and `roots`).

**F4. `docs/DECISIONS.md`, D34: "A `busy` for a connection over the limit was never read and is not applied."** Half false.
- "Not applied": true. The over-limit connection is not dispatched to the window.
- "Never read": false. `ui/src/control.rs:687-721`: the busy branch writes the busy line on a short-lived thread, then drains the client's bytes with `DeadlineRead` (200 ms, up to `MAX_LINE`) before closing. The bytes are read and discarded.
- Fix: "A `busy` for a connection over the limit is answered, its request is read and discarded, and it is not applied."

## Partly true or incomplete

**P1. `docs/ARCHITECTURE.md`: "The window draws only `pulse::view` and changes state only through `pulse::command` (D21)."** Partly true.
- True for the panels: `ui/src/panels.rs:8-9` imports only `pulse::command` and `pulse::view`.
- Incomplete for the shell: `ui/src/lib.rs:12` imports `pulse::state`, and `ui/src/lib.rs:341-342`, `:436` and `:451` call `pulse::git::Git::short`. Install opens the repository directly with `Session::open` (`ui/src/lib.rs:201`). D32 records the `pulse::state` and `Git::short` exception, but ARCHITECTURE does not mention it.

**P2. `docs/ARCHITECTURE.md` and D37: "the UI thread runs git only for single explicit actions."** Incomplete.
- The list in D37 is SetRevision (`src/command.rs:123`, through `rev-parse` at `src/git.rs:139`), F5 and Capture (`src/command.rs:204-210`, `session.resolve`).
- Not listed: the open path. `ui/src/lib.rs:199-201` (`install`) calls `Session::open(&path)` on the UI thread, and `refresh_head` calls `open_repo` (`ui/src/lib.rs:322-328`). These are explicit actions, but D37 omits them.

**P3. `README.md`: "a read-only window (`pulse-ui`)".** Partly true.
- Read-only for the research repository. The window writes the state file (`src/state.rs:72-83`, Capture and layout), and with `--control` it writes the files in F1. "Read-only" should say so.

**P4. `docs/OWNER-DECISIONS.md`, O1: facts true, premises incomplete.**
- PR numbers, bases, states and mergeability are as described (check 1). "CI is green on #2 to #5" is true (check 2).
- Not stated: #5 and #6 are drafts.
- The recommendation "squash the chain into `main` in one merge of #6's branch" needs the chain merged first. #6's base is `iter/it2-m2-ui`, not `main`.

## Cannot verify

- **D36**: "egui_dock 0.23.0 (the latest release, checked 2026-12-15)". 0.23.0 is the locked version (`Cargo.lock`). "Latest" could not be checked (check 7). The separator facts are true: `egui_dock-0.23.0/src/widgets/dock_area/show/separator.rs:226` and `:344` call `WidgetInfo::new(Role::Splitter)` with no label, after `allocate_rect`. "Its `Style` has no label or id option" (repeated in `ui/tests/a11y.rs:1-4`) and the proposed `WidgetInfo::labeled(Role::Splitter, true, ...)` call were not compiled against egui 0.38.
- **D37**: "about 25 ms" for `rev-parse`. The figure is from a comment at `ui/tests/async_view.rs:98-99`. I did not re-measure it.
- **D31**: "messages do not repeat it". `Problem` has `path` (`src/record.rs:37-40`). I did not check every message text.
- **D26**: the refusal is true (`src/state.rs:46-56`: `{}` lacks `version`, `cursors` and `snapshots`, so it is refused). The first-run branch of `State::open` was not read.
- **D30**: the struct facts are true (`src/git.rs:47-53`: one `Shared` reader and a `changes` cache). The advice "drop it before deleting the repository" is not tested.
- **D35**: the warning is true (`ui/src/control.rs:527-533`). "PULSE does not inspect folder permissions": the only mode check is on the token file (`:309-310`). I did not verify the negative for folders.
- **ITERATIONS, iteration-3 table**:
  - "UI3-K6 ... three release windows ran about 290 s": in `docs/REVIEW-UI3.md`, not checked.
  - "UI3-K11 ... fails on the old code (connection held 3 s)", "IT1-R2 ... hangs on the old code", "`it3.rs` fails on the trimming version", "t44 failed once in five runs", "six runs in a row pass": old-code and repeat-run claims not reproduced.
  - "IT3-S13 ... fixed": the row names no test for IT3-S13. Its listed tests are IT1-R9, IT4-N7 and IT4-N9. The code at `src/workspace.rs:34-51` is consistent with the claim.
  - Team, times, and practice notes (Haiku and Sonnet roles, the 403 on push, the failed git maintenance repack): process statements, not in the repository.
- **ITERATIONS, "103 core tests with live data"**: a historical count. At HEAD the root package has 117 tests, including the three new `tests/gaps.rs` tests, so the figure cannot be reproduced at HEAD.
- **ITERATIONS, "CI green ... at each pushed commit except 07bb1a5"**: true up to `eae082b`. `bfd2993` and `0d71233` were still running at check time.
- **ARCHITECTURE, "Linux (CI, and the real window under Xvfb)"**: the `window-linux` job exists (`.github/workflows/ci.yml:56-66` at HEAD). Its run for `0d71233` was still in progress, so a pass is not yet verified. "Every view is compared with an independent Python oracle": the five `tools/oracle_*.py` files exist, but I did not run them, so "every view" is not verified.
- **ACCEPTANCE, "A06 to A16 are not implemented"**: no test named `a06`..`a16` exists in `tests`, `ui/tests` or `src`. The spec status was not checked.
- **OWNER O2, "exit criterion X6"**: X6 appears in `docs/PLAN-IT2.md`, `docs/UI-WALKTHROUGH.md` and `docs/ITERATIONS.md`. I did not check that it is the exit criterion for a keyboard walk.
- **OWNER O6, "today's measure: 9 900 records, first queue under 1 s"**: `docs/ITERATIONS.md:66` and `:99` record 962 ms for the first queue, in an iteration-2 timing run with the release build and two compilers in the background. The figure matches the record. The measurement was not repeated.

## True (checked)

- **README**: the anchor `#as-built-iterations-1-to-3` matches the heading `## As built (iterations 1 to 3)`. The linked files exist: `docs/ARCHITECTURE.md`, `docs/CONTROL-CHANNEL.md`, `docs/REVIEW-UI3.md` (a security review, per its first line), `docs/REVIEW-CLOSE1.md`, `docs/OPEN-ITEMS.md`. `cargo run -p pulse-ui --release -- <path>`: `ui/src/main.rs:45-51` accepts one positional path, and the crate is `pulse-ui` (`ui/Cargo.toml:2`).
- **ARCHITECTURE**: the CLI subcommands in the diagram exist (`src/main.rs`: `scan` :85, `inbox` :95, `evidence` :94, `retro` :96, `replay` :133, `workspace` :79). No SQLite dependency. Two crates: `Cargo.toml:23` members `.` and `ui`. `git cat-file --batch` reader: `src/git.rs:438`. Control channel off by default, bound to loopback, with a per-start token (`ui/src/control.rs:147-149`, `:583`). Panels import only `command` and `view`, as above.
- **ACCEPTANCE**: all six test names exist in `tests/rules.rs` (lines 74, 153, 182, 232, 282, 296). CI passes on the PR #4 and #5 heads on ubuntu and windows (check 2).
- **IMPLEMENTATION-REPORT "Later"**: WP6 with A01 to A05 is recorded as done in iteration 1 (`docs/ITERATIONS.md:123`).
- **DECISIONS**:
  - D24: `src/git.rs:320` sorts tags by the committer time of the tagged commit. `src/timeline.rs:29-37` takes the first match in that order.
  - D26: refusal as above.
  - D27: `src/since.rs:47` and `src/timeline.rs:2` use "post-release" for an edit after the first release tag.
  - D28: `src/since.rs:50` ("across first tag") and `src/main.rs:103` (`edits`).
  - D30 and D31 struct facts, as above.
  - D32: `ui/src/lib.rs:341-342` comment and calls; panels comply (see P1).
  - D33: `ui/src/lib.rs:322-340` and `:436` (status note "HEAD moved to ...; F5 reads it"). The check runs on the worker, which was not re-read here.
  - D34, busy wait: `request_wait` is 5 s (`ui/src/control.rs:92`; `recv_timeout` at `:935` and `:961`).
  - D35: warning text at `ui/src/control.rs:527-533`.
  - D38: `idle_timeout` 30 s (`:88`), `max_connections` 8 (`:90`), `max_requests` 200 (`:91`), enforced at `:808` and `:820`.
- **ITERATIONS**: test names exist and pass at HEAD: `k11_a_trickled_line...` and `k4_placement_never...`, `k2_nothing_is...`, `k10_the_window_refuses...` (`ui/tests/control.rs`); `it1_r2_` (`tests/review.rs`, passes); `a_command_after_a_failed_open...` (`ui/tests/polish2.rs`); `f5_retries_a_failed_open` (`ui/tests/it3.rs`); `u11_` and `u9_` (`tests/view.rs`); `u13_u16_status_and_title...` (`tests/view.rs:661`) covers U16; `review_ui1_nits` module (`tests/view.rs`); `it1_r9_`, `it4_n7_`, `it4_n9_` (`tests/review.rs`); `cl1_1_` (`ui/tests/control.rs`); `close1_symlinks...` (`tests/review.rs`); `no_frame_waits_for_git` (`ui/tests/async_view.rs:105`); `it5_dep_tg...` (`tests/gaps.rs`).
  - "197 in the workspace, all passing on Windows": true (check 4), with one ignored test that the text does not mention.
  - "shutdown waits (at most 2 s) for the accept thread": true, `ui/src/control.rs:637-655`.
  - "CI ... except 07bb1a5": true for the failure (check 3).
  - The 07bb1a5 flake named as `no_frame_waits_for_git`: true (check 3).
- **OPEN-ITEMS counts** (summary line and iteration-3 table): true (check 5).
- **OWNER O1 facts**: PR numbers 1 to 6, states OPEN, bases as listed, MERGEABLE, CI green on #2 to #5, #6 is `iter/it3-closing` (check 1 and 2).
- **OWNER O3, O4, O5, O9**: D36, D25, D09 (`docs/DECISIONS.md:15`) and D27 exist as cited.
- **OWNER O7**: no executor or adapter code exists (grep of `src` and `ui/src` for adapter or executor finds nothing).
- **OWNER O8**: D10 exists (`docs/DECISIONS.md:16`).

## Notes for the lead

- Fix F1 and F2 in `docs/ARCHITECTURE.md` and `docs/DECISIONS.md`. Fix F3 (quote the real wording or name the rule) and F4 (drop "never read") in `docs/DECISIONS.md`.
- P1 to P3: add the `pulse::state` and open-path exceptions to ARCHITECTURE and D37, and say "read-only for the repository" in the README.
- O1 should say that #5 and #6 are drafts, and that #6 targets `iter/it2-m2-ui`.
- The ITERATIONS line "CI green at each pushed commit" needs a refresh once `bfd2993` and `0d71233` finish.
- The scratch copy used for check 4 is under `C:\Users\ppotepa\AppData\Local\Temp\claude\s\643139544036\scratchpad\head-check`. No worktree was created.
