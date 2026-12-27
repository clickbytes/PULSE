# Code review IT1: the Rust package (src/, tests/)

**Status: record** of 2026-12-15 · not updated

Reviewer: independent pass over the Rust core, read-only with respect to `src/` and `tests/`.

## Scope and method

- Snapshot: HEAD `ec46e25` plus uncommitted edits to `src/lib.rs`, `src/main.rs`, `src/relations.rs`, and the untracked `src/workspace.rs`. The source hashes were recorded before the review and the snapshot was copied and built unchanged. Another session changed `src/workspace.rs` after the snapshot; the findings were checked against the snapshot version.
- Read: every module under `src/` and every test under `tests/`.
- Run: a debug `pulse` binary built from that snapshot (`cargo build --offline`). Each case below ran against throwaway git repositories created under the scratch directory, never inside `<lab>`.
- Tags: **[run]** = reproduced by running the binary; **[read]** = reading only, not run.
- Severity: **bug** = wrong output, panic or a broken contract, reproduced; **risk** = divergence or latent failure that needs a decision or an unusual input; **nit** = small or cosmetic.

## Findings verified by running

| ID | Sev | Where | Trigger | Observed |
|---|---|---|---|---|
| F1 | bug | `src/state.rs:63` (`map`) | A `--state` file containing `{}`, `{"version":1}` or `[]`, used with `capture` or `visit --advance` | Panic (`state section` / serde_json index panic), exit 101. A read-only `visit` on `{}` works. Expected: an error message. |
| F2 | bug | `src/workspace.rs:63-65` (line numbers of the snapshot; the file was changed by another session after the snapshot, now at 64-65, same logic) | A submodule path that exists as an empty folder (checked out but not initialised) inside a workspace repository | `Git::open` runs `rev-parse --git-dir`, which walks up to the workspace. Row reports `ahead of pin`, `head` = the workspace HEAD, `commits_between: 1`, formats of the workspace. Expected: `not checked out`. |
| F3 | bug | `src/rules.rs:332` | `exp-v1` manifest with `grid.step = 0` | Panic `attempt to add with overflow` (debug build; release wraps). Parse accepts step 0 without check. |
| F4 | bug | `src/rules.rs:328-339` | `budget-v1` manifest with a `grid`, CSV without an `s` column, valid rows | Error `samples do not cover the declared grid exactly once`. The index is filled only for `Rule::Exp` (line 328), but the coverage check runs for every rule. |
| F5 | bug | `src/rules.rs:54` | `exp-v1` row with `s = 800`, `observed = 1` | Value `-100.0` reported, no error. `exp(800)` is infinite, so `observed / exp(s)` is 0. Any `s` above about 709 does this. |
| F6 | risk | `src/rules.rs:310-311` | Grid start 0, step 0.5, end 1.3 (end not on the grid); sample `s = 1.5` is beyond `end` | Accepted: `round(1.3/0.5) = 3` gives 4 declared points including 1.5. Decide whether `end` is inclusive; if it must lie on the grid, reject it. |
| F7 | bug | `src/pins.rs:22` | Provenance file where a `}` appears before the first `{`, e.g. `x} y {` | Panic `byte range starts at 5 but ends at 2`. Needs `a <= b` checked before slicing. |
| F8 | bug (history) | `src/git.rs:159` (`log_commits`), `src/registry.rs:81`, `src/timeline.rs:137` | Branch `side` changes `claims/C-0001.md` from assumed to reported; `main` makes an unrelated commit; `git merge -s ours side` | `git log -- path` (default simplification) lists only the first commit. The merge is TREESAME to its first parent, so the walk never visits `side`. `pulse claim` status history shows only `assumed`; `git log --all -- path` lists the side commit. The Python oracles RA04 and RA10 use the same default `git log`, so their agreement does not rule this out. |
| F9 | bug | `src/state.rs:29` (`repo_id`) | (a) `git clone --depth 1` then `git fetch --unshallow`; (b) an unrelated history merged in whose root sorts first | `reopen` returns `this selection belongs to a different repository`. `visit --advance` cursor is lost (next visit reports `first_visit`). Both (a) and (b) reproduced. Identity is the lexicographically first root of HEAD, which is not stable. |
| F10 | bug | `src/record.rs:149, 162`; `src/git.rs:121-123` | A record file or `IDS.txt` that is not valid UTF-8 at the revision | `scan` (and `relations`, `formats`, `since`, `edits`, which load records) fails for the whole repository with exit 2. `record.rs:2` says a malformed record is reported, never skipped. |
| F11 | bug | `src/registry.rs:25`; `src/git.rs:282-286` | (a) `registry/x.toml` not valid UTF-8; (b) a directory named `x.toml` inside `registry/` | `registry` and `formats` fail for the whole repository (`is not valid UTF-8` / `is a tree, not a file`). The brief says a file that fails to parse is skipped and counted in `unparsable_files`. `tests/synthetic.rs:256` covers TOML syntax errors only. |
| F12 | bug | `src/record.rs:158` | Files `claims/c-0001.md`, `claims/C-0001.MD`, `claims/C-0001 .md`, or a non-UTF-8 name (git quotes it) | Silently skipped: no problem entry, not counted. A record with a non-UTF-8 name is flagged only through `ids_without_record` if `IDS.txt` lists it. Contradicts `record.rs:2`. |
| F13 | bug | `src/git.rs:147-150` (`tags`) | A tag pointing at a blob (`git tag blobtag <blob>`) | `since`, `claim`, `edits`, `pins` fail with `expected commit type`, exit 2. `workspace.rs:82` silently uses `unwrap_or_default` (no tags) instead, so the two commands disagree. |
| F14 | risk | `src/registry.rs:36` (closure `s`) | `status = 1` (integer), or a claim with no `id` | Silently `""`: `status_counts` gets `{"": 1}`; no unparsable entry, no error. |
| F15 | risk | `src/relations.rs:23-36` (`ids_in`, used at line 64) | Declared field `sources: [C-00121]` | Edge `C-0001 sources C-0012` (the 7-digit token is not an identifier). `prose_ids` (lines 100-104) enforces the boundaries and rejects it. The RA09 brief regex `[A-Z]-\d{4}` has no lookaround, so the Python oracle agrees with Rust; RA11 uses lookarounds. Spec decision needed. |
| F16 | risk | `src/relations.rs:45-52` (`link_targets`) | Link with a title: a Markdown link to a record whose target is followed by a quoted title | No mention edge. The Python oracle takes the first whitespace token and counts it, so Rust and oracle disagree. |
| F17 | risk | `src/inputs.rs:22-23` | Upper-case SHA-256 in `inputs.tsv` for a file that matches | `verified: false`, `verified_count: 0`. The Python RA08 lowercases the digest. |
| F18 | nit | `src/record.rs:76`; `src/rules.rs:204` | UTF-8 byte-order mark at the start of a record or CSV | Record: `missing opening --- of front matter` (reported, but the cause is not named). CSV: `CSV has no key column` (loud). Strip a leading U+FEFF in both. |

Checked, no defect found by running: CRLF records and CSV (unit test and run), paths with spaces and non-ASCII (`scan`, `inputs`), detached HEAD (`scan`), empty repository (clean error `unknown revision HEAD`), a second capture over an existing state file (`Windows` rename-over-existing works, no `.tmp` left), annotated tag present with no error (weak evidence: the tag was not ahead of the compared commit).

## Findings from reading only

| ID | Sev | Where | Note |
|---|---|---|---|
| R1 | risk | `src/git.rs:114-116` | `Git::read` maps every git failure to `None`, so a real error (corrupt object store, bad revision) reads as "absent". Affects `claim` `present_at_revision` and `reopen` "record absent". |
| R2 | nit | `src/git.rs:264-288` (`Batch::read`) | A missing path containing a space: `cat-file --batch` echoes `rev:a b missing`, which splits into three fields and hits `unexpected answer`. A newline in a path breaks the protocol (`writeln!`). Not reachable from the current CLI, which reads only listed paths. |
| R3 | risk | `src/timeline.rs:23-24` vs `src/git.rs:153` | `first_tag` documents "earliest-created tag", but tags are sorted by the commit time of the tagged commit. A tag placed later on an old commit sorts first and changes the draft / post-release classification (`timeline.rs:69-73`). |
| R4 | risk | `src/registry.rs:86-107` | A file that fails to parse in an intermediate commit drops its claims from `prev`, so a status change across that commit is never reported (the Python oracle does the same). Duplicate IDs across files: `BTreeMap` collect keeps the last one silently (line 90); the Python oracle raises. |
| R5 | nit | `src/workspace.rs:10-19` | `.gitmodules` is read from the working copy (`config -f .gitmodules`), while the pins come from HEAD (line 28). Errors are swallowed by `unwrap_or_default`. |
| R6 | nit | `src/since.rs:13-14`; `src/since.rs:7` | `is_ancestor` errors become `false`. `since` does not check that `from` is an ancestor of `to`, unlike `visit` (`state.rs:168`), so diverged histories are compared silently. |
| R7 | nit | `src/rules.rs:153, 158`; `src/rules.rs:17, 311` | Revisions are truncated with `as i64` (1.9 becomes 1). `GRID_TOLERANCE` is an absolute 1e-9 in units of `s`, not scale-aware. |
| R8 | nit | `src/state.rs:56-58` | `path.with_extension("tmp")` can overwrite a user file of the same stem; no `fsync` before the rename, so a power loss can lose the update. |
| R9 | nit | `src/state.rs:142, 148` | `compare`: lossy UTF-8 decode, and `record::parse(...).ok()` turns a parse failure into `null` status and statement with no problem entry. |
| R10 | nit | `src/registry.rs:32-34` | A single `[claim]` table (not `[[claim]]`) is skipped silently; no unparsable entry. |
| R11 | nit | `src/timeline.rs:24-31`, `src/git.rs:145-151` | One `git` process per tag and per claim (`first_tag`, `tags`). Performance only. |

## Test gaps

None of the current tests exercise: non-UTF-8 content or names (F10-F12), a tree named like a registry file (F11), a BOM (F18), corrupt state files (F1), an empty submodule folder (F2), an unrelated history or shallow clone (F9), a merge that hides an edit (F8), a grid step of 0 or a budget rule with a grid (F3, F4), or a provenance file with `}` before `{` (F7).

## Notes on the oracle

- The Python oracles (RA04, RA10 and the new RA09/RA11) share the default `git log` simplification with the Rust code (F8). Their agreement with Rust does not test that behaviour.
- The three real-data divergences (F15, F16, F17) do not occur in the pinned bundles: no glued identifiers in declared fields, no link titles in record bodies, no upper-case digests in `data/inputs.tsv` (PS and HL3 checked).

## Suggested order of fixes

1. Panics: F1, F3, F7 (cheap, local validation).
2. Wrong output: F2 (verify the toplevel is the submodule), F4, F5, F13.
3. Contract violations: F10, F11, F12 (report instead of abort or skip).
4. Decisions: F8 (history walk flags), F9 (repository identity), F6 and F15 (grid and identifier semantics).


## Status of the findings (lead, same iteration)

All 18 verified findings and the read-only ones that changed behaviour are fixed; each has a
regression test in `tests/review.rs` that reproduces the reviewer's input (F1-F18, R6, R7).
Decisions taken for the open items:

- **F8 history walk.** History is no longer simplified and a commit is compared with its own
  parents, counting a value only if no parent had it (git's combined-diff rule). On the real
  registry this leaves the 39 transitions and 4 edits unchanged; it only changes how many commits are
  listed (131 instead of 91). The RA10 test no longer compares that one number, because the oracle
  counts what default history simplification lists.
- **F9 repository identity.** A saved key names the repository if that commit still exists here, so
  deepening a shallow clone and merging an unrelated history keep selections and cursors valid.
- **F15/F16.** Declared fields use the same identifier boundaries as prose; a link target is the first
  whitespace-separated token.
- **R2** (skipped): not a defect for the documented use.

## Status in iteration 3 (lead, 2026-12-15)

- R2 fixed: a missing path with a space hung the batch reader; reproduced by the open-items register, test `it1_r2_a_missing_path_with_a_space_does_not_hang_the_batch_reader` (it hangs on the old code).
- R3 recorded as decision D24 (first tag in history order).
- R10 fixed earlier: a single `[claim]` table is reported as a malformed entry.
- R11 fixed earlier: tags and per-claim reads go through the shared batch reader.

Status of R9: fixed. `compare` returns an error naming the path when the record is not UTF-8 or does not parse, as `capture` does. Test: `it1_r9_compare_reports_a_record_that_no_longer_parses` in tests/review.rs.
