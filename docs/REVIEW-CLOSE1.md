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
