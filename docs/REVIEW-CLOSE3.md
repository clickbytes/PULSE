# REVIEW-CLOSE3: independent correctness review

**Status: record** of 2026-12-16 · not updated

Scope: the commits no review had covered yet.

- 4a486f3 `src/git.rs`: `Head::Submodule`, `MAX_OBJECT`, `take`/`skip`, symlink mode 120000 in `tree_entries`.
- eae082b `ui/src/control.rs`: shutdown wait bounded to 2 s with `is_finished`; `src/view.rs`: `Session::open` empty-repository message.
- 1334cc1 `src/retro.rs`: `retrospect` loads each commit once.
- 48dd6b8 `ui/src/control.rs` `write_shot`: removal of leftovers older than an hour.
- 7107c4d `tools/windows_window.ps1`: process handling, exit codes, stop by process id.

Reviewed at HEAD 48dd6b8 on `iter/it3-closing`. Findings refer to the committed code (read with `git show`). While the review ran, the branch moved to e6cfb47 (IT3-S9, `Session::refresh` in `src/view.rs`); that commit does not touch `Session::open` or any reviewed hunk. Other edits also appeared in the shared tree, and this review did not make them: `.github/workflows/ci.yml`, `docs/CLI.md`, `docs/OPEN-ITEMS.md`, `src/view.rs` (the `refresh` method only), `tests/view.rs`, `tools/windows_window.ps1` (a wgpu option, not reviewed), `ui/Cargo.toml`, `ui/src/main.rs`. Nothing was committed, stashed or replaced in the shared tree.

Method, for the evidence labels:

- Old binary: built from a worktree at 4a486f3 (`cargo build -p pulse`, `CARGO_TARGET_DIR` in the scratchpad). The worktree was removed after use.
- HEAD binary: built from the shared tree with `--locked` after `cargo clean -p pulse`. A first attempt reused the worktree's artifacts (cargo saw the same package path and did not recompile), so it was discarded; the second build logged `Compiling pulse (<checkout>)`. The two binaries have different SHA-256 values.
- Fixtures: `fixtures/real/*.bundle` copied to the scratchpad and cloned into fresh repositories (`HEAD` set to `main`). Two annotated tags (`ann-1`, `ann-2`) were added to a scratch clone, never to a fixture. `fixtures/real/SHA256SUMS` checks OK for every line.

## Findings, most severe first

| ID | kind | where | input | observed or expected | check |
|---|---|---|---|---|---|
| CL3-1 | bug | `ui/src/control.rs:448-463` (`write_shot`, 48dd6b8) | Screenshot to `a.png` in a folder holding `.a.png.notes.tmp` (a user file, mtime 2 h old), `.a.png.x.png.7-0-0.tmp` (old), `.a.png.1-1-0.tmp` (young), `a.png.x.png` and `.a.png.bak`. | Observed: the user file `.a.png.notes.tmp` is removed, and so is the leftover of the longer name `.a.png.x.png.7-0-0.tmp`. The young file, `a.png.x.png` and `.a.png.bak` are kept. Expected: only crash leftovers of this target, named `.a.png.<pid>-<seq>-<nanos>.tmp`; the loop checks only the prefix `.<name>.` and the suffix `.tmp`. The test `c83_3_...` covers only `.shot.png.<n>-<n>-<n>.tmp`. | [run] (the loop copied into a standalone rustc program; the ui crate was not built) |
| CL3-2 | bug | `src/git.rs:151-172` (`Git::read` falls back to `read_slow`, line 175, on any batch error); callers `formats.rs:9`, `timeline.rs:31,145,159,164`, `pins.rs:67`, `inputs.rs:21`, `state.rs:119,173,196` | A 256 MiB + 1 blob at HEAD named `IDS.txt`. | Observed: `pulse formats` answers `IDS.txt present` (the whole object is read by `git cat-file blob`), while `pulse scan` refuses the same object with `more than the 256 MiB this reader loads`. Expected (4a486f3 text, CL1-6): the object is skipped and reported, not loaded. The `MAX_OBJECT` guard does not hold on the `Git::read` path, and the two commands disagree. | [run] (`formats` and `scan` on a scratch repository); [read] the fallback path |
| CL3-3 | bug | `tools/windows_window.ps1` lines 46-48 at 7107c4d (`Start-Process -ArgumentList $args`); `$repo`, `$token`, `$shots`, `$work` come from the checkout and TEMP folders | A checkout or TEMP path with a space, such as `C:\Users\John Smith\...`. | Observed: `Start-Process` joins the array elements without quotes, so the window receives `C:\Users\John` and `Smith\half-life-3` as separate arguments (PowerShell 7 and 5.1 both). The window cannot start, and the script reports a missing control port and exits 1. Expected: each argument quoted. The CI paths (`D:\a\...`) have no space. | [run] (a child script that prints its arguments, started as in the script); [read] the consequence in the script |
| CL3-4 | bug | `tools/windows_window.ps1` line 34 at 7107c4d, `git clone -q <bundle> $repo 2>$null` under `$ErrorActionPreference = 'Stop'` (line 9); the header (line 3) says the script works in Windows PowerShell 5.1 | Windows PowerShell 5.1 with the fixture bundle, whose `HEAD` ref is missing, so git prints `warning: remote HEAD refers to nonexistent ref`. | Observed: under 5.1 the clone line throws that warning as an error, so the outer `catch` sets status 1 and the window never starts. Under PowerShell 7 the same line finishes with `LASTEXITCODE` 0. Expected: 5.1 works as the header claims, or the claim is removed. CI uses `pwsh`, so CI is not affected. | [run] (the exact line on a scratch copy of the bundle, in both shells; the full script was not run) |
| CL3-5 | risk | `tools/windows_window.ps1` lines 86-105 at 7107c4d (`finally`, `exit $status`) | The window exits with code 1 after `CloseMainWindow`, or it is stopped by `Stop-Process` after 10 s. | Observed: the exit line goes to `window-exit.txt`, but `$status` is not changed, so the script exits 0 and the CI job passes. Expected: the commit message calls the exit code "the evidence REVIEW-UI3 K6 asked for" (exit code 0); a non-zero exit or a forced stop should fail the run or be explicit in the result. | [read] |
| CL3-6 | nit | `src/git.rs` `tree_entries` (kind taken from `ls-tree`, a gitlink is `commit`); `src/record.rs:219` | A record-named gitlink, `claims/C-0001.md`, at a commit this repository lacks. | Observed: `is a commit, not a file`. Expected per the 4a486f3 message (CL1-4): `is a submodule, not a file`. That text is correct on the batch path (`...:IDS.txt is a submodule, not a file`), and the CL1 test covers only that path. | [run] (`scan` of a scratch repository with a gitlink at `claims/C-0001.md` and at `IDS.txt`) |
| CL3-7 | nit | `ui/src/control.rs:651-678` `shutdown` (eae082b) | The wake connection fails and the accept thread stays in `accept`. | Observed: the comment says "At most 2 s", but the 500 ms wake connect runs before the 2 s wait, so the total can reach 2.5 s. The left-behind thread keeps the listener bound until the process exits, so a second window in the same process cannot bind the port. Expected: the comment states the real bound. | [read] (not built, not timed) |
| CL3-8 | nit | `tools/windows_window.ps1` line 92 at 7107c4d, `Stop-Process -Id $win.Id -Force` inside `finally` | The window exits in the gap after `WaitForExit(10000)` returns false. | Expected: `Stop-Process` on a process that is already gone throws under `Stop`. Inside `finally` that ends the script before `window-exit.txt` is written and before `$work` is removed. Expected: `-ErrorAction SilentlyContinue` or a `HasExited` check. The window is narrow. | [read] (the throw was not reproduced) |
| CL3-9 | nit | `tools/windows_window.ps1` line 62 at 7107c4d, `$py[1..($py.Count)]` | `$py` is `python` (one element) or `py -3` (two elements). | Observed: the expression is off by one but gives the right result, because the out-of-range index yields `$null`, which `Where-Object` drops (no extra arguments for `python`, `-3` for `py -3`). Expected: `$py[1..($py.Count - 1)]` or `Select-Object -Skip 1`. | [run] (PowerShell 7 only) |
| CL3-10 | nit | `src/git.rs:137-146` `Git::commit` | An ambiguous short id passed as `--rev`. | Observed: every failure becomes `unknown revision X`, so an ambiguous id is not named as such. CL1-5 covers the batch path only. Through `retro`, the `is_ancestor` check reports `cannot compare` first. Expected: say `ambiguous`, as the batch path does. | [read] (an ambiguous prefix was not constructed) |

## Checked and correct

- 1334cc1 `retro`: `snap.commit` is the full object id. `record::load` stores `git.commit(rev)`, which is `rev-parse --verify --quiet <rev>^{commit}`; every `scan` output shows a 40-character `commit`. [run] for the output, [read] for the code.
- 1334cc1 `retro`: `git.commit(at) == snap.commit` compares two results of the same resolver. A lightweight tag, an annotated tag, a short id, a `^` or `~` form and a full id all resolve to the same commit when they name it, and different commits never compare equal. [run]: 26 cases.
- 1334cc1 `retro`: output is byte-identical between 4a486f3 and HEAD on half-life-3 (and on the time-matters fixture). Stdout, stderr and exit codes all match for the 26 cases, which cover `at == now` (through HEAD, a tag, a short id and a full id), annotated tags, `^`/`~`, and the error cases (not an ancestor, unknown revision, `HEAD^{tree}`). The `retro.rs` at 4a486f3 equals `1334cc1^` (empty `git diff`). [run]
- 1334cc1 `retro`: when `at == now` the snapshot is loaded once and reused for the 'then' view; otherwise two loads. [read]
- 4a486f3 `take`/`skip`: a blob of exactly 256 MiB loads; 256 MiB + 1 is refused with the expected message; the records after the refused blob still load, so the stream stays in step. [run] (scratch repository; the two records read after the skip are parsed)
- 4a486f3 symlink mode 120000: a symlink named like a record reports `is a symbolic link, not a file`. [run] (`scan`, and `close1_symlinks_and_gitlinks_are_named_and_the_reader_stays_in_step` passes). A symlink not named like a record is skipped by `continue`. [read]
- 4a486f3 `Head::Submodule`: a gitlink at `IDS.txt` reports `is a submodule, not a file`, and the CL1 test passes. [run]
- 4a486f3 `has_tree` queries `rev^{tree}`, so commits are recognised. [read]
- eae082b `Session::open`: an empty repository reports `repository has no commits`, the same text as `state.rs`. Test `u9_an_empty_repository_says_it_has_no_commits` passes. [run] The committed text matches what was read. A repository with commits but an unresolvable `HEAD` keeps git's message, because `rev-list --all` is not empty. [read]
- eae082b `shutdown`: the wait checks `is_finished` before `join`; `accept_loop` owns the listener and drops it on return, so the listener is closed before `is_finished` turns true; a panicked thread is joined and its error ignored. [read]
- 48dd6b8 `write_shot`: the target itself is never removed, because its own name cannot start with `.<name>.`. A young temporary file is kept, a file without the `.tmp` suffix is kept, and a real file of a longer name (`a.png.x.png`) is kept. [run] (standalone copy of the loop)
- 7107c4d `windows_window.ps1`: the window is stopped by the process id from `Start-Process`, not by name; `$LASTEXITCODE` is checked after `cargo build` and after each client call; the client prints `FAIL` only for a failing step or a failing precondition, so the `Get-Count 'FAIL'` line count is not inflated by a summary line. [read]
- The fixtures: `fixtures/real/SHA256SUMS` checks OK for every file; the fixtures were not modified. [run]
- Tests at HEAD: `cargo test --locked -p pulse --test review close1_symlinks...` and `--test view u9_an_empty...` pass. [run]

## Not run

- The ui tests (`ui/tests/control.rs`, including `c83_3_...`, the shutdown and accept-loop tests). The ui crate was not built, so the `write_shot` evidence is a standalone copy of the loop, and the shutdown analysis is by reading only.
- The full `tools/windows_window.ps1` run: it needs a release build of `pulse-ui` and a desktop window. Only its clone line and its argument passing were run. `tools/control_client.py` was not run.
- The full core test suite (only the two targeted tests).
- Timing of the shutdown bound (CL3-7) and the behaviour with a left-behind accept thread.
- The ambiguous-id path of `retro` and `Git::commit` (CL3-10): no colliding prefix was built.
- Memory use of the `Git::read` fallback (CL3-2): only the output difference was measured.
- `Session::open` on a repository whose `HEAD` is unborn while other refs have commits.
- The 1334cc1 parent (0d71233): not run separately, since its `retro.rs` equals the one at 4a486f3.
- The uncommitted edits in the shared tree (listed above): not reviewed. In particular the wgpu option in `tools/windows_window.ps1` and the `refresh` change in `src/view.rs` are outside this review.
- Retro load counts are not instrumented; the "loads once" statement is from reading the code.

## Lead's status (2026-12-16)

| ID | Status |
|---|---|
| CL3-1 | Fixed in 3b69f86: the cleanup accepts only `.<target>.<pid>-<seq>-<nanos>.tmp`; `cl3_1_cleanup_keeps_files_it_did_not_make` fails on the old code. |
| CL3-2 | Fixed: `read_slow` asks `git cat-file -s` first and refuses over `MAX_OBJECT` with the batch reader's wording; `close3_cl3_2_...` (Haiku) fails on the old code and passes now. |
| CL3-3 to CL3-5, CL3-8, CL3-9 | Passed to the owner of `tools/windows_window.ps1` (wgpu work in progress). |
| CL3-6 | Fixed (uncommitted): `tree_entries` gives a gitlink the kind `submodule`, and `read_slow` answers `{rev}:{path} is a submodule, not a file`, as the batch reader does; `close3_cl3_6_a_gitlink_is_a_submodule_on_every_path` fails on the old code and passes now. |
| CL3-7 | Fixed (uncommitted): `shutdown` has one 2 s deadline for the whole call, measured from its start; the wake connection is repeated until the accept thread has finished, and the log line says "within 2 s". A thread still in `accept` at the deadline keeps the port until its next connection; that accept then returns and exits on the stop check. No deterministic test for that path (a failed wake cannot be forced through the API). `ui` control tests pass twice (36 passed, 1 ignored, as before) and clippy is clean. |
| CL3-10 | Fixed (uncommitted): `Git::commit` runs `rev-parse` with `LC_ALL=C` and answers `{rev} is ambiguous`; `is_ancestor` passes that error through, so `retro` names it too; `close3_cl3_10_an_ambiguous_revision_is_named_as_ambiguous` fails on the old code and passes now. |
