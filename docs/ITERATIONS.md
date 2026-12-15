# Iteration log

Working record of sustained iterations. Newest first. Each entry has the question, the evidence and what it changed. Team: lead (integration, Rust, review, records) and one worker (independent Python oracles, then review). The worker never edits the same files as the lead.

## Iteration 1 · 2026-12-15 13:55 →

**Questions.** (a) Do the synthetic rules of M0 pass A01 to A05 in Rust? (b) How much of a repository's real structure sits outside front-matter fields? (c) Can the second real format, the TOML registry of time-matters, be read with the same discipline?

**Evidence so far**

| Result | Evidence |
|---|---|
| A01–A05 pass at core level, mutations on temporary copies | `tests/rules.rs`, 8 tests |
| Rules fix their own comparison and unit; the CSV `grid` column must agree with the manifest views; sample references are `lab/project/dataset@revision#ID` | `src/rules.rs`, tests `a02_invalid_input_never_passes`, `unknown_or_inconsistent_rules_fail` |
| half-life-3: 49 declared edges and 0 Markdown links, but **110 identifier mentions in prose** | measured by a one-off script, to be replaced by an oracle case |
| time-matters TOML registry: 248 claims, 91 commits, 39 status transitions on 27 claims, 4 statement edits | `pulse registry`; equals the earlier hand count; oracle comparison pending |
| A shuffled dataset in a new revision keeps the sample keys and values; only the revision part of the sample reference changes | test `a02_shuffling_rows_100_times…` (first version of the test compared references and failed; the test was wrong, not the code) |

**Open tasks (dependency order)**

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| T1 | WP6: exp-v1, budget-v1, A01–A05 | lead | | done |
| T2 | Oracle RA09 (relations) and RA10 (registry) | worker | | running |
| T3 | Compare Rust with RA09 and RA10 | lead | T2 | waiting |
| T4 | `cites` edges: identifier mentions in prose | lead + worker oracle | T3 | planned |
| T5 | Independent review of `src/` | worker | T3 | planned |
| T6 | Registry history performance (91 commits take 18 to 27 s) | lead | quiet machine | planned, measurement noisy |
| T7 | Format detector so `scan` names the format it found | lead | | planned |

**Failed or discarded**

- A guess that spawning one `git` process per file was the registry bottleneck. A persistent `cat-file --batch` reader did not make it faster on a noisy machine. The reader stays, since it is correct and cheaper in process count, but no speed claim is made until a quiet measurement.
