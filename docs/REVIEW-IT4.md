# Code review IT4: fixes for the IT3 findings, and the new code

**Status: record** of 2026-12-15 · not updated

Fourth pass. It checks the fixes for `REVIEW-IT3.md` (S1 to S7 and S10) by running them, and reviews the new statement-edit classes in `since` and the new `Batch::check_line` and `Git::is_toplevel`.

## Scope and method

- Build: `cargo build --release --offline` of `047cda9` (`Classify claim statement edits in since and visit (RA15)`), exported with `git archive` into the scratch directory. The fix commit is `06a6fb2`. No file under `src/` or `tests/` was edited, and nothing was committed.
- Fixtures and probes: scratch directory only (`<scratch>/it3/t`, `<scratch>/it3/probe`). One fixture (`ws`) was built with the IT3 shapes; a stray clone I made in the repository root during IT3 was removed then.
- Tags: **[run]** = reproduced by running pulse or a probe; **[read]** = read only.
- Severity: **bug** = wrong output or broken contract, reproduced; **risk** = a case that needs a decision, or a divergence not reached by a normal input; **nit** = cosmetic or small.
- Not run: `cargo test` at `047cda9`; the colon path case (Windows git refuses to create a path with `:` in the index, so it could not be built here).

## 1. Re-run of the IT3 findings

| IT3 | Status | Observed at 047cda9 |
|---|---|---|
| S1 empty `.git` folder read as the enclosing repository | **fixed** | `empty-git-dir` is `not checked out`. The root HEAD is no longer reported. (Fixture `ws`; `src/workspace.rs:61-62`, `src/git.rs:319-324` `is_toplevel`.) |
| S2 duplicate id unblocks a waiting record | **fixed** | `Q-0003` (blocked by `C-0001`, which is `open` in `claims/` and `answered` in `decisions/`) is `ready: false`, `waiting_on: ["C-0001"]`. |
| S3 `status: Open` silently dropped | **fixed** | Records and registry claims with `Open` are listed as `open`. (`src/inbox.rs:56-57`, `src/inbox.rs:109`.) |
| S4 `needs` quoted or block list miscounted | **fixed** | `needs` = `[author]`, `[author, reviewer]` for the quoted and block forms. `needs_author` = 5, as expected for the fixture. (`src/inbox.rs:80-89`.) |
| S5 renamed record reported as withdrawn | **fixed** | Rename: `withdrawn: false`, `absent_at_now: true`, `support_added/removed: null`. A real withdrawal (`status: withdrawn`) still gives `withdrawn: true`. (`src/retro.rs:84-97`.) |
| S6 `--at` after `--now` accepted | **fixed** | Exit 2: `<c4> is not an ancestor of <c1>; a retrospective answer looks forward in history`. (`src/retro.rs:49-54`.) |
| S7 newline in a path desynchronises the reader | **fixed** | `Git::read("HEAD", "x\ny")` returns `NL-CONTENT` through the slow path. The registry no longer returns `x`'s bytes: the file `registry/x\n.toml` is listed under `unparsable_files` by `pulse registry`. (`src/git.rs:410` `check_line`, called from `read` at `src/git.rs:477`.) Residual: `pulse inbox` does not show unparsable files, so the claim in that file is silently absent from the inbox (see N5). |
| S10 `.gitmodules` path that leaves the workspace | **fixed** | `path = ../outside` is no longer a row. `dot..dot` (a legal name) is kept. (`src/git.rs:227-233`.) |

## 2. New code: statement edits in `since`

The class is computed from the statement at `from` and at `to` only (`src/since.rs:36-54`). The first tag is the first tag, by commit date, whose tree contains the claim file (`src/timeline.rs:24-30`). Results are from `pulse since <repo> <from> --rev <to>` and `pulse edits <repo>` on a fixture with a delete and re-add of `C-0010`, a revert, a side branch `feat` that adds `C-0011`, and a merge tagged `rel-2`.

| Window | since result | edits (per commit) | Verdict |
|---|---|---|---|
| C0 to C1 (tag `rel-1` at C1 = `to`) | `draft` | draft at C1 | ok |
| C1 to C3 (tag at `from`) | `post-release` | post-release at C3 | ok (tag exactly at `from`) |
| C0 to C3 (tag strictly inside) | `across first tag` | draft at C1 and post-release at C3 | **N2**, one class for two edits |
| C2 to C3 | `post-release` | post-release | ok |
| C3 to C5 (deleted in between, re-added with a new text) | `post-release` | no edit; `reintroduced_after_deletion` | **N1** |
| C5 to C7 (edited and reverted) | not listed | none | ok (the endpoints match) |
| S1 to C7 (not an ancestor) | `post-release`, `from_is_ancestor_of_to: false` | — | **N4** (risk) |
| C1 to M (merge tagged `rel-2`) | `post-release` | — | ok |
| C7 to M (claim added in window) | not listed | — | ok |
| S1 to X (edit after the merge tag `rel-2`) | `across first tag` for `C-0011` | post-release at X | **N3** |
| M to X (tag exactly at `from`, first tag is a merge) | `post-release` | post-release | ok |
| Y1 to Y2 (claim with no tag) | `unreleased` | `unreleased` | ok |
| X to M (reversed) | `post-release` | — | ok (see N4) |

### N1 - a deleted and re-added claim is an edit in `since`, not in `edits` (bug)

- Code: `src/since.rs:36-53` (a claim present at both ends with a different statement is listed; no lineage check). `src/timeline.rs:67-68` documents the rule the other command follows: "A claim that is added, deleted and added again is a new lineage, not an edit."
- Input [run]: `pulse since <repo> <C3> --rev <C5>`, where `C3` has the statement `three`, the file is deleted in `C4`, and `C5` re-adds it as `four`.
- Observed: `statement_edits: [{record: C-0010, class: post-release}]`. `pulse edits` on the same repository reports no edit at the re-add commit and lists `reintroduced_after_deletion`.
- Expected: the two commands agree. Either `since` treats the re-add as a new lineage (no edit), or it says so with a separate class. Severity: bug (same question, two answers in one tool).

### N2 - a window that contains one tag reports one class for several edits (risk)

- Code: `src/since.rs:44-53`. The class is per claim, from the endpoints.
- Input [run]: `pulse since <repo> <C0> --rev <C3>`, with a draft edit at C1 (before `rel-1`) and a post-release edit at C3.
- Observed: one entry, `across first tag`. `pulse edits` reports two entries, `draft` and `post-release`.
- Expected: either one entry per edit, or a documented rule that a window label is a summary. The comment at `since.rs:48-49` says the split is "before and after the release", which is only true for a single edit. Severity: risk.

### N3 - an edit that is wholly after the first tag gets `across first tag` (bug)

- Code: `src/since.rs:50` (`Some(t) if t.commit != b && is_ancestor(t, b)` gives `across`). Only the endpoint text is compared.
- Input [run]: `pulse since <repo> <S1> --rev <X>`. On the side branch `feat`, `C-0011` has `side-text`; the merge `M` (tag `rel-2`) brings it in; the only statement change is in `X` (`after-merge`), which is after `M`.
- Observed: `C-0011` = `across first tag`. `pulse edits` says `post-release` for commit `X`.
- Expected: `post-release`, as `edits` says. The endpoint model cannot place an edit, and the code assumes the change is across the tag whenever the tag lies inside the window. Severity: bug (medium): a record that is wholly after the release is labelled as if its release were in the middle of an edit.

### N4 - a window between two branches compares unrelated texts (risk)

- Code: `src/since.rs:10` (`linear` is computed and reported only as a flag); `src/since.rs:36-53` ignores it.
- Input [run]: `pulse since <repo> <S1> --rev <C7>`, with `S1` on `feat` (`C-0010` = `two`) and `C7` on `master` (`C-0010` = `four`).
- Observed: `statement_edits: post-release` for `C-0010`, with `from_is_ancestor_of_to: false`. The texts come from two lines that never had an order between them.
- Expected: either an explicit note that statement classes are only meaningful for linear windows, or the class is omitted when `linear` is false. Severity: risk.

### Checked and found correct (new code)

- [run] Edited and reverted inside the window (C5 to C7): not listed.
- [run] Tag exactly at `from`: `post-release` (C1 to C3, and M to X where the merge is the tag). Tag at `to`: `draft` (C0 to C1).
- [run] Unreleased claim (no tag contains the file): `unreleased`, same as `edits`.
- [run] First tag is a merge commit: window M to X gives `post-release`.
- [run] Claim added in the window (C7 to M, `C-0011`): not listed.

## 3. `Batch::check_line` and `Git::is_toplevel`

### Checked and found correct

- [run] Gitfile pointing to another repository (`sub-b`, `.git` = `gitdir: <other>/.git`): accepted; state `pinned`, HEAD from the other repository.
- [run] A linked worktree (`sub-c`, made with `git worktree add`): accepted; state `pinned`.
- [run] A gitfile pointing to a bare repository (`sub-e`): accepted; state `pinned`.
- [run] A folder with no `.git` but holding bare repository files (`bare-folder`, bare clone content copied in): `not checked out`.
- [run] A dotted path (`dot..dot`) is kept and reported.
- [run] S7 newline path: `Git::read` returns the file's own bytes (`NL-CONTENT`), and a later read is correct (probe `p1` on the new build).

### N5 - unparsable registry files are missing from `inbox` without a message (risk)

- Code: `src/inbox.rs:105-109` takes only `reg.claims`; `src/registry.rs` puts a file that fails to parse into `unparsable` (`registry.rs:43`, `registry.rs:48`), which `inbox` never shows.
- Input [run]: a registry with `registry/x<newline>.toml` (after S7). `pulse inbox <repo>` lists only `C-0100`. `pulse registry <repo>` shows `unparsable_files: ["registry/x\n.toml"]`.
- Expected: the inbox reports unparsable registry files as problems, like `scan` does for records. Severity: risk (silent omission, as in S3).

### N6 - a NUL byte in a path is not refused (bug, low)

- Code: `src/git.rs:410` (`check_line` tests only `\n` and `\r`). The fast path writes the NUL into the request and the C side stops reading the path at it.
- Input [run]: probe `p11`: `Git::read("HEAD", "a.txt\0junk")` returns `Ok(Some("AAA\n"))`, the bytes of `a.txt`. Later reads are correct.
- Reachability: not from the command line (argv and tree names cannot hold NUL), only from the library API. Expected: refused like a newline. Severity: bug, low.

### N7 - a gitfile pointing at the enclosing repository is accepted as a submodule (risk)

- Code: `src/workspace.rs:61-62` with `src/git.rs:319-324` `is_toplevel` (`rev-parse --show-prefix` is empty).
- Input [run]: `sub-d/.git` = `gitdir: ../.git`, the root's own git directory, with the folder inside the root worktree.
- Observed: `state: "ahead of pin"`, HEAD `5a5e77e`, which is the root repository's HEAD. `git -C sub-d rev-parse --show-toplevel` reports `sub-d`, so git itself treats it as its own top.
- Expected: either refused, as S1 was, or documented as "a folder that is a second view of the workspace". The same family as S1, reached by a gitfile instead of an empty directory. Severity: risk.

### N8 - `is_toplevel` accepts a bare repository used as the `.git` directory (nit, read)

- Code: `src/git.rs:319-324` `is_toplevel` (checks `--show-prefix` only; `--show-toplevel` would fail in a bare repository).
- Input [run]: `sub-a2/.git` is a bare clone. Accepted; state `pinned`. A bare `.git` is a repository, so the result is reasonable, but the doc comment says "the top of a repository", which a bare repository is not. Severity: nit.

### N9 - a `.gitmodules` path with `:` is dropped silently (risk, read only)

- Code: `src/git.rs:227-233` (`retain` removes any path containing `:`).
- Not run: Windows git refuses to put `a:b` in the index, so the case could not be built here. Read: a repository created on Linux with such a path would lose the row without a message. Filtering for Windows reserved characters belongs in a message, not a silent drop. Severity: risk.

## 4. Test gaps

- No test for a claim deleted and re-added in a `since` window (N1), or for a single window that contains two edits (N2).
- No test for an edit wholly after a merge tag in a window that starts before it (N3).
- No test for a NUL byte in a path (N6), or for an unparsable registry file in `inbox` (N5).
- No test for a gitfile pointing at the enclosing repository (N7).

## 5. Suggested fix order

1. N1 and N3: decide the lineage rule for `since` (the rule `edits` already uses) and compute the class from the commit that made the edit, not from the endpoints. This also resolves N2.
2. N4: report statement classes only for linear windows, or say so in the output.
3. N6: refuse NUL in `check_line`. N5: list unparsable registry files in `inbox`.
4. N7: refuse a gitfile that resolves to the enclosing repository's git directory.
5. N8, N9: documentation and messages.

## 6. Status

- Review only: no file under `src/` or `tests/` was changed; the only file added to the repository is this report. Scratch fixtures and probes are in the scratch directory.
- Fixed: S1, S2, S3, S4, S5, S6, S7 (with residual N5), S10.

## Status of the findings (lead)

Fixed with a regression test: **N5** (`inbox` lists `unreadable_registry_files` and counts malformed claims), **N6** (the batch reader also refuses NUL). S1–S7 and S10 were confirmed fixed by this round.

Decided, not changed (stated limits of `since`, which compares the two ends of a window and does not walk commits):
- **N1** (deleted and re-added claim counts as an edit in `since`): `pulse edits` is the authority and reports re-use separately. `since` is a summary of a window.
- **N2, N3, N4** (one class per claim per window; an edit after a tag inside the window reads `across first tag`; windows between two branches compare unrelated texts): `across first tag` means "the window contains the first tag, so the end-to-end difference cannot be placed before or after it". Use `edits` for the exact class. `from_is_ancestor_of_to` already flags cross-branch windows.
- **N7, N8** (a gitfile pointing at the enclosing repository, a bare directory as `.git`): needs a hostile or hand-made workspace; recorded as a risk for the GUI stage, where folders come from user choice.
- **N9** (colon paths in `.gitmodules` are dropped silently): intended, such a path leaves the workspace on Windows; a report line is a later improvement.
