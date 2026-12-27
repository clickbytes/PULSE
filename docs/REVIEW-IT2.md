# Code review IT2: the fixes of IT1 and the code they added

**Status: record** of 2026-12-15 · not updated

Second pass over the fixes for the findings of `REVIEW-IT1.md`, and over the code those fixes added.

## Scope and method

- Build: `target/release/pulse.exe`, `cargo build --release --offline` at `86d84bb`. The working tree was clean; no file under `src/` or `tests/` was edited. HEAD moved to `ec1ec28` (documentation only, no change under `src/` or `tests/`) while the review ran.
- Pre-fix comparison binary: built from `95c4283` (the commit reviewed in IT1) with `git archive` into the scratch directory.
- Repositories: created under the scratch directory only, never inside `<lab>`. Commits in scenario repositories use fixed identities; commit trees for octopus merges were built with `git commit-tree`.
- Test suite at HEAD: `cargo test --release --offline` passes (all test binaries green).
- Tags: **[run]** = reproduced by running the binary (or git, where stated); **[read]** = reading only.
- Severity: **bug** = wrong output, panic or broken contract, reproduced; **risk** = divergence or a case that needs a decision; **nit** = cosmetic or small.

## 1. IT1 findings, re-run against the release binary

| IT1 | Status | Observed at 86d84bb |
|---|---|---|
| F1 state file of `{}`, `{"version":1}`, `[]` | fixed | Error `is not a PULSE state file (version 1)`, exit 2. No panic. See N9 for the side effect on a read-only visit. |
| F2 empty submodule folder in a workspace | fixed | `not checked out`. |
| F3 `exp-v1` grid step 0 | fixed | Error `grid needs a positive step and an end that lies on the grid`. |
| F4 `budget-v1` with a grid | fixed | Error `a grid is only defined for rules over s (exp-v1)`. |
| F5 `exp-v1` with `s = 800` | fixed | Error `a: exp(s) is out of range`. |
| F6 grid end off the grid, sample past `end` | fixed | Same error as F3 (end must lie on the grid). |
| F7 provenance `x} y {` | fixed | Error `no JSON object in the provenance file`. No panic. |
| F8 side-branch status change hidden by a merge | fixed | `pulse claim` lists `assumed`, then `reported` (commit of the side branch). |
| F9 identity after unrelated merge or `fetch --unshallow` | fixed for these two cases | `reopen` returns `ok` in both. Still open: N4 (clone collision) and N5 (root rewrite). |
| F10 non-UTF-8 record | fixed | `scan` exit 0 with problem `not valid UTF-8` for that file. |
| F11 non-UTF-8 registry file, directory named `*.toml` | fixed | Counted in `unparsable_files`; `formats` works. |
| F12 odd names (`c-0001.md`, `C-0001.MD`, `C-0001 .md`) | **partial** | Names that differ only in case or spacing are now reported (`file name is not exactly <ID>.md`). A non-UTF-8 name is still silently dropped and is visible only through `ids_without_record` (N13). |
| F13 tag on a blob | fixed | `since`, `claim`, `edits`, `scan` all succeed. |
| F14 integer `status` | fixed | `malformed_claims` entry: `status is missing or not text`. |
| F15 glued identifier in a declared field (`sources: [C-00121]`) | fixed in Rust | No edge. The Python RA09 regex still accepts it (N8). |
| F16 link with a title (a Markdown link with a quoted title) | fixed | Mention edge produced. |
| F17 upper-case SHA-256 in `inputs.tsv` | fixed | `verified: true`. |
| F18 BOM in a record or CSV | fixed | Record accepted (`claims: 2`); CSV accepted and evaluated. |
| R1 `Git::read` hides all git errors | fixed | Only a missing path is `None`; other failures are errors. Side effect: a raw git message can surface (N10). |
| R4 registry transitions across an unparsable commit | **not fixed** | Verified again: transition lost (N7). |
| R3 `first_tag` documented as "earliest-created" | not fixed | Still ordered by the commit time of the tagged commit (`git.rs` `tags`); the doc comment at `timeline.rs:23` is unchanged. |
| R5 `.gitmodules` read from the working copy | fixed | Read from `HEAD:.gitmodules` (`workspace.rs:16-17`). A new problem with names containing spaces (N3). |
| R6 `since` with `from` not an ancestor of `to` | fixed in part | Output now carries `from_is_ancestor_of_to`. |
| R8 state file: no `fsync`, `.tmp` name | fixed | `sync_all` before rename; temp name `<file>.pulse-tmp`. A second capture replaces the file with no leftover. |

## 2. New findings (verified by running unless marked read)

| ID | Sev | Where | Summary | Verified |
|---|---|---|---|---|
| N1 | bug | `src/timeline.rs:147-160` (`reintroduced`), `src/git.rs:186-191` | A claim deleted on `main` and brought back by a merge that keeps the side branch's version is not reported as re-introduced. | run |
| N2 | risk | `src/git.rs:186-188` (doc of `changes_of`) | The comment says a merge is listed only when it differs from every parent (combined-diff rule). `git log --full-history` keeps a merge that differs from at least one parent, so N1 follows from this. | run (git) |
| N3 | bug | `src/workspace.rs:24` | A submodule whose name contains a space (`[submodule "my sub"]`) gets the path `sub.path sub`. Pre-existing. | run |
| N4 | bug | `src/state.rs:194` (`visit`) | Two repositories that share a root commit share one cursor. A never-visited clone reports the other clone's cursor. Pre-existing and not addressed by the fix. | run |
| N5 | risk | `src/state.rs:29-36, 133` | Root rewritten (reworded): `visit` silently forgets the cursor (`first_visit`, no note). Frozen commit pruned and root changed: `reopen` says `this selection belongs to a different repository`, though the answer is "unavailable". | run |
| N6 | risk | `src/state.rs:133-144` (`reopen`) | Fork that shares only the saved root: `reopen` gives `unavailable` with `commit not found; history may have been rewritten`. The repository was not rewritten. | run |
| N7 | bug | `src/registry.rs:126-145` (`state_at`), `147-180` (`history`) | A commit in which a registry file does not parse drops its claims; the transition across that commit is never reported. `Loaded.unparsable` is ignored. (Same as IT1 R4.) | run |
| N8 | risk | `tools/oracle_real.py` RA09 (`ID_IN_TEXT`), `src/relations.rs:23-36` | After the fix the Rust code rejects `C-00121`; the Python RA09 regex `[A-Z]-\d{4}` still matches `C-0012`. The oracle and Rust now disagree on this input. No effect on the pinned bundles (no glued identifiers). | run (regex) |
| N9 | nit | `src/state.rs:47-61` (`open`) | A read-only `visit` on an empty `{}` state file is now refused. Before the fix it worked as a first visit. | run |
| N10 | nit | `src/state.rs:161-166` (`compare`) | A snapshot with no repository fields makes `compare` print git's raw error (`empty string is not a valid pathspec`). Exit 2, no panic. | run |
| N11 | risk | `src/timeline.rs:83-87` | A claim edit on a side branch that is not contained in the first tag is classified `post-release`, although it was never released. Semantic choice; the name is misleading. | run |
| N12 | nit | `src/registry.rs:147-152` | `registry --history` now reports 131 commits (IT1: 91; the difference is documented in `tests/real.rs:270`). Time on time-matters: 2.4 s before, 4.4 s now. `edits` went from 2.0 s to 0.14 s. | run |
| N13 | risk | `src/record.rs:190-200` | Partial F12: a non-UTF-8 file name is still dropped without a problem entry. | run |
| N14 | nit | `src/timeline.rs:23` | `first_tag` doc says "earliest-created"; the order is the commit time of the tagged commit (R3). | read |

### N1 - re-introduction through a merge (bug)

```sh
# A: claim present. side: keeps the claim (edits it). main: deletes it. Merge keeps the side's version.
git init -b main r && cd r && mkdir claims && ... # claims/C-0001.md and claims/C-0002.md in the root commit
git checkout -b side && <edit claims/C-0001.md> && git commit -am "side edits C-0001"
git checkout main && git rm claims/C-0001.md && git commit -m "main deletes C-0001"
git merge side    # conflict (modify/delete): resolve with the side version, then commit
pulse edits .     # reintroduced_after_deletion: []
```

Observed: `reintroduced_after_deletion` is `[]` (same with the pre-fix binary). Expected: one entry `claim C-0001`, `deleted_in` the main deletion, `re_added_in` the merge. Cause: `reintroduced` (`timeline.rs:147-160`) asks whether the file is present in *any* parent. The merge has a parent (the side) that has the file, so it is not seen as a re-add. The deletion commit is recorded, the merge is never reported.

Note: `git log --full-history -- claims/C-0001.md` does list the merge (N2), so the walk reaches it; the classification is what fails.

### N2 - doc of `changes_of` (risk)

`src/git.rs:186-188` says a merge is listed only when it differs from every parent. Verified with `git log --full-history --format='%h %p' -- claims/C-0001.md` in the N1 repository: the merge is listed although it is TREESAME to the side parent. Git's rule (documented for `--full-history`): a merge is dropped only when it is TREESAME to all of its parents. The comment and the "counted once" argument in `registry.rs` and `timeline.rs` should be corrected, and N1 needs a decision on how a merge should be classified.

### N3 - submodule name with a space (bug, pre-existing)

```sh
git init ws && cd ws
git config -f .gitmodules "submodule.my sub.path" sub
git config -f .gitmodules "submodule.my sub.url" ../sub
git add .gitmodules && git commit -m ws                    # with a gitlink at path `sub`
pulse workspace .
```

Observed: row `path: "sub.path sub"`, `pinned: null`, `state: not checked out`. Expected: `path: "sub"`. Cause: `workspace.rs:24` splits the `git config --get-regexp` line at the first space, and the key contains a space. Use `git config -z` or read the blob's section names directly.

### N4 - cursor shared by repositories with the same root (bug, pre-existing)

```sh
pulse visit A --advance --state S.json       # A has root R
git clone A B && (B: commit something, diverge; do not visit B)
pulse visit B --state S.json                 # expected first_visit: true
```

Observed: B is reported against A's cursor (`from: <A's head>`, `from_is_ancestor_of_to: true`), and in a fork where B's head is not a descendant of A's cursor, `history_rewritten: true`. `visit` (`state.rs:194`) picks the first saved key whose commit exists in this repository; a clone always has the root. The pre-fix binary behaves the same. The fix ("any existing commit") does not separate repositories; a cursor key should be stable and unique per repository, or the cursor should also check that the saved commit is an ancestor of this repository's head before using it.

### N5 - root rewrite (risk)

```sh
pulse visit R --advance --state S.json
# reword the root and rewrite the rest of main (commit-tree + update-ref), then prune:
git reflog expire --expire=now --all && git gc --prune=now
pulse visit R --state S.json                 # first_visit: true, no note
pulse reopen R <selection captured before> --state S.json
                                             # "this selection belongs to a different repository"
```

Observed: the cursor is lost without a note, and the reopen reason is "different repository", although the frozen commit was pruned in the same repository. Expected: `history_rewritten` for `visit`, and `unavailable` with reason "history may have been rewritten" for `reopen`. Cause: `roots` (`state.rs:29-36`) takes the first root of HEAD; once the root is reworded no saved key or selection root exists, and `reopen` (`state.rs:133`) falls through to the "different repository" error.

### N6 - fork that shares only the saved root (risk)

```sh
# A: root R, then commit X (frozen by capture). Fork B from R (before X), then commit Y in B.
pulse capture A C-0001 --state S.json        # frozen at X
pulse reopen B <selection> --state S.json    # unavailable: "commit not found; history may have been rewritten"
```

Observed as stated. The reason names a rewrite that did not happen. The check at `state.rs:133` accepts any repository that contains the saved root, and then reports the missing frozen commit as a rewrite (`state.rs:141-145`). A distinct reason for "repository does not contain the frozen commit" would be accurate.

### N7 - transition lost across an unparsable commit (bug)

```sh
# registry/d1.toml: c1 status "derived"; c2 broken TOML ('[[claim]' ...); c3 status "checked"
pulse registry R --history                   # transitions: []   (expected: derived->checked at c3)
```

Observed: `transitions: []`, `commits_touching_registry: 3`. `history` compares each commit with its parents; in c2 the file does not parse, so `D1-001` is absent from the state of c2, and c3 has no parent value to compare with. `Loaded.unparsable` (and `malformed`) are returned by `load` but ignored by `history`. Expected: either the transition is reported across c2, or c2's claims are reported as unknown in the output. This is the same case as IT1 R4 and the Python oracle has the same gap.

### N8 - oracle and Rust disagree on glued identifiers again (risk)

Rust (`relations::ids_in`, used for declared fields) no longer accepts `C-00121`; `re.findall(r"[A-Z]-\d{4}", "C-00121")` returns `['C-0012']`, which is what the RA09 oracle does. RA11 uses the lookarounds and returns nothing. Choose one rule and make RA09 and the Rust code use it. The pinned bundles contain no such identifiers, so the fixtures are not affected today.

### N9 - empty state file refused (nit)

```sh
echo '{}' > S.json && pulse visit R --state S.json
# before: first_visit; now: "S.json is not a PULSE state file (version 1)"
```

This is a behaviour change. It is reasonable to refuse a non-PULSE file, but a file created by hand as `{}` now needs `{"version":1,"cursors":{},"snapshots":{}}`. Say so in the usage text, or accept an empty object as a new file.

### N10 - raw git error from `compare` (nit)

`pulse compare R <snap> --state S.json` with a snapshot that has no `path` field: `cannot read  at <commit>: fatal: empty string is not a valid pathspec`. Exit 2, no panic. Check that `path` is present before calling `git.read`.

### N11 - classification of side-branch edits (risk)

```text
main: A - M1 - M2 - merge(M2, b3)        tag v-light on b1 (parallel branch from A)
b3 (from A): edit of statement
```

`pulse edits` classifies the edit on b3 as `post-release`, because b3 is not an ancestor of the first tag. The edit was never part of a release. Either name the class differently (for example `not_in_first_tag`) or classify by "contained in some tag" rather than "ancestor of the first tag".

### N12 - performance and count (nit)

On time-matters at `d5a1373`: `registry --history` 2.4 s (pre-fix) to 4.4 s (current), `edits` 2.0 s to 0.14 s. The count of 131 is the full-history count (see N2 and `tests/real.rs:270`); the transitions (39), pairs and statement edits are identical to the pinned RA10 numbers. `pulse edits` output on time-matters is byte-identical between the two binaries.

### N13 - non-UTF-8 file name (risk, partial F12)

```sh
# claims/C-0009<0xff>.md staged with update-index, plus a valid claims/C-0001.md
pulse scan .
```

Observed: `problems: []`, `ids_without_record: ["C-0009"]` only if `IDS.txt` lists it. Expected: a problem entry such as `file name is not valid UTF-8`. Git quotes the name in `ls-tree`, so `record::load` sees a name that does not end in `.md` and skips it (`record.rs:193`, `record.rs:196`).

## 3. Checked and found correct

- Octopus merge (three parents, resolved content differing from all of them): status history lists the parent values and then the resolved value; the statement edit is attributed to the parent that changed the statement. Verified with `git commit-tree -p b1 -p b2 -p b3`.
- Merge that reverts a change from one side: status `assumed, reported, assumed`; edits at the two real changes; the merge adds nothing. Matches `git log --full-history`.
- Nested annotated tags (`tag -> tag -> commit`): `for-each-ref` peels them and `since` lists them.
- Tags on a merge commit: `first_tag` and `tags_after` behave as documented (classification: N11).
- Empty repositories: clean errors (`unknown revision HEAD`, `bad revision 'HEAD'`), exit 2. `workspace` on an empty repository prints nothing and exits 0.
- Paths with spaces and non-ASCII characters (`scan`, `inputs`), detached HEAD (`scan`), CRLF CSV, BOM (F18).
- Glob-like paths in `inputs.tsv` (`data/*.csv` missing): `available_in_repo: false`; `ls-tree` treats the path literally here.
- A directory named `C-0002.md` in `claims/`: reported as a problem (`is a tree, not a file`); the scan completes.
- Workspace threads: 12 submodules, eight threads, three runs; output identical (md5) and rows in path order.
- Repository identity under an unrelated merge that sorts first, and under `fetch --unshallow`: `ok` (F9 fixed).
- State save: `sync_all` before rename; a second capture replaces the file; no `.pulse-tmp` left.

## 4. Test gaps still open

The new tests in `tests/review.rs` cover the IT1 fixes. They do not cover: a re-add through a merge (N1), a submodule name with a space (N3), a clone or root rewrite with a saved cursor (N4, N5), an unparsable commit in the registry history (N7), a non-UTF-8 file name (N13), or an octopus merge.

## 5. Suggested order

1. Correctness of history: N1 and N2 (decide the merge rule, fix the classification and the comment), then N7.
2. Repository identity: N4 and N5/N6 (separate the cursor key from the root; give "frozen commit missing" its own reason).
3. Small and local: N3 (parse the submodule name correctly), N10, N13.
4. Decisions: N8 (one identifier rule for RA09 and Rust), N9 (empty state file), N11 (naming of the classes).

## 6. Status of the findings (lead)

Fixed, each with a regression test in `tests/review.rs`:

| Finding | Fix |
|---|---|
| N1 | `reintroduced` treats a merge as a re-add when any parent lacks the file; a deletion when any parent had it. |
| N2, N14 | Doc comments of `changes_of` and `first_tag` corrected. |
| N3 | Submodule paths are read with `git config -z`; a name with a space keeps its path. |
| N7 | `registry --history` lists `commits_with_unreadable_registry`. The loss of a transition across such a commit is reported, not repaired: the claims of an unparsable file are unknown at that commit. |
| N8 | The RA09 Python regex uses the same identifier boundaries as Rust; the expected files did not change. |
| N10 | `compare` on a selection without a path says the state file is damaged. |
| N13 | A file name that is not UTF-8 becomes a problem entry. |

Decided, not changed:

- **N4** (clones sharing a root share a cursor): intended for now. A cursor says "this history was seen up to here", which is true for a clone with the same history. A per-checkout cursor needs a checkout identity (D13 follow-up, open question for the owner).
- **N5, N6** (root rewritten, fork sharing only the root): the message says what is known (the commit is absent). A rewritten root is a rewritten history; no attempt is made to guess. Wording of N6 to be improved with the GUI work.
- **N9** (`{}` state file refused): kept. A file of the wrong shape is more likely damage than a new file; an absent file is the first-run case.
- **N11** (side-branch edit named `post-release`): the class means "after the first tag in history order", not "released". Renaming the class is a format change; deferred, recorded as decision D27 (a follow-up of D14).
- **N12**: documented already.
