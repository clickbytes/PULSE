# Code review IT5: records read by object id, and the dependant index

**Status: record** of 2026-12-15 · not updated

Review of commit `42bdd87` ("Read records by object id and walk dependants with an index"), against its parent `4376708`. Targets: `Git::tree_entries` and `Batch::read_blob` (`src/git.rs`), `record::load` (`src/record.rs`), `dependants` (`src/retro.rs`), and its use in `src/evidence.rs`. The stated aim: behaviour for valid repositories must equal the old loader.

## Scope and method

- Old binary: `4376708`, new binary: `42bdd87`. Both were built from `git archive` exports in the scratch directory, not in the repository (`git worktree` would have written metadata into the repository's `.git`). Target directories are separate.
- Real repositories: `origins/half-life-3` (`dfb5cec`), `origins/fate-of-carbon` (`c3cae0d`), `origins/recurrent-abiogenesis` (`4d63728`); each run with `--rev` pinned to these commits, so a moving HEAD cannot change the comparison.
- Synthetic fixtures (scratch, built with `git mktree` and `commit-tree` so that odd names and object kinds can be written): `names`, `claims-file`, `empty-claims`, `no-claims`, `sha256`, `big`, `unborn`, `cycle`, and `detached` (a copy of `names` with a detached HEAD).
- Tags: **[run]** = reproduced by running both binaries and diffing; **[read]** = by reading only.
- Severity: **bug** = wrong output, reproduced; **risk** = a divergence or silent case that needs a decision; **nit** = wording or small.

## 1. Equality with the old loader

### 1a. Real repositories (run)

| Repository | `scan` | `relations` |
|---|---|---|
| origins/half-life-3 | identical | identical |
| origins/fate-of-carbon | identical | identical |
| origins/recurrent-abiogenesis | identical | identical |

`pulse retro half-life-3 C-0012` and `C-0013`, with `--rev` at the pinned commit and at `HEAD~5`, and `pulse evidence` for both: all eight outputs identical.

### 1b. Synthetic repositories (run)

| Fixture | `scan` | `relations` | Note |
|---|---|---|---|
| names (tab, space, non-ASCII, non-UTF-8, `.MD`, symlink, gitlink, tree, valid) | differs in 2 messages (1c) | identical | valid records `C-0001`, `C-0010` read identically |
| claims-file (`claims` is a file) | identical | identical | |
| empty-claims | identical | identical | |
| no-claims | identical | identical | |
| sha256 (`--object-format=sha256`, 2 records) | identical | identical | 64-hex ids accepted by `read_blob` |
| big (30,333,857-byte record) | identical, 1 claim, no problems | identical | 0.21 s old, 0.21 s new |
| unborn HEAD | identical: `unknown revision HEAD`, exit 2 | identical, exit 2 | |
| detached HEAD (`update-ref --no-deref`) | identical (2 claims, 7 problems) | — | |
| cycle (`C-0001` ↔ `C-0002`, `blocked_by`, `needs`, a prose link) | `retro` and `evidence` identical for `C-0001`, `C-0002`, `C-0005` | | `affected` and `rests_on_it` lists identical, cycle terminates |

### 1c. The one difference (run)

`names` `scan`, two messages only:

- `claims/C-0008.md` (gitlink, mode 160000): old `unexpected answer from git: "1111… submodule\n"`, new `is a commit, not a file` (`src/record.rs:211-215`). The old text leaked a raw `cat-file` answer. The new text is correct; severity nit (intended improvement, but a change in output).
- `claims/C-0009.md` (a directory named like a record): old `<sha>:claims/C-0009.md is a tree, not a file`, new `is a tree, not a file`. The `rev:path` prefix is gone; `path` still carries the file. Severity nit (R2).

Everything else in `names` is identical, including: a name with a space (`C-0002 .md`) and a tab (`C-0003\t.md`) reported as not exactly `<ID>.md`; `C-0006.MD` reported; the non-UTF-8 name `\xffC-0005.md` reported as `file name is not valid UTF-8`; the symlink `C-0007.md` read as its target text and reported as `missing opening --- of front matter`; the subdirectory `C-0009.md/inside.md` not read as a record.

## 2. Findings

### R1 - a valid non-ASCII name that is not an id is still dropped silently (nit, pre-existing, run)

- Code: `src/record.rs:191-209` (the name check; a name whose stripped form is not an id, and that contains no U+FFFD and no `.MD`, is skipped without a problem).
- Input [run]: `claims/C-0004é.md` (UTF-8 `é` in the name).
- Observed, old and new: no problem; the name appears only in `ids_without_record`, as `C-0004`.
- Expected: a problem `file name is not exactly <ID>.md`, as for the space and tab names. Pre-existing (F12 class in IT1); not changed by this commit. Severity: nit.

### R2 - the tree message lost its `rev:path` context (nit, run)

- Code: `src/record.rs:211-215` (`format!("is a {kind}, not a file")`).
- Input [run]: `claims/C-0009.md` as a tree.
- Observed: `is a tree, not a file`. Expected: the same message as before, or the message with the path. Severity: nit.

### R3 - a malformed `ls-tree` line is dropped without a message (risk, read)

- Code: `src/git.rs:217-224` (`filter_map` returns `None` for any entry whose meta line or path cannot be split).
- Input: none found. Every line of `ls-tree -z` output has the form `mode kind id\tpath`, so valid git output cannot trigger it. A future change to the format, or a git build that prints something else, would drop a record with no problem.
- Expected: a malformed line becomes a `Problem`. Severity: risk (not reachable today).

### R4 - an `ls-tree` failure reads as an empty directory (risk, read; unchanged from the old `list`)

- Code: `src/git.rs:211-213` (`if !out.status.success() { return Ok(vec![]); }`).
- Input: none reproduced. A corrupt tree or a missing object makes the directory appear empty, and no problem is reported. The old `list` did the same (`src/git.rs:193`).
- Expected: an error or a problem for `claims/`. Severity: risk (pre-existing, carried over).

### R5 - `read_blob` accepts an empty object id (nit, read)

- Code: `src/git.rs:484` (`all()` over an empty string is true).
- Input: `Batch::read_blob("")`. Not reachable from `tree_entries`, which never yields an empty id. Expected: refused like a non-hex id. Severity: nit.

### R6 - a directory named like a record is not reported under the new id-based path (checked, no change)

- Code: `src/record.rs:211-215`.
- Observed [run]: `claims/C-0009.md/` is a problem (R2) and does not hide the other records. No finding beyond R2.

## 3. Checked and found correct

- [run] Names with tab, space, non-ASCII and non-UTF-8 bytes take the same path in both binaries (1b, 1c).
- [run] Symlink (mode 120000) named `C-0007.md`: read as its target text, reported as a bad front matter, as before.
- [run] Gitlink (mode 160000) named `C-0008.md`: reported as a problem, no crash; message changed (1c).
- [run] Empty `claims/` tree and missing `claims/`: no records, no problems, as before.
- [run] `claims` as a file: no records, identical output.
- [run] SHA-256 repository: 64-hex ids accepted; records read.
- [run] 30 MiB record: loads in 0.21 s with both binaries.
- [run] Unborn HEAD: both binaries exit 2 with `unknown revision HEAD`.
- [run] Detached HEAD: identical output.
- [run] `dependants` on a cycle: terminates; lists identical to the old breadth-first walk. The `mentions` edges are still excluded (`src/retro.rs:50-55`), and the depth numbers are unchanged.
- [read] `dependants` builds the index from the same edges in the same order as the old scan, so the order of entries within each depth is the same.

## 4. Test gaps

- No test that a gitlink or tree named `C-xxxx.md` gives a problem in `scan` (R2 wording).
- No test for a valid non-ASCII name (R1), or for an `ls-tree` failure (R4).
- No test that compares the new `dependants` with the old breadth-first walk on a graph with several paths to one record.

## 5. Status

- Review only: no file under `src/` or `tests/` was changed; nothing committed. This report is the only file added to the repository.
- Result: the commit keeps the old loader's output for every valid repository tested. The only output changes are two problem messages for a gitlink and a tree named like a record (R2 and 1c), both on invalid input.
- Not run: `cargo test` at `42bdd87`; the timing comparison beyond one run of each binary on the 30 MiB record.

### Lead's status, iteration 2 (2026-12-15)

- R1 fixed: a name with non-ASCII letters that ends in `.md` is a problem `file name is not exactly <ID>.md` (`src/record.rs`). Regression `it5_r1_a_non_ascii_name_is_reported_and_r4_a_failed_listing_is_an_error` in `tests/review.rs`.
- R2 kept: the problem's `path` carries the file, so the message does not repeat it.
- R3 fixed: an `ls-tree` line that does not parse is an error, not a dropped record (`Git::tree_entries`).
- R4 fixed: a failing `ls-tree` is an error; a path that does not exist still lists as empty (git exits 0 for it, checked). Same regression test.
- R5 was fixed in iteration 1 (`read_blob` refuses an empty id).
