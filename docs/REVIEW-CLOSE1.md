# Review CLOSE1: iteration 3 code changes

Independent review of the code changes since `iter/it2-m2-ui`, read from the committed diff
`git diff iter/it2-m2-ui..HEAD -- src ui/src` (HEAD `07bb1a5`). The uncommitted working-tree edits
(`src/state.rs`, `tests/review.rs`, `ui/tests/async_view.rs`) are not reviewed.

Method. Code read at HEAD. Probes were run in a scratch copy of HEAD (`git archive`), never in the
repository and never on the fixtures:
`C:\Users\ppotepa\AppData\Local\Temp\claude\s\643139544036\scratchpad\close1\`. The probes are
`tests/close1_git.rs` (batch reader), and `close1_probe` modules appended to `ui/src/control.rs`
and `ui/src/lib.rs`. They are not part of the repository.

Tags: **[run]** = reproduced by a probe in the scratch copy; **[read]** = reading only.

## Findings, most severe first

| ID | Kind | Where | Input | Observed (expected) | Tag |
|---|---|---|---|---|---|
| CL1-1 | bug | `ui/src/control.rs`, `write_shot`: `f.write_all(png).and_then(\|_\| f.sync_all()).map_err(...)?` | A temporary file left by an earlier run or a crash (`.later.png.tmp`). Or a write or sync error. | Observed: every later shot to that name fails with "cannot create the file", and the stale temporary is never removed. A write or sync error returns through `?` before `remove_file`, so the temporary is left behind too. Expected: the temporary name is removed on every path, or a unique name is used. | [run] (stale file); [read] (write-error leak, no disk-full volume was available) |
| CL1-2 | risk | `ui/src/control.rs`, `serve` and `handle_line` | A client that holds the token sends one valid request every idle period (default 30 s), up to `max_requests` (200). | Observed: the per-line deadline restarts for each line, so the connection stays open for about 200 × 30 s (about 100 min). Eight such clients use every slot, and the next client gets "busy". An unauthenticated client is closed after three failed lines (`auth_failures >= 3`), so this needs the token. Probe: five authenticated lines 200 ms apart, under a 300 ms idle timeout, were all served (requests 5). The slot count at default timings is from the constants, not run. Expected: a bound on the total lifetime of a connection, or a limit on slots per peer. | [run] at reduced timings; [read] at defaults |
| CL1-3 | risk | `ui/src/control.rs`, `accept_loop`, busy branch (thread closure) | Any local process opens connections beyond `max_connections`. No token is needed to be refused. | Observed: each refused connection gets its own thread for the polite close. The drain uses a 200 ms timeout per `read` call, not a deadline for the whole drain, and there is no limit on these threads. A peer that sends one byte every 150 ms holds its thread for up to about 3.6 h (64 KiB at 0.2 s per read). Expected: one deadline for the whole drain, and a cap on the number of busy threads. | [read] |
| CL1-4 | nit | `src/git.rs`, `parse_head` | A gitlink (submodule entry) whose commit is absent. git answers `<sha> submodule` with two fields and no content. | Observed: `Err("unexpected answer from git: ...")`. The batch stays in step (checked by the probe, which read on afterwards). Expected: a message such as "is a submodule, not a file". | [run] |
| CL1-5 | nit | `src/git.rs`, `Batch::read_blob` | Ambiguous answer. | Observed: reports "object X is missing". Expected: "is ambiguous". | [read] |
| CL1-6 | risk | `src/git.rs`, `parse_head` callers `read`, `read_blob`, `list` | A large blob or tree. | `vec![0; size]` allocates the whole object before reading it. This is pre-existing (the old code did the same). `size + 1` is unchecked: it overflows only at `usize::MAX`, which git cannot produce. Expected: a bound on the size the reader accepts, or streaming. | [read] |
| CL1-7 | nit | `ui/src/control.rs`, `write_shot` (FAT, exFAT, some network shares) | A target on a volume without hard links. | Observed: `hard_link` fails, so the error is "cannot place the file" and no screenshot is saved. The comment says this fails closed, which is correct. The limit is not in the user docs. | [read] |
| CL1-8 | nit | `ui/src/lib.rs`, `open_repo` / `install` | A failed open while a repository is open. | Observed: the old session stays and `open_error` is set. `open_error` is read only when there is no session, so the stale value does nothing. Expected: none, but the field's comment should say so. | [run] |
| CL1-9 | nit | `ui/src/lib.rs`, `refresh_head` (F5) | Startup open failed, the user fixes the folder, then presses F5. | Observed: F5 reports the error again and does not retry the open. Expected: either retry the last path, or document that F5 needs an open repository. | [run] |
| CL1-10 | nit | `src/command.rs`, `Select` format-character check | An identifier with bidi controls (U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069). | Observed: accepted, because only U+200B to U+200D, U+2060 and U+FEFF are refused. It then shows as absent (no record has that id), so no spoof of a real record. Expected: refuse all Cf format characters. | [read] |
| CL1-11 | nit | `src/git.rs`, `tree_entries` and `read` (symlinks) | A symlink named `C-0001.md` in `claims/`. | Observed: the mode is not checked, so the link target's text is read as a record. It is then most likely reported as a problem by the parser. Not run (Windows symlink creation was not tried). | [read] |

## What was checked and found correct

- **(a) parse_head and its four callers.** Checked by [run] (`tests/close1_git.rs`, scratch copy):
  a file named `a missing`, a file named `q ambiguous`, the request `q ambiguous missing`, a request
  for a missing name with a space (`data/a b.csv`), a path under a file, a tree read as a file
  (`data` answers "is a tree"), a gitlink to a commit the repository holds (answers "is a commit",
  batch stays in step), a gitlink to an absent commit (CL1-4), and `list` on the root and on `data`.
  After every answer the next request was read correctly. The shared reader (`Git::read`) drops
  the batch after any error (the `Err(_) => *slot = None` branch), so a parse error never leaves a
  desynchronised batch in use. Newlines and carriage returns in names are refused before writing.
  A request that ends in `ambiguous` and one that ends in `missing` are both matched on the last
  word, and git always echoes the request, so the two cannot be confused. Not triggered: a real
  `ambiguous` answer (no colliding short id was built).
- **(b) DeadlineRead.** The deadline is set once per line, at the top of the loop in `serve`, and
  `DeadlineRead::read` takes the time left on every call, so a line split across BufReader refills
  keeps one deadline. [run] probe `probe_b1`: a line that completes at about 300 ms under a 400 ms
  deadline is read; a line that completes at about 500 ms is closed. The polite-close drain works:
  [run] probe `probe_b3` sent 200 KiB, the server answered `too_large`, and the client read the
  full answer. The drain's deadline is absolute, so it cannot run past 200 ms in total. See CL1-2
  and CL1-3 for the slot and busy-path risks.
- **(c) write_shot with hard_link.** [run] `probe_c`: a new target is written and the temporary
  name is gone; an existing target is refused with "that file already exists" and the temporary
  name is removed; a target whose folder cannot be created is refused. The existing-name case is
  atomic (`hard_link` fails with AlreadyExists), so the earlier check-then-rename race is gone. A
  dangling symlink at the target is also refused, since `hard_link` checks the name. Problems:
  CL1-1 (temporary name not removed on every path), CL1-7 (FAT, exFAT, some shares).
- **(d) open_error.** [run] probe `probe_d`: set by a failed startup open; `try_run` and F5 both
  report the reason; cleared by a later good open (`install` clears it after the session is
  opened); F5 does not clear it and does not retry the open. Findings CL1-8 and CL1-9.
- **(e) U10 and the state version.** `UiState` has carried `version` since P0 (`12ab3bd`), and
  `to_value` is a plain serde of that struct (unchanged in `iter/it2-m2-ui`). Every window save and
  every `pulse replay` save writes the `ui` section through `to_value`, so a file written by the
  iteration-2 window always has `version`. The U10 refusal therefore cannot reject a real saved
  state. What it does change: a `ui` section without `version` used to load as version 1 (the
  struct has `#[serde(default)]`), and now it is refused. That is the intended behaviour of U10.
  The U11 to U13 changes (format characters, trimmed filter text, lower-cased status) were read
  only; they are CL1-10 and do not change saved state.

## Not run

- A write or sync failure in `write_shot` (CL1-1, the leak path). No disk-full or read-only volume
  was used, so only the stale-file case was run.
- FAT, exFAT and network-share behaviour of `hard_link` (CL1-7). No such volume was available.
- The busy-path thread growth and the trickle drain (CL1-3). Not measured, so the 3.6 h figure is
  arithmetic from the constants.
- Slot starvation at the default timings (CL1-2). The probe used 300 ms idle and 200 ms between
  lines; the default 30 s and 200 requests were not run.
- A real `ambiguous` answer from git, and a symlink in a record path (CL1-5, CL1-11).
- Bidi controls in identifiers (CL1-10).
- The full existing test suites in the scratch copy. Only the probes were run there. The repository
  itself was not built or tested by this review.
- The uncommitted working-tree edits (`src/state.rs`, `tests/review.rs`, `ui/tests/async_view.rs`).

## Lead status (21:05)

- CL1-1 fixed: a fresh temporary name per call, removed on every path (`cl1_1_a_stale_temporary_file_does_not_block_a_screenshot`).
- CL1-2 accepted as D38: a token holder is trusted as the user.
- CL1-3 fixed: busy connections are answered on at most 16 threads, each with one 200 ms drain deadline and a 1 s write timeout.
- CL1-4, CL1-5 fixed: a gitlink to an absent commit reads "is a submodule, not a file"; an ambiguous id says "ambiguous".
- CL1-6 fixed: objects over 256 MiB are skipped in chunks (the stream stays in step) and reported; non-blob answers are skipped without loading them.
- CL1-7 documented in CONTROL-CHANNEL.md (file systems without hard links).
- CL1-8: no change; `open_error` is read only when no repository is open, as its comment says.
- CL1-9, CL1-10: given to the Sonnet worker (F5 retries a failed open; all format characters refused).
- CL1-11 fixed: a symbolic link named like a record is the problem "is a symbolic link, not a file".
- Test for CL1-4, CL1-11 and the stream after skips: `close1_symlinks_and_gitlinks_are_named_and_the_reader_stays_in_step`.
- Also found by the lead while fixing CL1-3: `Control::shutdown` did not wait for the accept thread, so a closed window's port could still accept for a moment (test 44 failed once in five runs); fixed in 83291d0.

## Review of 83291d0 and the uncommitted `src/git.rs`

Scope: the committed diff `git show 83291d0` (the head-moved check in `ui/src/lib.rs` and
`ui/src/worker.rs`, the control changes in `ui/src/control.rs`) and the uncommitted `src/git.rs`
(CL1-4, 5, 6, 11). Checked on a scratch copy of 83291d0 with the working-tree `src/git.rs` and
`tests/review.rs` copied in, built with its own target directory. The repository was not changed.

| ID | Kind | Where | Input | Observed (expected) | Tag |
|---|---|---|---|---|---|
| C83-1 | risk | `ui/src/control.rs`, `Control::shutdown` (joins the accept thread) | The wake connection fails (`connect_timeout` returns an error after 500 ms, for example when the listen backlog is full) while the accept thread is still in `accept`. | Observed: `join()` has no timeout, so `shutdown` waits for ever. `on_exit` calls `shutdown`, so closing the window can hang. Expected: a bounded wait, for example polling `JoinHandle::is_finished` against a deadline, then giving up and logging it. | [read] |
| C83-2 | nit | `ui/src/control.rs`, busy branch of `accept_loop`, static `BUSY` (cap 16) | More than 16 connections over the limit at once. | Observed: the socket is dropped without the `busy` line, so the client sees a reset (the effect CL1-3 set out to avoid, now for the connections past 16), and nothing is logged. `BUSY` is one process-wide static. Expected: a log line for each dropped connection, and the cap stated in CONTROL-CHANNEL.md. | [read] |
| C83-3 | nit | `ui/src/control.rs`, `write_shot` (temporary name `.name.<pid>-<seq>-<nanos>.tmp`) | A crash between create and remove. | Observed: nothing removes the leftover file, so such files accumulate in the target folder. They no longer block a shot (CL1-1 fixed), but they stay. Expected: a sweep of `.<name>.*.tmp` at start or before a write. | [read] |
| C83-4 | nit | `ui/src/lib.rs`, doc comments above `check_head_when_due`, `draw`, `HEAD_CHECK` and `NARROW_WIDTH` | Read the code. | Observed: the doc "Draws one frame into `ui`" now sits above `check_head_when_due`, so `pub fn draw` has no doc. The doc "Below this window width ..." now sits above `HEAD_CHECK`, so `NARROW_WIDTH` has no doc. Expected: each doc above its own item. | [read] |
| C83-5 | nit | `src/git.rs`, `Batch::list` with `take` (uncommitted) | A tree bigger than `MAX_OBJECT` (256 MiB). | Observed: `take` skips the bytes and returns an error, so `list` returns no names for that directory. The stream stays in step. Expected: a message that names the directory and the limit, and a note in the library docs. A very large object also costs its full size in time, because it is streamed to be skipped. | [read] |

Checked and found correct:

- **Head-moved check (`lib.rs`, `worker.rs`).** `check_head` only submits a job and never calls git on
  the UI thread. A stale answer is dropped by the generation check: F5 cancels every kind, including
  `Head`. Nothing leaves `pending_head` set: F5 clears it, the worker-stopped path clears it, and no
  other `cancel` call covers `Head` (`cancel` is used for `Inspect` and `Retro` only). A pinned view
  shows no note. `ui/tests/head_moved.rs` (2 tests) passes [run].
- **Accept-thread join.** `shutdown` sets `stop` before the wake connection, so the accept loop returns
  on the wake connection and `join` completes. C83-1 is the one way it can wait for ever.
- **Busy timing.** The write timeout is 1 s and the drain deadline 200 ms, so a busy thread ends
  within about 1.2 s, as the comment says [read].
- **Uncommitted `src/git.rs`.** The `Submodule` answer is matched only as `[sha, "submodule"]`, so a
  request that echoes `missing` or `ambiguous` cannot match it. `skip` reads in 64 KiB chunks and keeps
  the stream in step. Every reader path that gets an object of the wrong kind now skips its bytes
  before it returns an error. The symbolic-link kind is read only by `record.rs:216` (`kind != "blob"`),
  which gives "is a symbolic link, not a file" [read].

Test results [run]:

- Workspace suite on 83291d0 with the working-tree `src/git.rs` and `tests/review.rs` in scratch:
  194 tests pass, 0 failed, 1 ignored in the committed suite (t42, a screenshot test that kittest cannot render).
- `close1_symlinks_and_gitlinks_are_named_and_the_reader_stays_in_step` passes.
- The named tests for the closed rows of `docs/OPEN-ITEMS.md` passed at 83291d0, including
  `cl1_1_...`, `k4_...`, `k11_...`, `k2_...`, `k10_...`, the `u10` to `u15` tests, `head_moved`,
  `it2_oct_tg_...`, `it5_dep_tg_...`, `ui1_u_tg_...`, and `polish2` tests 81, 147 and 168.

## Not run

- A `shutdown` whose wake connection fails (C83-1). Only the normal path ran.
- More than 16 busy connections at once (C83-2).
- Leftover temporary files after a crash (C83-3).
- An object over 256 MiB, and a tree over that size (C83-5). No such object was created.
- Test 44 under load. The "six runs pass since" claim in the commit message was not re-run here.
- The doc-comment placement (C83-4) was read from the diff, not from `cargo doc` output.

## Lead status of the second pass (21:13)

- C83-1 fixed: `shutdown` waits at most 2 s for the accept thread, then logs and leaves it behind; the window's exit can no longer hang.
- C83-2 fixed: a socket dropped past the busy cap is logged.
- C83-3 accepted: a crash between creating and removing a temporary file leaves one hidden `.tmp` file per crash; it blocks nothing now.
- C83-4 fixed: the doc comments are above their items again.
- C83-5: the error from `take` names the size and the limit; `list` passes it on.
- UI1-U9 closed in the core (`u9_an_empty_repository_says_it_has_no_commits`); IT2-N11 points at D27; IT2 N8 and N10 were fixes, not decisions, so they need no row in the decision register.
