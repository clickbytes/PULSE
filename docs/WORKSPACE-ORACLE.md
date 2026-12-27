# Workspace oracle: `pulse workspace` against independent git reads

**Status: record** of 2026-12-15 · not updated

Scope: an independent check of `pulse workspace D:/Git --no-status` (Task 3). The oracle is
`tools/oracle_workspace.py` (Python stdlib, `py -3 -B`). It shares no code with the Rust crate.
No file under `src/` or `tests/` was edited.

## Method

1. Submodule list: `git config -z --blob HEAD:.gitmodules --get-regexp "^submodule\..*\.path$"` in
   D:/Git. The name between `submodule.` and `.path` is kept whole, so names with spaces survive.
2. Pin: `git ls-tree -z HEAD -- <path>` in D:/Git; the entry must have type `commit`.
3. Checked out: `<path>/.git` exists. HEAD: `git -C <path> rev-parse HEAD`.
4. Classification, in this order:
   - no `<path>/.git` → `not checked out`
   - no pin in HEAD tree → `no pin in HEAD`
   - pin object missing (`cat-file -e <pin>^{commit}` fails) → `pin not available locally`
   - pin == HEAD → `pinned`, 0
   - pin is an ancestor of HEAD (`merge-base --is-ancestor`) → `ahead of pin`, count `rev-list --count pin..HEAD`
   - HEAD is an ancestor of pin → `behind pin`, count `rev-list --count HEAD..pin`
   - otherwise → `diverged from pin`, `commits_between` null. The oracle also records both
     one-sided counts (`head_only_commits`, `pin_only_commits`) for these rows.
5. Only local reads are made. Nothing is fetched. Every git call runs as `git -c safe.directory=* -C <dir>`.
6. Run: `py -3 -B tools/oracle_workspace.py D:/Git` prints `{"rows", "counts", "root"}`.
   `--compare <file>` compares the four fields (`state`, `commits_between`, `pinned`, `head`) row
   by row and the counts against a saved `pulse workspace` JSON. It exits 1 when anything differs.

Inputs: the D:/Git HEAD at `2da1fce` (`.gitmodules` as committed). `src/workspace.rs` is clean
against `b9ca5f4`. The release binary `target/release/pulse.exe` was last written at 14:51:34
with uncommitted `src/main.rs`, `src/lib.rs` and new `src/inbox.rs` from another session, which
do not touch the workspace path. Its output was the same on two runs. The oracle output was the
same on two runs (`cmp` identical).

## Counts

| Source | pinned | ahead_of_pin | behind_pin | diverged | not_checked_out | rows |
|---|---|---|---|---|---|---|
| Oracle | 40 | 1 | 1 | 5 | 0 | 47 |
| `pulse workspace` | 40 | 1 | 1 | 5 | 0 | 47 |

The oracle also counts `pin_not_available` = 0 and `no_pin` = 0. Pulse prints no such keys.

## Rows that differ

**Update, iteration 3 (2026-12-15):** the comparison now gives `differing_row_count` 0 of 47. Since iteration 1, `pulse workspace` prints `commits_between` as null on a diverged row, with the two one-sided counts (test `a_diverged_submodule_reports_both_sides_not_zero`). The table below is the first run, kept as the record of the finding.

Field-level comparison of 47 rows (first run). Five rows differ, all in `commits_between` and all of
state `diverged from pin`. Every other field matches on every row, including `state`,
`pinned` and `head`. The row sets are identical.

| Path | state (both) | commits_between oracle | commits_between pulse | head_only / pin_only (oracle) |
|---|---|---|---|---|
| astrophysics/quasars | diverged from pin | null | 0 | 1 / 3 |
| origins/fate-of-carbon | diverged from pin | null | 0 | 2 / 20 |
| origins/recurrent-abiogenesis-supplement | diverged from pin | null | 0 | 8 / 9 |
| physics/dessert | diverged from pin | null | 0 | 21 / 2 |
| physics/mass-confusion | diverged from pin | null | 0 | 51 / 9 |

Counts disagree on no key. The two keys Pulse does not print (`pin_not_available`, `no_pin`) are
zero on both sides.

## Reading

- The difference is the definition of `commits_between` on diverged rows, not a git-level
  disagreement. The Rust `relation()` in `src/workspace.rs:46` returns `("diverged from pin", 0)`.
  The oracle returns null because the spec defines the field only for ahead and behind rows. The
  two sides agree on the state, the pin and the HEAD of every diverged row.
- Printing 0 is misleading for these rows. A reader sees "0 commits between" while each row has
  1 to 51 commits on one side and 2 to 20 on the other. The value should be null (or both one-sided
  counts) for diverged rows. This is a schema finding, severity low.
- Oracle-only risk, not hit in this run: `src/workspace.rs` maps a failed `count()` to 0
  (`unwrap_or(0)`, lines 38 and 43) and a failed ancestry test to "not ancestor" (`unwrap_or(false)`,
  lines 35 and 40). A git error on an ancestry check therefore silently becomes "diverged from pin"
  with 0. The oracle raises on any git error. The Rust path was not forced to fail here, so this is
  a reading from the source, not an observed defect.
- Pulse also prints a `submodules` count (47) and per-row `formats`, `latest_tag`,
  `uncommitted_tracked_changes`. The oracle does not compare these; they are outside the four fields
  specified for the comparison.
- Ahead and behind counts agree. Example: `physics/SEED-G` is ahead by 7
  (`git rev-list --count 9abe0a0..e296398`) and `origins/origins-of-organization` is behind by 69 on
  both sides. These agree with the Rust output.

## Reproduce

    py -3 -B tools/oracle_workspace.py D:/Git > <scratch>/ws_oracle.json
    ./target/release/pulse.exe workspace D:/Git --no-status > <scratch>/ws_rust.json
    py -3 -B tools/oracle_workspace.py D:/Git --compare <scratch>/ws_rust.json

Expected: `differing_row_count` 0, `counts_differing` empty, `rows_compared` 47 (run on 2026-12-15 in iteration 3; the first run gave 5, see above).

## Limit

The oracle treats a submodule as checked out when `<path>/.git` exists. An empty `.git` folder or a `.git` file pointing at a missing directory is not recognised as broken; the oracle then fails on `rev-parse` (REVIEW-IT3 S11, decision D29). `pulse workspace` checks with `git rev-parse` and reports such a folder as not checked out.
