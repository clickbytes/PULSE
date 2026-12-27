# Code review IT3: shared reader, inbox, retrospective answer, workspace diverged rows

**Status: record** of 2026-12-15 · not updated

Third pass. It targets the code added since `REVIEW-IT2.md`: the shared `cat-file --batch` reader and `Batch::list` in `src/git.rs`, the `changes_of` cache, `src/inbox.rs`, `src/retro.rs`, and the diverged rows of `src/workspace.rs`.

## Scope and method

- Reviewed commit: `404e1fb` for the committed code. Its `src/` was exported with `git archive` to the scratch directory and built there with `cargo build --release --offline` (separate target directory, no file under `src/` or `tests/` touched).
- HEAD moved while the review ran: `040ea5f` (docs and usage text), then `4adcd1c` (adds registry claims to `inbox`, RA14, opt-in). I re-ran the registry and inbox cases against `4adcd1c` (scratch build). A working-tree edit to `src/inbox.rs` by another session was present at 15:00 and is not reviewed here.
- Fixtures: git repositories built under `<scratch>/it3/t/`, never inside `<lab>`. Windows cannot hold file names with a newline or a colon, so those names were added with `git update-index` (with `core.protectNTFS=false`), not as files.
- Library probes: a scratch crate (`<scratch>/it3/probe`) depends on the scratch copy of `404e1fb` and calls `Git`, `Batch`, `changes_of`, `tags` directly. It does not link to `src/`.
- Workspace comparison: `pulse workspace <lab> --no-status` against `tools/oracle_workspace.py` at <lab> HEAD `2da1fce`, with the split counts compared in a scratch script.
- Tags: **[run]** = reproduced by running (pulse, git, or a probe); **[read]** = by reading the code only.
- Severity: **bug** = wrong output or broken contract, reproduced; **risk** = a case that needs a decision, or a divergence that is not yet reached by a normal input; **nit** = cosmetic or small.

## 1. Findings

### S1 - workspace reads the enclosing repository when a submodule folder has an empty `.git` directory (bug)

- Code: `src/workspace.rs:61-62` (`dir.join(".git").exists()` then `Git::open(&dir)`); the guard comment is at `workspace.rs:59-60`; `src/git.rs:69-78` (`Git::open` runs `git rev-parse --git-dir`, which walks up when `.git` is not a repository).
- Input: a root repository (`ws`) with a gitlink `empty-git-dir` pinned to a commit that is not in `ws`. The folder `ws/empty-git-dir/.git/` is an empty directory.
  ```
  git init ws && (in ws: commit a README, add gitlink empty-git-dir, .gitmodules entry for it)
  mkdir -p ws/empty-git-dir/.git
  pulse workspace ws --no-status
  ```
- Observed [run]: row `{"path":"empty-git-dir","state":"pin not available locally","head":"bd28fec", ...}`. `git -C ws/empty-git-dir rev-parse HEAD` returns `bd28fec`, the root's own HEAD. `git -C ws/empty-git-dir rev-parse --show-toplevel` returns `ws`. The folder is read as the workspace.
- Expected: `not checked out`, as the comment on `workspace.rs:59-60` promises. The existing test `f2` covers only a folder with no `.git` at all.
- Likely effect: with a pin that happens to exist in the enclosing repository, the row would report a state computed from the wrong repository. Not reproduced, since the fixture pin was absent.
- Severity: bug (wrong repository reported, silently). Fix: accept the folder only when `rev-parse --show-toplevel` equals the folder (or use `--git-dir` with a check that it is inside the folder).
- The oracle (`tools/oracle_workspace.py`) has the same blind spot; see S11.

### S2 - inbox resolves blockers by id with last-one-wins, so a duplicate id can unblock a waiting record (bug)

- Code: `src/inbox.rs:34-38` (`status` map built with `collect()`; for a repeated id the later record in `KINDS` order replaces the earlier one); `src/inbox.rs:55-63` (a blocker is settled when that map says so).
- Input [run]: `claims/C-0001.md` with `status: open`; `decisions/C-0001.md` with `status: answered`, same id; `questions/Q-0003.md` with `blocked_by: C-0001`.
  ```
  pulse inbox <repo>
  ```
- Observed: `Q-0003 questions open ready True waiting []`. The claim `C-0001` is still open, so Q-0003 should wait.
- Also [run]: `pulse scan <repo>` reports `problems: []` for the same repository. Duplicate ids across folders are not reported anywhere.
- Expected: either the blocker is not settled while any record with that id is unsettled, or the duplicate is reported as a problem. Severity: bug.

### S3 - a status that is not lower case drops the record from the inbox, silently (bug)

- Code: `src/inbox.rs:9` (`ATTENTION = ["open", "proposed"]`), `src/inbox.rs:51` (`r.status().filter(|s| ATTENTION.contains(s))`); the same exact match for registry claims at `4adcd1c` (`src/inbox.rs` the `ATTENTION.contains(&c.status.as_str())` filter). `src/record.rs:26` returns the raw front-matter value.
- Input [run]: `claims/C-0002.md` with `status: Open`, and in a registry file `status = "Open"` (new HEAD, `4adcd1c`).
- Observed: neither record appears; `counts` has no entry for them, and no problem is reported.
- Expected: the item is listed (normalise case), or it is reported as a problem. Severity: bug (a work item disappears without a trace).

### S4 - `needs` is read as raw text: quoted items keep their quotes, a block list stays one string (bug)

- Code: `src/inbox.rs:65-69` (value trimmed and `trim_matches('"')` on the whole value only); `src/inbox.rs:73-82` (brackets stripped, then split on `,`); `src/record.rs:97-99` (a block list is joined with `\n`).
- Input [run]: three records with `needs:` written as `needs: ["author", "reviewer"]`, as `needs:` followed by `  - author` / `  - reviewer`, and as `needs: [author]`.
- Observed: `needs` = `['"author"', '"reviewer"']`, then `['- author\n- reviewer']`, then `['author']`. `needs_author` counts only the third one.
- Expected: `author` in all three cases. Severity: bug (the `needs_author` count, which the inbox reports, is wrong for two of three spellings).

### S5 - a renamed record file is reported as withdrawn and as having lost its support (bug)

- Code: `src/retro.rs:77-80` (`withdrawn` is true when the record was present at `at` and is absent at `now`); `src/retro.rs:29-47` (`view` computes support by id, so a renamed record loses all its edges).
- Input [run]: commits `c1` (`claims/C-0010.md`, `evidence: [Q-0001]`), then `c4` where `C-0010.md` is renamed to `claims/C-0011.md` (id changed to `C-0011`).
  ```
  pulse retro <repo> C-0010 --rev <c1> --now <c4>
  ```
- Observed: `"withdrawn": true`, `"support_removed": ["Q-0001"]`, `"status_changed": true`, `current.present = false`. No record was withdrawn; the id moved.
- Expected: the answer says the id is no longer present (for example `"removed_or_renamed"`), not `withdrawn`, and does not claim support was removed without evidence. Severity: bug.

### S6 - `--at` later than `--now` is accepted and the corrections run backwards (risk)

- Code: `src/retro.rs:48-52` (no order check between `at` and `now`).
- Input [run]: `pulse retro <repo> C-0010 --rev <c4> --now <c1>`.
- Observed: no error; `support_added: ["Q-0001"]`, `withdrawn: false`, `statement_changed: true`. The corrections describe the reverse of a correction.
- Expected: an error, or the answer labelled as reversed. Severity: risk (a normal user typo gives a plausible-looking answer).

### S7 - a newline in a path desynchronises the `cat-file --batch` protocol and returns another file's bytes (bug)

- Code: `src/git.rs:449-451` (`Batch::read` writes `"{rev}:{path}"` as one line; `path` is not checked for `\n`); `src/git.rs:135-157` (`Git::read` sends every read through this path first).
- Input [run] on `404e1fb` and on `4adcd1c`: a tree with a file `x` (content `XX`) and a file named `x<newline>y` (content `NL-CONTENT`). `Git::read("HEAD", "x\ny")` returns `Ok(Some("XX\n"))`. The request sent `x` and `y` as two lines, so the answer to `y` is left unread in the pipe. Later reads still came back correct, because the reader was dropped and restarted by the fallback path; this is inferred from the protocol, not traced.
- Input [run] on `4adcd1c` with the registry: `registry/x` (claim `T-0011`) and `registry/x<newline>.toml` (claim `T-0012`). `pulse inbox` reports `T-0011` with `file: "registry/x\n.toml"`. `T-0012` is lost, and the wrong claim is attributed to the wrong file.
- Expected: `NL-CONTENT` for `x\ny`, and `T-0012` for the registry. Reachability: record files need an id name, so the record reader is safe; the registry reader and `pins`/`inputs` (paths from the user or from `.toml` names) are reachable.
- Fix: read such paths through the argv-based slow path (`cat-file blob <rev>:<path>` accepts a newline in an argument), or refuse them. Severity: bug (silent wrong content), low likelihood.

### S8 - a live Git value keeps its repository folder locked on Windows (risk)

- Code: `src/git.rs:366-374` (`cat-file --batch` started with `-C <dir>`; the git process runs inside the folder until the `Batch` is dropped, `src/git.rs:487-492`).
- Input [run]: `Git::open(dir)`, one `read`, then `std::fs::remove_dir_all(dir)` while the `Git` value is alive.
- Observed: `The process cannot access the file because it is being used by another process. (os error 32)`. After dropping the `Git` value the same removal succeeds.
- Impact: a library caller or a test that removes its repository before dropping the `Git` value fails on Windows; `tempfile` then leaves the folder behind without an error. The CLI is not affected because the process exits first.
- Fix: drop the reader after each operation, or document that `Git` must be dropped before its folder is removed. Severity: risk.

### S9 - the `changes_of` cache is keyed correctly, but it outlives `git replace` and object pruning inside one process (risk)

- Code: `src/git.rs:267-294`. The key is (resolved commit, path), so a moved branch is safe. The cache is never invalidated, so it does not see `refs/replace/*` or a pruned object.
- Input [run]: `changes_of("HEAD", p)` = 2 entries; then `git replace <HEAD> <HEAD~1>`; the same process again returns 2, a fresh process returns 1 (`P10`). After `gc --prune=now`, `changes_of(<old sha>)` still returns the cached answer while `read(<old sha>, …)` errors.
- Severity: risk. The CLI is short-lived, so only library users with long-lived `Git` values see it.

### S10 - a `.gitmodules` path that leaves the workspace is read from outside it (nit)

- Code: `src/workspace.rs:58` (`root_dir.join(path)`, no check that the result stays inside `root_dir`).
- Input [run]: `.gitmodules` at the root with `path = ../outside`, where `../outside` is another repository.
- Observed: row `state: "no pin recorded"`, `head` = the HEAD of `../outside` (`25cfc87`, checked against the repository directly).
- Expected: a row that says the path is invalid. Severity: nit (read-only, local data only).

### S11 - my own oracle (`tools/oracle_workspace.py`) shares S1 and stops on a broken `.git` file (nit, scope note)

- Not changed here (scope: review files only). Two gaps in the oracle that `docs/WORKSPACE-ORACLE.md` does not mention:
  1. It checks only that `<path>/.git` exists and then runs `git -C <path> rev-parse HEAD`. For an empty `.git` directory this gives the enclosing repository's HEAD (same as S1).
  2. For a `.git` file that points nowhere (`gitdir: ../nowhere`) its `rev-parse` fails, and the whole run stops with an error instead of classifying the row `not checked out`. Pulse classifies it correctly [run].
- The conclusion in `WORKSPACE-ORACLE.md` (5 rows differ only in `commits_between`) still holds for the real <lab> workspace, where no submodule folder has these shapes. Fix: check `rev-parse --show-toplevel` against the folder, and catch `rev-parse` failure as `not checked out`.

### S12 - `retro` reads the same snapshot more than once (nit)

- Code: `src/retro.rs:49-52` (`view(at)`, `view(now)` each load a snapshot; `now` is loaded a third time at line 52).
- Observed: no output difference. Cost: three full loads per call. Severity: nit.

### S13 - diverged-row counts swallow git errors (nit, read only)

- Code: `src/workspace.rs:37-51` (`count(...).unwrap_or(0)`, `is_ancestor(...).unwrap_or(false)`). An error in `rev-list` gives `commits_only_in_head: 0`, and an error in `merge-base` gives `diverged from pin`.
- Not reproduced (no git failure occurred). Severity: nit; it is the same silent-zero pattern as IT2 N10.

## 2. Checked and found correct

- [run] `Batch::list` on SHA-256 repositories returns `Ok(None)` for trees of 3, 17, 40 and 90 entries and for 400 generated registry trees (sizes 1 to 12). `Git::list` then supplies the names. The 20-byte parse fails closed on these inputs; this is not a proof, because a misparse could in principle give a `Some` with wrong names.
- [run] `Batch::list` on SHA-1 returns the same names as `Git::list` for `a.toml`, `sp ace.toml`, `zzé.toml`, `b.toml`.
- [run] Paths beginning with `:` and `-` are read correctly. A gitlink read returns `Err("sub at HEAD is not a file")`, which matches the contract on `git.rs:133-134`.
- [run] Options given as revisions (`--all`, `--output=…`) are rejected by `commit()` in `retro` and in `changes_of` (`unknown revision`), and no file is written.
- [run] Amend: `changes_of("HEAD")` after `commit --amend` answers for the new commit (new key). A live reader reads the old commit before pruning. After `reflog expire` and `gc --prune=now`, reading the old commit errors (`not a tree object`) and reading HEAD works.
- [run] Eight threads sharing clones of one `Git` value made 1600 correct reads. A 64 MiB blob was read correctly in 111 ms. The reader is restarted after an error (no leaked state).
- [run] `tags()`: a nested annotated tag (`v1-of-tag` on `v1`) is listed; a tag on a tree is left out.
- [run] Workspace diverged rows (`commits_only_in_head` / `commits_only_in_pin`) match the oracle for all five diverged submodules of <lab>: `astrophysics/quasars` 1/3, `origins/fate-of-carbon` 2/20, `origins/recurrent-abiogenesis-supplement` 8/9, `physics/dessert` 21/2, `physics/mass-confusion` 51/9. The ahead and behind rows give `null` in the new fields, as intended. The oracle and pulse agree on the other fields of all 47 rows.
- [run] Workspace: a `.git` file that points nowhere gives `not checked out`. A pin missing from a checked-out repository gives `pin not available locally`.
- [run] Inbox: `blocked_by` a missing record gives `waiting_on` with that id and `ready: false`. `needs: [author]` and `needs: author` both count.
- [run] Retro: an id absent at both revisions gives `present: false`, no error, no corrections. An id absent at `now` (after rename) gives `current.present: false`.
- [run] Retro and changes_of reject option-like revisions without writing files.
- [read] Symlink in a registry or record folder: `Git::read` returns the link target text, which then fails TOML parsing and is reported as unparsable. Not run.

## 3. Test gaps

- No test for a `.git` directory that is empty inside a submodule folder (S1).
- No test for a duplicate id across folders in `inbox` or `scan` (S2).
- No test for a capitalised or list-form `status`, or for `needs` as a block list or with quotes (S3, S4).
- No test for a renamed record file in `retro` (S5), or for `at` after `now` (S6).
- No test for a newline in a repository path through `Git::read` or the registry (S7).
- No test that drops a `Git` value before removing its folder on Windows (S8).

## 4. Suggested fix order

1. S7: send paths with `\n` through the argv path (one-line change in `Git::read`), with a test.
2. S1: check `--show-toplevel` in `workspace::row` before reading a folder, with a test for an empty `.git` directory. Fix the same check in `tools/oracle_workspace.py` (S11).
3. S5: describe a missing id as "not present at now" and keep `withdrawn` for the status alone; no support-removed claim for a missing record.
4. S3 and S4: normalise `status` to lower case in one place (inbox and registry), and parse `needs` as a list (strip quotes, accept block lists).
5. S2: report duplicate ids in `scan` and make `inbox` treat a blocker as unsettled while any record with that id is unsettled.
6. S6, S8, S9, S10, S12, S13: decide, then document or fix.

## 5. Status

- Review only: no file under `src/` or `tests/` was changed. Scratch fixtures and probes are under the scratch directory. This report is the only file added to the repository.
- Not run in this pass: the test suite at `404e1fb` or `4adcd1c`; the `affected` breadth-first walk in `retro` (read only); `formats.rs`.

## Status of the findings (lead)

Fixed, each with a regression test in `tests/review.rs`: **S1** (a folder is read only when it is itself the top of a repository), **S2** (a blocker is settled only if every record with that id is settled), **S3** (status compared case-insensitively, registry claims too), **S4** (`needs` accepts bracket, quoted and block-list spellings), **S5** (`withdrawn` only from a status; an absent record is reported as `absent_at_now`, support changes are `null` then), **S6** (`retro` refuses `--rev` later than `--now`), **S7** (the batch reader refuses names with a line break and the caller takes the slow path), **S10** (paths that leave the workspace are ignored).

Decided, not changed:

- **S8** (a live `Git` keeps its folder locked on Windows): the reader process lives until the `Git` value is dropped. Callers that delete a repository must drop it first; the tests do. Documented here rather than adding a close method nobody needs yet.
- **S9** (cache outlives `git replace` or pruning in one process): a `pulse` command is short-lived and reads a fixed commit; the cache is per `Git` value. Not a problem for the CLI, to be revisited if a long-running GUI process shares one `Git`.
- **S11**: the workspace oracle shares the blind spot of S1 and stops on a dangling `.git` file; it is a manual tool and its limit is noted in `docs/WORKSPACE-ORACLE.md`.
- **S12, S13** (nits): `retro` reads one snapshot twice, and divergence counts swallow git errors; neither changes a result on valid repositories.
