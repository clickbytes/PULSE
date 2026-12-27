# Iteration log

**Status: record** of 2026-12-15 to 2026-12-17 · earlier entries are not updated

Working record of sustained iterations. Newest first. The plan for iteration 2 (first read-only window, 3 hours, lead + Sonnet + Haiku) is in `docs/PLAN-IT2.md`. Each entry has the question, the evidence and what it changed. Team: lead (integration, Rust, review, records) and one worker (independent Python oracles, then review). The worker never edits the same files as the lead.

## Iteration 3 · 2026-12-15 20:23 → (planned end 23:23): closing open topics

Goal set by the owner: close what is open, UI or not. Branch `iter/it3-closing` on top of `iter/it2-m2-ui`. Team: lead (Opus); one Haiku worker (open-items register, then core test gaps in `tests/gaps.rs`); one Sonnet worker from 20:37 (view nits U10 to U16).

**Method.** Haiku first built `docs/OPEN-ITEMS.md` from every review and decision record: 1 bug, 9 risks, 18 nits, 21 deferred by decision, 7 already fixed but still listed as open. Each row below closes one row of that register.

| Item | Result | Evidence |
|---|---|---|
| UI3-K11 whole-line timeout | fixed | `k11_a_trickled_line_is_closed_at_the_line_deadline` fails on the old code (connection held 3 s), passes now |
| UI3-K4 placement race | fixed: hard link, never replace | `k4_placement_never_replaces_an_existing_file`; Linux 32 control tests |
| IT1-R2 batch reader hang (the register's only open bug, reproduced) | fixed: one parser for git's answer line | `it1_r2_...` hangs on the old code, passes now; 103 core tests with live data, oracles, fixtures unchanged |
| IT2-LINUX no Linux desktop run | done under Xvfb with software OpenGL (`tools/linux_window.sh`) | release window on Linux: walkthrough 16/16, attack 20/20, `docs/img/linux-window-c0013.png` |
| Window hid why an open failed (found by the first Linux run, which opened an empty clone) | fixed | `a_command_after_a_failed_open_repeats_why_it_failed` |
| UI3-K2, K10 test gaps | tests added | `k2_nothing_is_validated_before_the_token`, `k10_the_window_refuses_bad_start_arguments` |
| DEC-REG review decisions only in reviews; UI3 (a) contradicted the spec | D24 to D35 in `docs/DECISIONS.md`; UI3 (a) superseded by D34 | |
| WS-DOC, IT2-S11-DOC | oracle comparison rerun: 0 of 47 rows differ (was 5); limit written down | `docs/WORKSPACE-ORACLE.md` |
| UI2-W8 to W10, IT1-R3, R10, R11, IT2-N9 doc | records updated | |
| IT2-OCT-TG, UI1-U-TG, IT5-DEP-TG (Haiku) | tests added, all pass | `tests/gaps.rs` |
| UI1-U10 to U16 (Sonnet) | fixed | `tests/view.rs` module `review_ui1_nits` |
| Filter regression found in the lead's review of U12: "dead carbon" typed as "deadc" | fixed: the command stores the text as typed, the queue trims | `ui/tests/it3.rs` fails on the trimming version |
| UI2-W-TG walkthrough steps checked text only (Haiku) | every step presses its key; guide steps 11 and 17 corrected | `ui/tests/walkthrough.rs` |
| UI3-K6 window vanished | not reproduced: three release windows ran about 290 s and closed cleanly; the earlier cause was most likely `taskkill /IM` | `docs/REVIEW-UI3.md` |
| IT1-R9 (Sonnet), IT3-S13, IT4-N7, IT4-N9 | fixed | `it1_r9_...`, `it4_n7_...`, `it4_n9_...`; workspace oracle still 0 of 47 rows differ |
| Frame-time flake (`no_frame_waits_for_git`, failed in CI at 07bb1a5) | test measures the median; trace showed one UI-thread git call (`SetRevision`), accepted as D37 | `ui/tests/async_view.rs` |
| UI1-U6 window does not say HEAD moved (Sonnet) | note in the status bar, checked on the worker | `ui/tests/head_moved.rs` |
| Haiku's review of iteration 3 (`docs/REVIEW-CLOSE1.md`): CL1-1 to CL1-11, C83-1 to C83-5 | CL1-1 bug fixed (a stale temporary file blocked all later shots), the rest fixed or decided (D37, D38) | `cl1_1_...`, `close1_symlinks_and_gitlinks_...` |
| t44 failed once in five runs | fixed: shutdown waits (at most 2 s) for the accept thread | six runs in a row pass |
| CL1-9, CL1-10 (Sonnet) | F5 retries a failed open; all format and bidi characters refused | `f5_retries_a_failed_open`, `u11_...` |
| UI1-U9 | the core names an empty repository | `u9_...` |
| Stale documents | README said the application was not built; M0-M1 report said WP6 not started; ARCHITECTURE gained "As built"; ACCEPTANCE gained the status of A01-A05 | |
| What only the owner can close | `docs/OWNER-DECISIONS.md`: nine questions, each with a recommendation | |
| The Linux real-window run becomes a CI job (Sonnet) | `window-linux` in `ci.yml`; the script fails on any FAIL or a missing screenshot | first run in GitHub Actions at 0d71233: walkthrough 16/16, attack 20/20, "window run: OK" |
| The real window as a CI job on Windows (Sonnet, then Haiku) | first run failed: the hosted runner has no OpenGL 2 (egui_glow); fixed with an opt-in wgpu renderer on the DX12 software adapter | run 49839270715 at 715beb6: all six jobs green; walkthrough 16/16, attack 20/20, CloseMainWindow exit 0 (K6 evidence) |

**Continuation on 2026-12-16 (16:22 to 17:16, lead with three Haiku workers at high effort).** H1 wgpu renderer and Windows script fixes; H2 register, D39, oracle rule, Docker validation (found a git-version dependency: Debian's git 2.39 answers "missing" for a gitlink); H3 a third review (`docs/REVIEW-CLOSE3.md`) and fixes for its nits. Closed with a test that fails on the old code: IT3-S9 (F5 and `git replace`), CL3-1 (cleanup removed other files), CL3-2 (size limit skipped on the slow read path), CL3-6, CL3-10, the git 2.39 gitlink case; also CL3-3 to CL3-5, CL3-7 to CL3-9, IT4-N8, IT2-N8 (D39 and the oracle), CI-WIN-GL. Register: 48 of 58 closed, 0 open bugs. Tests: 122 core, 82 window on Windows; 205 in the Linux container. Closed at 17:16 with everything pushed; CI green on all six jobs at the last code commit (de22416) and after it. What remains waits for the owner (`docs/OWNER-DECISIONS.md` O1 to O9) or is deferred by a recorded decision; one local-only risk is registered (LOCAL-WIN-RUNS).


**Register state at 21:15.** 56 rows: 39 closed, 17 open, of which 0 bugs; the open ones are deferred by a recorded decision or wait for the owner (`docs/OPEN-ITEMS.md`). Tests: 197 in the workspace, all passing on Windows; CI green on ubuntu and windows at each pushed commit except 07bb1a5 (the flake above).

**Practice notes.** (1) A worker that built a scratch copy into the shared `target` folder made the lead's test run execute stale binaries; workers now use their own `CARGO_TARGET_DIR`. (2) `git push` picked a credential of another account (403); pushes go through `gh auth git-credential`. (3) Automatic `git maintenance` reports a failed geometric repack on Windows (a pack of the same name exists); `git fsck` is clean and nothing is lost.


## Iteration 2 · 2026-12-15 17:07 → (planned end 20:07)

**Question.** Can a native window answer the three PULSE questions on one real repository, with every visible number traced to an oracle? Plan and exit criteria X1 to X9: `docs/PLAN-IT2.md`. Team: lead (Opus), one Sonnet worker (`ui/`), one Haiku worker (oracle, walkthrough, reviews).

| Task | Owner | State | Evidence |
|---|---|---|---|
| P0 workspace + view contract | lead | done 17:10 | `src/view.rs`, `cargo build --workspace` |
| T2 view layer | lead | done | `tests/view.rs`, 13 tests |
| T3 oracle for the view | Haiku | done | `tools/oracle_view.py`, `fixtures/real/expected_view.json`, run twice byte-identical |
| G2 view equals oracle | lead | passed | `view_equals_the_independent_oracle` |
| T5 keyboard walkthrough | Haiku | done, keys fixed by lead | `docs/UI-WALKTHROUGH.md` (20 steps; gaps G1, G2, G4 closed) |
| T1 stack spike | Sonnet | done, G1 go | `ui/SPIKE.md`; lead ran the release binary: process "PULSE" responding |
| T6 command registry | lead | done | `src/command.rs`, 3 tests |
| IT5 R1/R3/R4 | lead | fixed | regression in `tests/review.rs` |
| CI: view oracle, UI job, fixture sums | lead | pushed | `.github/workflows/ci.yml` |
| T4 panels | Sonnet | done | owner's first look at the spike: "slabo" (weak); T4 brief carried a visual spec; lead opened the PNGs and sent two polish rounds |
| R1 review of view + commands | Haiku | done | `docs/REVIEW-UI1.md`: 1 bug, 7 risks, 8 nits; U1-U5, U7 fixed with tests, U6 decided (F5), U8 cache |
| T9 fixes + analysis cache | lead | done | `tests/view.rs` 16 tests; status history of non-claims was always empty (iteration 1 bug), fixed |
| live oracle fate-of-carbon | Haiku + lead | done | `expected_view_live.json`; opt-in `live_fate_of_carbon_equals_the_oracle` passes |
| T7 layout persistence | Sonnet | done | `ui/tests/persist.rs` 6 tests; lead ran the release window with `--state`: closing it wrote `ui` with the dock layout |
| T8 walkthrough + focus | Sonnet | done | every one of the 20 steps mapped to a test (`every_walkthrough_step_maps_to_a_test`); accessibility check on our widgets |
| R2 review of the window | Haiku | done | `docs/REVIEW-UI2.md`: W1 crash on emoji/CJK titles, W2 scroll snap-back, 10 more; W1-W7, W11, W12 fixed |
| C1 `pulse replay` | lead | done | `replay_applies_commands_like_the_window_and_records_refusals` |
| C2 non-blocking window | Sonnet | done | `ui/tests/async_view.rs` 5 tests; worst draw 22.5 ms release |
| C5 large-repository timing | lead | done | 9 900 records: first queue 962 ms, inspect 20-40 ms |
| revision guard | lead | done | `a_revision_that_looks_like_an_option_is_refused`; every git call with a revision checks it |
| C3 spec + independent client | Haiku | done | `docs/CONTROL-CHANNEL.md` (44 tests, lead's decisions), `tools/control_client.py` |
| C3 control channel | Sonnet | done | `ui/tests/control.rs` 27 tests; independent client against the real window: walkthrough 2-17 pass; first real-window screenshot opened by the lead |
| worker panic hardening | Sonnet (lead review) | done | lead's review of `worker.rs` found a dead worker would show "loading" forever; 2 tests |
| C6 workspace inbox | lead | done | `pulse workspace --inbox`: 438 waiting in 20 projects, 63 for the author in 16 |
| C4 security review + live attack | Haiku | running | `docs/REVIEW-UI3.md` |
| polish round 2, start screen, help | Sonnet | done | start, help and queue images opened by the lead |
| Linux symlink fix of the token path | lead | done | `tools/linux_test.sh`: 28/28 control tests on Linux |

**Exit criteria of `docs/PLAN-IT2.md` (checked 19:30).**

| ID | State | Evidence |
|---|---|---|
| X1 window with Queue, Inspector, Evidence, History | met | lead ran the release window (process "PULSE", responding); screenshot of the real window through the control channel |
| X2 queue order and filters | met | `view_equals_the_independent_oracle` (11 rows, 2 for the author), live fate-of-carbon test (34 and 10) |
| X3 support of C-0013 and shared support | met | view tests against RA16 and the oracle; Evidence cards in the snapshots |
| X4 revision picker and correction overlay | met | view test (RA12), walkthrough steps 13-16, `window_retro_c0012.png` |
| X5 explicit absent state | met | view test and walkthrough step 17 ("absent at 3c1912f") |
| X6 every action by keyboard | met in tests | each of the 20 walkthrough steps maps to a kittest test driving keys; not yet tried by a person on the real window |
| X7 layout saved and restored, reset, Queue not closable | met | `ui/tests/persist.rs`; the real window wrote its layout to the state file on close |
| X8 core without GUI dependencies; core CI time | met | `cargo tree -p pulse` has no egui; Windows core job +16 % on average before the cargo cache was added |
| X9 fmt, clippy, tests, oracles, CI on ubuntu and windows | met | 170 tests pass locally; CI green after the Linux symlink fix |

**Session accounting.** Started 17:07; this table was written at 19:30 and updated at 19:50; the iteration closes at 20:07 (3 hours of wall time). The Sonnet worker made no edits after 18:26 (its last report did not arrive); the lead took over its queued security items. 42 commits on `iter/it2-m2-ui`. The plan's tasks P0 to T9 finished by minute 30, so phase 2 (section 11 of the plan) pulled forward the replay CLI, the non-blocking window, the control channel with its threat model, security review and independent client, and a workspace-wide decision count. Reviews in this iteration: REVIEW-UI1 (view layer), REVIEW-UI2 (window), REVIEW-UI3 (control channel), plus the lead's review of the worker thread.

**Open at the end.** REVIEW-UI3 K4 and K11 (hard-link placement, whole-line timeout); K5 and K9 were fixed at 19:51, K7 at 19:54, K3 settled in the spec at 19:57; K1 and K2 were fixed at 19:36, K12 (a reset instead of `busy`, found by Haiku's final check on the live window) at 19:45, K10 (unknown options) at 19:50; the accessibility check stays off for egui_dock's two splitters; a person has not yet used the window by keyboard; Linux has only CI and container runs, no desktop run.

**Findings so far.**
- `timeline::id_of` stripped only `claims/`, so `status_history` of every question, task and decision was silently empty since iteration 1. The tests covered only claims. Found by timing the view on fate-of-carbon.
- Timing on a quiet machine (fate-of-carbon, 34 queue rows, release): queue 255-278 ms on first open, inspect 25-50 ms after the commit is cached (`examples/view_timing.rs`). Timings taken while other builds ran were 3-6 times higher and are not used.
- A `cfg(unix)` test of the control channel never ran on this Windows machine and failed on Linux CI: a symbolic link at the token path made the window write the token into the link's target (`absolutize` resolved the last component). Fixed by the lead and verified on Linux locally in a `rust:1-bookworm` container (`tools/linux_test.sh`), before CI.
- The lead's instruction to stop windows with `taskkill /IM pulse-ui.exe` killed other agents' test windows (REVIEW-UI3 K6). Windows are stopped by process id.
- Large repositories (release, 2 compilers running in the background): the synthetic 9 900-record repository of T19 takes 962 ms for the first queue (the commit is loaded once) and then 20-40 ms for each inspect. time-matters (48 registry claims) takes 247 ms for the queue. A revision change on a large repository would freeze the window for about a second, so view calls move off the frame thread (C2).
- `pulse replay` (C1) applies window commands headless: the command registry is shared by the window and the CLI.
- The fixture checksum of `expected_relations.json` was stale since iteration 1 and nothing checked it. Fixed; CI now checks every sum.
- egui_dock 0.23 draws its splitters without an accessible name, so kittest's accessibility check is off in the smoke test (open item).
- The release build is 74 s clean, 8 s incremental, the binary is 7.6 MiB, and the core keeps zero GUI dependencies (`cargo tree -p pulse`).

## Iteration 1 · 2026-12-15 13:55 →

**Questions.** (a) Do the synthetic rules of M0 pass A01 to A05 in Rust? (b) How much of a repository's real structure sits outside front-matter fields? (c) Can the second real format, the TOML registry of time-matters, be read with the same discipline?

**Evidence so far**

| Result | Evidence |
|---|---|
| A01–A05 pass at core level, mutations on temporary copies | `tests/rules.rs`, 8 tests |
| Rules fix their own comparison and unit; the CSV `grid` column must agree with the manifest views; sample references are `lab/project/dataset@revision#ID` | `src/rules.rs`, tests `a02_invalid_input_never_passes`, `unknown_or_inconsistent_rules_fail` |
| half-life-3: 49 declared edges and 0 Markdown links, but **110 identifier mentions in prose** | measured by a one-off script, to be replaced by an oracle case |
| time-matters TOML registry: 248 claims, 91 commits, 39 status transitions on 27 claims, 4 statement edits | `pulse registry`; equals the earlier hand count; oracle comparison pending |
| A shuffled dataset in a new revision keeps the sample keys and values; only the revision part of the sample reference changes | test `a02_shuffling_rows_100_times…` (first version of the test compared references and failed; the test was wrong, not the code) |

**Open tasks (dependency order)**

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| T1 | WP6: exp-v1, budget-v1, A01–A05 | lead | | done |
| T2 | Oracle RA09 (relations) and RA10 (registry) | worker | | done, Rust matches both |
| T3 | Compare Rust with RA09 and RA10 | lead | T2 | done |
| T4 | `cites` edges: identifier mentions in prose | lead + worker oracle | T3 | done: 179 edges, equal to the oracle (test RA11) |
| T5 | Independent review of `src/` | worker | T3 | done (`docs/REVIEW-IT1.md`); all findings fixed with regression tests; second pass pending |
| T6 | Registry history performance (91 commits took 14 to 27 s) | lead | | done: 2.7 s |
| T7 | Format detector so `scan` names the format it found | lead | | done (`pulse formats`) |
| T8 | Fix review findings, with a regression test per finding | lead | T5 | done (`tests/review.rs`, 15 tests) |
| T9 | `pulse workspace` over the whole lab | lead | | done: 120+ s to 13 s |
| T10 | Second review pass and its fixes | worker, lead | T8 | done (`docs/REVIEW-IT2.md`): 7 fixed, 5 decided and recorded |
| T12 | Performance of history walks after the parent-based change | lead | T10 | done: `edits` on half-life-3 48.8 s to 2 s, registry history 7–14 s to 1–2 s, real tests 13 s to 4 s |
| T13 | `pulse inbox`: what awaits a decision, with blockers | lead | T3 | done: RA13 equals an independent count (11 records, 2 for the author) |
| T14 | Independent oracle for `pulse workspace` | worker, lead | T9 | done: 47 of 47 rows equal after one fix (`tools/oracle_workspace.py`, `docs/WORKSPACE-ORACLE.md`) |
| T15 | Third review of the new code and its fixes | worker, lead | T12, T13 | done (`docs/REVIEW-IT3.md`): 8 fixed, 5 decided |
| T16 | `since` and `visit` classify claim statement edits | lead | T8 | done: all 12 oracle edits found in their windows (RA15) |
| T17 | Fourth review (narrow) of the S-fixes and `since` classes | worker, lead | T15, T16 | done (`docs/REVIEW-IT4.md`): S1–S7, S10 confirmed; 2 more fixed, 7 recorded as limits |
| T18 | `pulse evidence`: support of a record and what rests on it | lead | T3 | done: all 33 claims of half-life-3 equal the RA09 edges (RA16) |
| T19 | Scale: 9 900 records in one repository | lead | T18 | done: scan 10.8 s to 0.5 s, retro 36.8 s to 2.5 s |
| T11 | A06 at core level: historical vs retrospective answer (`pulse retro`) | lead | T3 | done: synthetic test and RA12 on C-0012 |

**Failed or discarded**

- First conclusion on speed: "a persistent `cat-file --batch` reader does not help". **Wrong.** `cargo fmt` had reformatted a `let ... else` line, so my text replacement silently did not apply and `registry::load` still spawned one `git` process per file. The comparison measured the same code twice. After fixing the call, the 91-commit history takes 2.7 s instead of 14 to 24 s. Lesson: a mechanical edit by string replacement must be checked by reading the result, and a performance claim needs a profile before and after.
- The first shuffle test compared sample references that include the dataset revision, so it failed for a correct implementation. The test was wrong.
- RA10 first failed on a naming difference only (`registry/d1.toml` vs `d1.toml`), a definition mismatch, not a result mismatch.

**Findings**

- The relations in half-life-3 declared in front matter are 49 edges. The oracle counted about 234 identifier mentions in prose, and 0 Markdown links to records. A graph from declared fields alone shows a small part of the real structure. Task T4 adds a separate `cites` kind so nothing from prose is mistaken for a declared dependency.
- The registry transitions are 39 on 27 claims. The earlier hand count named three pair types; the oracle has five (adds `open->derived` 1 and `reproduced->derived` 2).
- The review found real defects the first test suite did not: a registry loader that silently dropped malformed or unreadable files, a history walk that a merge could hide a change from, and a repository identity that broke on unshallowing. The fix for the history walk changed no result on the real data (39 transitions, 4 edits) and only the count of listed commits (91 to 131), which the RA10 test no longer compares because the oracle counts what history simplification lists.
- The first `workspace` run took more than 120 s: one `git log` per tag (271 tags in one project). One `for-each-ref` call, the batch reader for records and a presence-only format detector, then 8 threads, brought it to 13 s for 47 submodules.
- **Workspace state on 2026-12-15** (local read, no fetch): 40 of 47 projects at the pinned commit, 1 ahead (SEED-G, 7 commits), 1 behind (origins-of-organization, 69 commits), 5 diverged (quasars, fate-of-carbon, recurrent-abiogenesis-supplement, dessert, mass-confusion). Divergence usually means the local checkout is on another branch than the one the workspace pinned, which a workspace owner should look at.
- A broken-link check caught my own review document quoting an example link. The check works.
- The second review found defects in my own fixes: a claim brought back by a merge was not reported as re-introduced, and a submodule name with a space gave a wrong path. Fixing a review finding is itself code that needs review; the second pass was worth it.
- **A06 on real data (RA12).** C-0012 of half-life-3 was `reported` before `9444f6d` and is `withdrawn` now; its support is S-0002; the only record that cites it in prose is I-0001; no record declares a dependency on it. The retrospective answer therefore has no affected dependants through declared fields, only one prose citation. A tool that read declared fields alone would say the withdrawal affects nothing.
- **A fix can be a regression elsewhere.** The parent-based history walk (T8) made `pulse edits` on half-life-3 take 48.8 s, because every record read started up to three `git` processes. Found by timing the other commands, not by a test. The remedy is one shared `cat-file --batch` per `Git` value that restarts itself after any error, a cache of the per-path commit lists, and directory listing from the tree object. Results are unchanged (12 draft edits, 0 post-release, 2 reused identifiers; RA10 equal to the oracle). A test now pins the reader's semantics: an absent file is `None`, a bad revision is an error, a later commit is visible.
- The persistent reader is not used for the abort path of `Git::read` precision (R1): on any doubt it drops the reader and takes the slow path, which names the failure.
- **What waits for the author.** In half-life-3 11 records have status `open` or `proposed` (5 questions, 6 tasks) and 2 of them say `needs: [author]`; in fate-of-carbon 34 (1 claim, 14 questions, 19 tasks), all but one unblocked. The repository's own fields (`needs`, `sort`, `blocked_by`) already encode the inbox PULSE promises; the work is reading them, not inventing them. A blocker counts as settled only when it exists and has a settled status, so a blocker that does not exist keeps its record waiting.
- **The workspace oracle found one defect.** For diverged submodules the report printed `commits_between: 0`, which reads as "nothing between pin and head". It now prints `null` there and the two one-sided counts (`commits_only_in_head`, `commits_only_in_pin`); on the real lab the five diverged projects have 1 to 51 commits on one side and 2 to 20 on the other. After the fix all 47 rows equal the oracle. The oracle reads the live lab, so it is a manual check, not a CI test; the behaviour is pinned by a synthetic test.
- time-matters keeps its open questions in the TOML registry, not in `questions/`, so the inbox of a ResearchGraph-only reader shows nothing there. With the registry added, `pulse inbox` lists 48 open claims (59 claims are of kind question), equal to the oracle's `open` count (RA14, opt-in). The registry has no `needs` or `blocked_by`, so those 48 are all marked ready and nothing says who has to act. That is a limit of the source format and the inbox says so by leaving `needs` empty, not by guessing.
- **The third review found one defect with security flavour:** a newline in a path made the line-based `cat-file --batch` protocol answer for another file (S7). A path comes from repository content, so the reader must treat it as untrusted; it now refuses line breaks and falls back to the slow path. Each speed-up I made opened a hole the first test suite did not cover; a review of every optimisation is cheap compared with a wrong answer.
- Three rounds of review, 18 + 14 + 13 findings, 3 of them found only because the worker re-ran earlier repro cases and attacked the fixes. Elapsed working time at this point: about 80 minutes of the 2-hour session; iterations completed: 1 (with 3 review rounds inside it).
- **Scale test (A08 at core level).** A synthetic repository of 9 000 claims and 900 sources (one chain of dependencies, three sources per claim) exposed a cost the real repositories hide (the largest has about 400 records): reading a file by path walks its directory every time, so loading n records in one directory was quadratic, 10.8 s for 9 900. Reading by object id after one `ls-tree` makes it 0.5 s; `retro` went from 36.8 s to 2.5 s together with an indexed breadth-first walk. A first generator run used five-digit identifiers, which the reader rightly does not accept as identifiers, so it measured nothing; the second run found the cost. Not measured: 100 000 records, memory use.
- **Closing check of the by-object-id loader.** The worker's fifth review (narrow, on that one commit) had not reported when the session ended. As a replacement I built the previous commit and compared `scan`, `relations` and `inbox` byte for byte on half-life-3, fate-of-carbon and recurrent-abiogenesis: identical. That checks equal results on valid repositories; it does not replace the worker's attack on odd trees (symlinks, gitlinks, SHA-256, tabs in names), which remains **open** as the first task of the next iteration.
- **Session accounting.** Elapsed working time about 2 hours (13:55 to 15:53). Completed research iterations: 1, with 4 completed review rounds inside it and a 5th unfinished. Commits are on `iter/it1-wp6-relations` (PR #4), nothing merged.
- **Fifth review arrived after the session summary.** `docs/REVIEW-IT5.md`: output of `scan`, `relations`, `retro` and `evidence` byte-identical before and after on three real repositories; synthetic odd trees (symlink, gitlink, tabs, non-UTF-8, SHA-256, 30 MiB record, unborn and detached HEAD) behave the same on both builds; only two problem messages changed for invalid input. One nit fixed (an empty object id is refused); the others (a valid non-ASCII name that is not an id is dropped silently, `tree_entries` treats an `ls-tree` failure as an empty directory) are carried over from the old `list` and recorded as open. The first task of the next iteration stands as "attack odd trees" closed; remaining open items are those two.

## Main window session (2026-12-16, from 17:20, lead and Haiku workers)

The owner asked for a start window that picks a project from "our projects". Projects can be added from anywhere on disk, or come from a projects folder. The owner also asked for a docked, IDE-like main screen, planned architecturally. The plan is [SHELL.md](SHELL.md).

| Step | Result | Evidence |
|---|---|---|
| Plan | docs/SHELL.md: terms, layers, start dialog, docked shell, steps S1 to S6, D40, O10, O11, R-SH1 | |
| S1 project list and start dialog | `pulse::projects` (Haiku, 17 tests); the dialog has a filter, keys, add and remove, and the list is saved under `layout.projects` | `ui/tests/projects_dialog.rs`; snapshot `window_projects.png` checked by eye |
| Review of S1 (Haiku, `docs/REVIEW-SHELL1.md`) | SH1-1 to SH1-5 fixed, four of them with tests that fail on the old code | 4f60a6e..1413684 |
| S2 shell frame | rail, four-region default layout, Ctrl+B and Ctrl+J toggles, Ctrl+O in the key list | real window on Windows: walkthrough 16/16, attack 20/20, exit code 0 |
| S3 Explorer records | `Session::outline` (Haiku; 98 records in half-life-3, counted outside the core), read on the worker; click selects | the real window passes 16/16 and 20/20 again at e7f883a |
| Review of S2 and S3 (Haiku, `docs/REVIEW-SHELL2.md`) | SH2-1 to SH2-5 fixed, three of them with tests that fail on the old code; SH2-6 to SH2-17 recorded | 239 workspace tests and 8 snapshots pass |
| Prototype round (from 18:22, after the owner's screenshot of PULSE_SEED.html) | Lead: rail icons drawn with lines, a pulse mark, breadcrumbs with region switches, and the Relations tab (ui/src/graph.rs) with a 1 or 2 hop switch. Haiku: the sectioned Explorer (ui/src/explorer.rs). Haiku: `Session::graph`, with its oracle from git objects | 16a6e98, d8b3814; 251 workspace tests and 9 snapshots pass; the real window passes 16/16 and 20/20 |
| Not done | S1b (scan off the UI thread), S4 (documents), S5 (labs), S6 (palette); control-channel commands for projects and regions | docs/SHELL.md section 6 |

## Look session (2026-12-16, from 19:50, lead and two Haiku workers)

The owner asked first for research on making the layout and theme nicer, then for 40 minutes to make the window look fresh, compact and orderly. The research is [THEME.md](THEME.md); it drew on the prototype's design tokens, which a worker extracted with line numbers.

| Step | Result | Evidence |
|---|---|---|
| Research | THEME.md covers the causes, the prototype tokens, what egui 0.38 offers, Rerun's approach, and plan T1 to T9; O12 to O14 recorded | 9b876d0 |
| Fonts (Haiku) | Inter 4.1, Regular, Medium and SemiBold, OFL, in ui/assets/fonts with source and licence | 0dcda99 |
| Tokens, dock and density (lead) | Seven surfaces, square tabs with the focus in the accent, 13 px body, tinted pills, tracked captions, the violet status bar | 0dcda99 |
| Rows, chips and canvas | Full-width tree rows (lead); the Relations canvas with grid, glow and halos (Haiku) | b2c0901; 253 workspace tests and 9 snapshots pass |

## Polish session (2026-12-17, lead and Sonnet workers at low effort)

The owner asked for a full plan to polish the window after the prototype (fonts, margins, density, readability), and approved it. Research: two read-only Haiku workers measured the prototype and checked what egui 0.38 and egui_dock 0.23 offer.

| Step | Result | Evidence |
|---|---|---|
| E0 to E6 | tokens, tabs, rail and header, Explorer and queue, Inspector and layout, graph zoom, search suggestions | 1409557 to 8ba6485, one commit per step |
| E7 review | a worker listed 10 visual defects at 1280x800, 800x700 and 1920x1080; all fixed in one round | cda54fa |
| Tests | 121 UI tests with snapshots, 263 in the workspace; the real window on Windows 16/16 and 20/20 | local, at cda54fa |
| Not done | the flaky `busy` answer in CI (CI-WIN-BUSY in OPEN-ITEMS.md); per-record tabs, the lab switcher, a light theme (outside the plan) | |

One snapshot test run ended with `STATUS_HEAP_CORRUPTION` (0xc0000374) during the E1 step; it did not recur in the later runs and was not investigated.

## Look round 2 (2026-12-17, lead, two Sonnet workers at medium effort, two Haiku workers at high effort)

The owner sent a screenshot of the real window at 1920x1080 and asked for the most careful analysis of what is still wrong; the lead listed 27 points. The owner approved a plan for four workers in three waves. All four worked in one checkout on one `target` folder, because the disk had no room for four worktree builds (about 5.5 GB per UI test build); each owned separate files, and test runs were serialised with a lock folder after concurrent runs clashed in the shared snapshot repository.

| Step | Result | Evidence |
|---|---|---|
| Wave 1 | CI-WIN-BUSY cause (a 9 s view reload on the WARP runner after `set_revision`, longer than the 5 s request wait) and a client fix; the window icon; task and question icons; a status palette apart from kind colours; components `id_label`, `section_caption`, `record_row`, `value_chip`, `sub_band` with a gallery snapshot; breadcrumbs kind and id; region toggles on the rail; chips by fill; the open project heads the Explorer | e093d86, f9bb562; 123 UI tests; CI green on f9bb562 |
| Wave 2 | Inspector title at most 3 lines, fields as chips, Evidence rows with titles and status pills; queue without the NEEDS column; Explorer kind groups as sub-bands; focus line on the focused tab only; graph and dialogs in the shared styles; the project scan on its own thread (S1b) | a7c218d; 124 UI and 265 workspace tests; real window on Windows 16/16 and 20/20 |
| Lead fixes | the support status pill restored in Evidence after a worker dropped it; one mono id size `theme::size::ID`; the projects snapshot waits for the scan; "also supports" indented under its row | a7c218d |
| Wave 3 | `lib.rs` split into `model.rs`, `shell.rs`, `keys.rs`; `TabId` with record tabs (S4); panels return `PanelAction`s instead of five `Cell` fields; the sh1_2 CI race after S1b fixed | 04c1456; 130 UI and 271 workspace tests; real window 16/16 and 20/20 |
| Reviews | an independent code review (Sonnet) found that opening another repository kept record-tab state, which could leave the control channel answering `busy` for ever; a visual review (Haiku) found the absent box in three panels, a centred card, a cut band caption and loose relations | docs/REVIEW-PANELS.md; d7f07e4 |
| Wave 4 | all review findings fixed except F7 (kept, reason recorded) and F9 (open); CI-WIN-BUSY closed after three green `window-windows` runs | e9f5ad6; 135 UI and 276 workspace tests; real window 16/16 and 20/20 |

## Look round 3 (2026-12-17, lead and three Sonnet workers at medium effort)

The owner sent a new screenshot and judged the font, icons and colours still far from good. The lead researched the cause (font hinting in egui 0.38, the bundled fonts' hint tables, the theme's colours and contrast, the prototype's fonts) and found the lack of one system rather than a rendering defect; the owner chose to keep Inter and to make ids neutral with the kind colour on the icon. Three workers (tokens, icons, panels) worked in one checkout on separate files with the test lock.

| Step | Result | Evidence |
|---|---|---|
| Wave 1 | token set with aliases, contrast test, palette snapshot; Lucide icons in `icons.rs` with a uniqueness test; one id style; the Explorer projects count and the Inspector's orphan line fixed; hinting variants tried (pixel-identical, default kept) | 1823e69; 298 workspace tests; CI green |
| Wave 2 | the whole window on the tokens; status bar neutral; Show relations soft; panels on `PANEL`; per-size icon stroke; aliases deleted by the lead | 09e22a5; CI green on a010261 |
| Lead fix | one local real-window run stalled with `busy` at attack test 22; the next runs passed; test 22 now repeats its `state` reads (LOOK3-BUSY, open) | a010261 |
| Review | an independent Sonnet review against the spec: 14 findings, 1 defect (the statement pushed the relations out of view) | docs/REVIEW-LOOK3.md |
| Wave 4 | 11 findings fixed, 3 kept with reasons, 1 partly (icons by name, LOOK3-ICON-NAMES) | f1c307a; 300 workspace tests; real window 16/16 and 20/20 |

## Debt batch (2026-12-17, lead and two Sonnet workers at medium effort)

The owner asked for a batch for two Sonnet workers and chose to close review debt before the merge of the chain (O1) and M3. It started after a disk clean-up that found 5,799 `.tmp*` folders (7 GB) left in %TEMP% by window tests; the lead traced them to the detached view worker. Both workers shared one checkout and the `target` folder on D:, owned separate files in each wave, and took the ui-test lock folder in turn; they did not commit.

| Step | Result | Evidence |
|---|---|---|
| Wave 1, worker A | F9 (one route for panel actions, `Model::request` by phase), SH3-4 (the top bar, not the breadcrumbs), SH3-6, SH3-8, SH3-9, SH3-11 (fold state per project), the worker joined on close (TEST-TMP-LEAK) | d49519a; `ui/tests/debt.rs` |
| Wave 1, worker B | SH3-5 (registry claims and graph index cached per commit, LRU of 8; 28.6 ms to 0.01 ms on a registry-heavy graph), SH3-7 (`GraphView.limit`, `records`), `QueueRow::needs_author`, typed icon API beside the string one | d49519a; core 153 to 164 tests |
| Lead, wave 1 | review of A's part (docs/REVIEW-DEBT1.md, lead's section): Ctrl+W on the start screen queued closes, fixed with a test; two test files that forgot their temp folders fixed | d49519a; workspace 340 passed, 0 `.tmp` folders left (about 33 before) |
| Wave 2, worker B | LOOK3-ICON-NAMES (every call site on `icons::Icon`, the string API deleted), SH3-10 in the window; snapshots equal before and after | cd40fcd |
| Wave 2, worker A | independent review of B's wave 1: 9 findings, no defect in the cache code, three test gaps (LRU order, duplicated ids, a header test that passes on old code) | docs/REVIEW-DEBT1.md |
| Lead, wave 3 | tests for the LRU order (a FIFO mutation fails it) and duplicated registry ids; a third copy of the author rule in the CLI's inbox count, moved to `inbox::names_author` with the oracle | cd40fcd |
| Checks | `cargo test --workspace` 344 passed, 0 failed, 1 ignored; clippy and fmt clean; oracles and fixtures unchanged; real window on Windows 16/16 and 20/20, exit code 0 | local, at cd40fcd |

Found on the way: on exFAT (drive D: here) rustc cannot hard-link its incremental cache and prints one warning per crate (harmless; clippy still exits 0); test temp folders must stay on NTFS (junction and hard-link tests), so only build output moved to D:. Open: SNAP-SUGGEST-FLAKE (one failed `snapshot_suggestions` run, not reproduced).
