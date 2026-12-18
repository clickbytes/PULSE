# Plan · PULSE on real research repositories

**Status:** accepted by the owner 2026-12-15; WP0 to WP5 are implemented (see [the report](IMPLEMENTATION-REPORT.md)). It revises the first scope in [INITIAL_AGENT.md](../prompts/INITIAL_AGENT.md) after the owner chose real repositories as the first targets. The synthetic fixtures stay as the contract layer. Nothing here is implemented yet.

## Question

Can PULSE read real research repositories at any commit and tell a researcher something true that plain `git log` does not tell them? The three things it has to show are: how a record changed and whether the change was a draft or after publication; which pinned inputs another project depends on and whether they moved; and what is new since the last visit.

## Targets

All three are public and CC0 1.0. Their pins match `origin/main` on 2026-12-15.

| Repository | Pinned commit | Size as a git bundle | Role |
|---|---|---|---|
| [time-matters-paradox-studies](https://github.com/clickbytes/time-matters-paradox-studies) | `4fc33a7f4332376b82e36e2fd82d855c9dd0b64c` | 248 KB | First import. Small and complete. |
| [half-life-3](https://github.com/clickbytes/half-life-3) | `dfb5cec41d9df2a896a1897455ca6dd6311a4dd8` | 552 KB | History: tags, withdrawal, draft revisions |
| [half-life-3-demo](https://github.com/clickbytes/half-life-3-demo) | `a1233e4ffbfcebc3c3e8551c81e50b0c34d5917d` | 1020 KB | Downstream consumer of pinned data |

## Findings that shape the plan

All findings below are reproducible from the pinned commits.

1. **The record format already matches the PULSE domain.** Both research repositories use the research-boilerplate layout. It has one Markdown file per record with YAML front matter for claims, questions, decisions, tasks, iterations and sources. `IDS.txt` holds every identifier ever issued and never reuses one. Its rule "a claim changes status, never statement; a wrong claim stays" is the immutable-revision rule of [DOMAIN.md](DOMAIN.md).
2. **paradox-studies is small and complete, but its history is flat.** It has 6 claims, 5 questions, 3 decisions, 8 tasks, 3 iterations, 17 sources, 44 IDs, tags v0.1.0 to v0.3.0 and 39 commits, all from one day. No claim changes status after it is created. Two inputs (arXiv PDFs) are not committed. `data/inputs.tsv` gives their size and SHA-256, so offline PULSE must report them as explicitly unavailable, not as verified.
3. **half-life-3 has the history.** It has 33 claims, tags v0.1.0 to v0.7.0 and 72 commits.
   - C-0012 changes from `reported` to `withdrawn` in `9444f6d`.
   - 12 claim statements are rewritten after creation. Examples are C-0013 (corrected author list and values), C-0020 (new figures) and C-0028.
   - **Every rewrite happened before the first tag that contains the claim.** These are draft revisions inside an open iteration, not edits to published claims. A commit is therefore not automatically a revision. The published revision is the record at a release tag.
   - **Identifiers are reused.** C-0001 and C-0002 were boilerplate examples, deleted at project start (`c335e7a`), and then issued again as real claims in `3c1912f`. Both are in `IDS.txt` and exist at HEAD. This breaks the stated rule "an identifier is never reused". An identifier alone is therefore not a stable identity. PULSE must treat a re-added path as a new lineage and not as an edit of the deleted record.
4. **The demo has machine-readable provenance.** `src/data/data.js` lists 10 tables.
   - Six come from half-life-3 at tag v0.6.0 (`9368822`). Each entry records repo, commit, path, sha256 and URL.
   - Four are local, with `tag: "local"` and an empty commit.
   - All six pins verify against the pinned commit. All six are **byte-identical at half-life-3 HEAD**.
   - The source has moved one release ahead: v0.7.0 added C-0033 ("lenses other than radiocarbon reach few census classes"; the iteration's prediction was overturned) and `data/lenses.csv`.
   - The demo's WORKFLOW.md lists "lenses" among the data it reads from half-life-3, but no provenance entry consumes it yet.
   - The correct report is: *pin 1 release behind; every consumed input unchanged; a new claim and a dataset you declare as a data home exist upstream and are not consumed.*
5. **The format drifts between projects.** half-life-3 claims carry the project-specific fields `carbon`, `suspect` and `verdict`. The two copies of `tools/records.py` differ. The importer must keep unknown fields and must not assume one fixed schema version.
6. **The relationship graph is mostly in the text.** In half-life-3, 33 of 33 claims have `assumes: []` and 21 of 33 have `evidence: []`. Relations are in Markdown links and in the `blocks`, `blocked_by` and `answered_by` fields of questions. A graph built only from front matter would look much emptier than the research is.
7. **Agent authorship is visible in git.** Commit trailers name the model, in 9 commits of paradox-studies and 53 of half-life-3. This is evidence of who committed, not of correctness.
8. **The vocabulary of a status can change.** This was seen in the larger time-matters registry: 12 claims went `derived → checked → derived` when a status was introduced and claims were then promoted after written proofs. A timeline has to tell a change of vocabulary from a change of assessment. That case is outside these three targets and is recorded for later.

## Proposed decisions

These are proposals until the owner accepts them. Accepted ones move to [DECISIONS.md](DECISIONS.md).

| ID | Position | Replaces or refines |
|---|---|---|
| D13 | Git is the source of truth for research records. PULSE reads objects at a commit and never needs a checkout. Local SQLite or files are a cache that can be rebuilt, plus PULSE's own state: cursors, selections and frozen task targets. | Refines D05 and D11 |
| D14 | A revision of a record is its content at a commit. A **published revision** is its content at a release tag. Edits before a record's first tag are draft history. Edits after it are flagged as post-release changes. | Refines DOMAIN rule 1 |
| D15 | The importer keeps unknown front-matter fields and records the format variant it saw. It does not reject a repository for project-specific fields. | New |
| D16 | Git access goes through one narrow interface. The first adapter is the `git` CLI (`cat-file --batch`, `rev-list`, `for-each-ref`). gitoxide is evaluated later against the same tests. | New |
| D17 | Real-repository tests use CC0 git bundles at pinned commits under `fixtures/real/`, with expected answers written down before the code. A small standard-library Python oracle derives the expected answers independently of the Rust code. | Extends the fixture contract |

## Work packages

The order goes WP0, then WP1, then WP2 and WP3 in parallel, then WP4 and WP5. WP6 can run beside WP1.

| WP | Deliverable | Gate (exit evidence) |
|---|---|---|
| WP0 · fixtures and oracle | Bundles of the three repositories at the pinned commits. `fixtures/real/expected.json` with the answers below. A Python oracle (`tools/oracle_real.py`) that recomputes them from the bundles. `SHA256SUMS` extended. | Oracle passes from a fresh clone on Windows and Linux. Answers are frozen before any Rust code. |
| WP1 · reader | Rust crate: git object reader behind a trait, a front-matter and section parser, records at any commit, ID validation against `IDS.txt`. | All records of paradox-studies at HEAD and at v0.1.0. Unknown fields kept. A malformed record is reported, never skipped silently. |
| WP2 · timeline | Event list per record: created, status change, draft statement edit, post-release statement edit, withdrawn, deleted at setup, tag membership, trailer authorship. | Real cases RA03 to RA05 below |
| WP3 · pins | Reads a provenance list (repo, commit, path, sha256) from a consumer. Verifies the pin, compares it with the source HEAD, reports records and files added upstream since the pin. | Real case RA06 |
| WP4 · since last visit | Persist a per-repository cursor and a selected record revision. Reopen in another process. Report the changes since the cursor. | RA07, plus the M1 separate-process reopen |
| WP5 · inputs | Read `inputs.tsv`. Verify files when present. Otherwise report them as unavailable with the expected size and hash. | RA08 |
| WP6 · synthetic contract | The original M0 rules exp-v1 and budget-v1 against SEED and SYNAPSE | A01, A02 and A05 at core level |

## Real acceptance cases (answers to freeze in WP0)

| ID | Query | Required answer |
|---|---|---|
| RA01 | paradox-studies records at `4fc33a7` | 6 claims, 5 questions, 3 decisions, 8 tasks, 3 iterations, 17 sources. Every ID present in `IDS.txt`. |
| RA02 | Same at v0.1.0 | Exact subset, computed from the bundle by the oracle |
| RA03 | half-life-3 C-0012 | Withdrawn in `9444f6d`, before its first tag v0.1.0. Record and history kept. |
| RA04 | half-life-3 statement edits | 12 draft edits, 0 post-release edits. Each edit names its commit and the tag that first published the claim. The re-added C-0001 and C-0002 are reported as reintroduced, not as edits. |
| RA05 | half-life-3 C-0001 and C-0002 | Deleted in `c335e7a`, present again at HEAD after `3c1912f`, listed in `IDS.txt`. Reported as identifier reuse. |
| RA06 | Demo provenance against half-life-3 | 10 provenance entries: 6 pinned to half-life-3 at v0.6.0, all verified, 4 local. 1 release behind HEAD. 6 of 6 pinned inputs unchanged. Upstream additions: C-0033, `data/lenses.csv` and `data/lenses-summary.csv`. |
| RA07 | Cursor at half-life-3 v0.6.0, reopened in a new process | Same selected revision of a record as before. Change list since the cursor: 13 commits, the v0.7.0 tag, C-0033, the two `lenses` files. |
| RA08 | paradox-studies `inputs.tsv` offline | 2 inputs unavailable, with their source, expected bytes and SHA-256. Nothing reported as verified. `inputs.tsv` has five columns: path, source, version or access date, bytes, sha256. |

Exact counts for RA02 and RA07 come from the oracle in WP0. They are not typed here by hand.

## Out of scope for this plan

GUI, agent execution, LINKZ delivery, writing to research repositories, network fetches in tests, and the time-matters registry format. Those are the next steps after the gates above.

## Review of the plan

- **The strongest objection is that this is `git log` with extra steps.** The test is RA04 and RA06. Telling draft rewrites from post-release ones, and saying "pinned inputs unchanged, but there is new upstream evidence you declared you would read", needs the record format and the provenance format together. Git alone answers neither. If after WP3 the owner learns nothing from these reports that they did not already know, stop and rethink before WP4.
- **Risk: the format varies between repositories.** Mitigated by D15 and by testing two repositories with different tooling copies.
- **Risk: rewritten history.** Bundles freeze the history for tests. In live use, a cursor whose commit no longer exists is reported as rewritten history. PULSE does not resolve it silently.
- **Risk: relations live in prose.** Markdown link extraction is planned for WP1. Links are marked as `mentions`, separate from declared `assumes` and `evidence`.
- **Risk: the oracle and the Rust code share mistakes.** They are written separately, the oracle in about 150 lines of Python with the standard library. The answers in this plan were checked by hand against `git show` for a sample of commits.
- **Dependencies.** The `git` CLI at runtime (D16) and Rust crates for TOML or YAML and SHA-256 are acceptable. Choices are recorded in the design note of WP1.

## Next informative action

WP0: create the bundles and the oracle, and freeze `expected.json`. It takes no Rust, and it fixes the definition of correct before implementation starts.
