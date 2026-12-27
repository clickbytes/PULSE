# Implementation report · M0–M1 on real repositories

**Status: record** of 2026-12-15 · not updated · today: [Architecture](ARCHITECTURE.md)

**Date:** 2026-12-15 · **Scope:** WP0–WP5 of [PLAN-REAL-REPOS.md](PLAN-REAL-REPOS.md). WP6 (the synthetic SEED and SYNAPSE rules `exp-v1` and `budget-v1` in Rust) is not started. **Later:** WP6 was done in iteration 1 (rules A01 to A05, `docs/ACCEPTANCE.md`); iterations 2 and 3 added the window and closed the review findings. This report is kept as written for M0–M1; the current state is in [Architecture, as built](ARCHITECTURE.md#as-built-iterations-1-to-3) and [the iteration log](ITERATIONS.md).

## What exists

| Part | Files | Notes |
|---|---|---|
| WP0 fixtures and oracle | `fixtures/real/*.bundle`, `fixtures/real/expected.json`, `fixtures/real/SHA256SUMS`, `tools/oracle_real.py` | Bundles hold only the pinned commit and its tags. The oracle is stand-alone Python, written by a separate agent from the written brief. It reads no Rust code. |
| WP1 reader | `src/git.rs`, `src/record.rs` | `git` CLI adapter (D16), front matter parser that keeps unknown fields (D15), `IDS.txt` checks, malformed records reported as problems. |
| WP2 timeline | `src/timeline.rs` | Status history, statement edits classed draft, post-release or unreleased (D14), identifier reuse. |
| WP3 pins | `src/pins.rs` | Provenance list, SHA-256 verification at the pinned commit, comparison with the source head, upstream additions. |
| WP4 state | `src/state.rs`, `src/since.rs` | Frozen selections (repository identity is the first root commit), `visit` cursor, rewritten-history detection. Plain JSON state file, atomic write. |
| WP5 inputs | `src/inputs.rs` | `inputs.tsv` with five columns. Absent files are `available_in_repo: false`, never verified. |
| WP6 rules | `src/rules.rs` | exp-v1 and budget-v1, A01 to A05 with mutations on temporary copies. |
| Relations | `src/relations.rs` | Declared edges and prose citations as a separate edge kind. |
| Registry | `src/registry.rs` | `registry/*.toml` claims, history over every parent; malformed entries, duplicate ids and unreadable files are reported. |
| Formats, workspace | `src/formats.rs`, `src/workspace.rs` | Format detector; per-submodule pin report, local read only. |
| Views | `src/retro.rs`, `src/inbox.rs` | Historical vs retrospective answer for a record (A06); records awaiting a decision with their unsettled blockers. |
| CLI | `src/main.rs` | `eval`, `sample`, `workspace`, `formats`, `scan`, `relations`, `inbox`, `retro`, `claim`, `registry`, `edits`, `pins`, `inputs`, `since`, `capture`, `reopen`, `compare`, `visit`. JSON on stdout. Nothing is written to a research repository. |

Dependencies: `sha2`, `serde_json` and `toml`; `tempfile` for tests. SQLite was not needed. D13 allows a plain file as the cache.

## Commands and results

```
py -3 -B tools/verify.py            PASS (handoff baseline untouched)
py -3 -B tools/oracle_real.py       matches fixtures/real/expected.json
cargo fmt --check                   clean
cargo clippy --all-targets -- -D warnings   clean
cargo test                          10 unit + 12 synthetic + 13 real + 8 rules + 15 review tests, all pass
                                    (RA10 needs PULSE_TIME_MATTERS pointing at the pinned checkout)
```

Real tests compare the Rust output with the oracle for RA01 to RA11. Every defect found by the independent review has a regression test in `tests/review.rs`. The separate-process reopen (A03 on a real case) runs the built binary three times: `capture`, `reopen`, `compare`.

## Findings that changed the plan

1. **Statement edits are 12, not 13.** The first count included two claims whose paths were deleted and re-added.
2. **Identifiers are reused.** C-0001 and C-0002 of half-life-3 are boilerplate examples, deleted in `c335e7a`, then issued again in `3c1912f`. An identifier is not a stable identity; a deletion starts a new lineage.
3. **`inputs.tsv` has five columns.** The first reading, from a partial column cut, was wrong. The oracle brief had to be corrected.
4. **A bundle made with `--all` can publish unpushed branches.** The bundles are rebuilt from the pinned commit and tags only.

## Limits

- Only the three pinned repositories and synthetic repositories are tested. A different format variant is not tested.
- Windows and Linux: tests ran on Windows only. CI ran green on both for PR #2; later commits are checked by the same workflow.
- Other format variants are reported, not read. On 2026-12-15 `scan` on LINKZ lists 4 problems (no `IDS.txt`, no front matter in `questions/` and `decisions/`). On time-matters it finds no records because claims live in `registry/*.toml`. A format detector and a TOML registry reader are future work.
- Half-life-3 has no Markdown links to records; its relations are declared fields (49) and prose citations (179, a separate kind). Whether a prose citation means support is not decided.
- `visit` and `since` compare record statuses, added files and the statement of claims, classed as draft, post-release, across the first tag or unreleased. They compare the two ends of the window, so an edit that was later reverted inside the window is not seen; `pulse edits` walks every commit.
- Performance: registry history 2.7 to 6 s on 131 commits, the workspace report 13 s for 47 submodules. Each query still starts `git` processes.
- No agent execution, GUI, LINKZ delivery or LAMB work.

## Next acceptance gate

The M2 read-only GUI experiment with the renderer comparison from the review.
