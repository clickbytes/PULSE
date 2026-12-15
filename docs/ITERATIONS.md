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
| T2 | Oracle RA09 (relations) and RA10 (registry) | worker | | done, Rust matches both |
| T3 | Compare Rust with RA09 and RA10 | lead | T2 | done |
| T4 | `cites` edges: identifier mentions in prose | lead + worker oracle | T3 | oracle running, Rust next |
| T5 | Independent review of `src/` | worker | T3 | running |
| T6 | Registry history performance (91 commits took 14 to 27 s) | lead | | done: 2.7 s |
| T7 | Format detector so `scan` names the format it found | lead | | done (`pulse formats`) |

**Failed or discarded**

- First conclusion on speed: "a persistent `cat-file --batch` reader does not help". **Wrong.** `cargo fmt` had reformatted a `let ... else` line, so my text replacement silently did not apply and `registry::load` still spawned one `git` process per file. The comparison measured the same code twice. After fixing the call, the 91-commit history takes 2.7 s instead of 14 to 24 s. Lesson: a mechanical edit by string replacement must be checked by reading the result, and a performance claim needs a profile before and after.
- The first shuffle test compared sample references that include the dataset revision, so it failed for a correct implementation. The test was wrong.
- RA10 first failed on a naming difference only (`registry/d1.toml` vs `d1.toml`), a definition mismatch, not a result mismatch.

**Findings**

- The relations in half-life-3 declared in front matter are 49 edges. The oracle counted about 234 identifier mentions in prose, and 0 Markdown links to records. A graph from declared fields alone shows a small part of the real structure. Task T4 adds a separate `cites` kind so nothing from prose is mistaken for a declared dependency.
- The registry transitions are 39 on 27 claims. The earlier hand count named three pair types; the oracle has five (adds `open->derived` 1 and `reproduced->derived` 2).
