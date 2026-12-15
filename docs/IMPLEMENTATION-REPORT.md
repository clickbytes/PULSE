# Implementation report · M0–M1 on real repositories

**Date:** 2026-12-15 · **Scope:** WP0–WP5 of [PLAN-REAL-REPOS.md](PLAN-REAL-REPOS.md). WP6 (the synthetic SEED and SYNAPSE rules `exp-v1` and `budget-v1` in Rust) is not started.

## What exists

| Part | Files | Notes |
|---|---|---|
| WP0 fixtures and oracle | `fixtures/real/*.bundle`, `fixtures/real/expected.json`, `fixtures/real/SHA256SUMS`, `tools/oracle_real.py` | Bundles hold only the pinned commit and its tags. The oracle is stand-alone Python, written by a separate agent from the written brief. It reads no Rust code. |
| WP1 reader | `src/git.rs`, `src/record.rs` | `git` CLI adapter (D16), front matter parser that keeps unknown fields (D15), `IDS.txt` checks, malformed records reported as problems. |
| WP2 timeline | `src/timeline.rs` | Status history, statement edits classed draft, post-release or unreleased (D14), identifier reuse. |
| WP3 pins | `src/pins.rs` | Provenance list, SHA-256 verification at the pinned commit, comparison with the source head, upstream additions. |
| WP4 state | `src/state.rs`, `src/since.rs` | Frozen selections (repository identity is the first root commit), `visit` cursor, rewritten-history detection. Plain JSON state file, atomic write. |
| WP5 inputs | `src/inputs.rs` | `inputs.tsv` with five columns. Absent files are `available_in_repo: false`, never verified. |
| CLI | `src/main.rs` | `scan`, `claim`, `edits`, `pins`, `inputs`, `since`, `capture`, `reopen`, `compare`, `visit`. JSON on stdout. Nothing is written to a research repository. |

Dependencies: `sha2` and `serde_json`; `tempfile` for tests. SQLite was not needed. D13 allows a plain file as the cache.

## Commands and results

```
py -3 -B tools/verify.py            PASS (handoff baseline untouched)
py -3 -B tools/oracle_real.py       matches fixtures/real/expected.json
cargo fmt --check                   clean
cargo clippy --all-targets -- -D warnings   clean
cargo test                          7 unit + 9 synthetic + 10 real tests, all pass
```

Real tests compare the Rust output with the oracle for RA01 to RA08. The separate-process reopen (A03 on a real case) runs the built binary three times: `capture`, `reopen`, `compare`.

## Findings that changed the plan

1. **Statement edits are 12, not 13.** The first count included two claims whose paths were deleted and re-added.
2. **Identifiers are reused.** C-0001 and C-0002 of half-life-3 are boilerplate examples, deleted in `c335e7a`, then issued again in `3c1912f`. An identifier is not a stable identity; a deletion starts a new lineage.
3. **`inputs.tsv` has five columns.** The first reading, from a partial column cut, was wrong. The oracle brief had to be corrected.
4. **A bundle made with `--all` can publish unpushed branches.** The bundles are rebuilt from the pinned commit and tags only.

## Limits

- Only the three pinned repositories and synthetic repositories are tested. A different format variant is not tested.
- Windows and Linux: tests ran on Windows only. CI is configured for both and has not run yet.
- Other format variants are reported, not read. On 2026-12-15 `scan` on LINKZ lists 4 problems (no `IDS.txt`, no front matter in `questions/` and `decisions/`). On time-matters it finds no records because claims live in `registry/*.toml`. A format detector and a TOML registry reader are future work.
- Links in Markdown, `blocks` and `blocked_by` are not yet read as relations. The graph is not built.
- `visit` and `since` compare record statuses and added files. They do not yet classify claim edits.
- Performance was not measured. Each query starts `git` processes.
- No agent execution, GUI, LINKZ delivery or LAMB work.

## Next acceptance gate

WP6 (A01, A02, A05 at core level), then the relation graph from Markdown links and question fields, then the M2 read-only GUI experiment with the renderer comparison from the review.
