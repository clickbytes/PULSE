# Decision register

These are handoff positions. Record later changes with the evidence, trade-off and superseded decision.

| ID | Position | Status |
|---|---|---|
| D01 | Research is the default perspective. Terminal and Dev support the investigation. This supersedes the earlier terminal-first startup proposal. | Product direction |
| D02 | Windows and Linux, local-first operation, GUI and a compatible terminal experience. | Product direction |
| D03 | One research template first, optional submodules and folder-based projects. | Product direction |
| D04 | Agent-independent identity, traceable evidence, no silent adoption across projects. | Product direction |
| D05 | Rust, egui trial, SQLite first, Ratatui candidate for TUI. | Recommendation pending technical tests |
| D06 | One application process initially, optional session host and scoped MCP later. | Recommendation pending reconnect tests |
| D07 | Trusted built-ins first, versioned extension interfaces after real consumers. | Recommendation |
| D08 | PULSE, LINKZ and LAMB may evolve independently. Preserve a bridge to each. | Product direction |
| D09 | Working name PULSE. No brand clearance, public license, distribution or release decision. | Open |
| D10 | Topic, repository and ownership of the next concurrent research project. | Open, intentionally unassigned |
| D11 | Stable data interchange, clock semantics, backups, large artifact policy and highest supported dataset size. | Validate with fixtures and failure cases |
| D12 | Provider versions, supported questions, authority, user consent, budget and retry rules. | Validate per adapter |
| D13 | Git is the source of truth for research records. PULSE reads objects at a commit and never needs a checkout. SQLite or files are a rebuildable cache plus PULSE's own state: cursors, selections, frozen task targets. | Accepted by the owner 2026-12-15. Refines D05 and D11. See [the real-repository plan](PLAN-REAL-REPOS.md). |
| D14 | A revision of a record is its content at a commit. A published revision is its content at a release tag. Edits before a record's first tag are draft history. Edits after it are post-release changes and are flagged. | Accepted 2026-12-15. Check against RA04. |
| D15 | The importer keeps unknown front-matter fields and records the format variant. It does not reject a repository for project-specific fields. | Accepted 2026-12-15. |
| D16 | Git access goes through one narrow interface. First adapter: the `git` CLI. gitoxide is evaluated later against the same tests. | Accepted 2026-12-15. |
| D17 | Real-repository tests use CC0 git bundles at pinned commits under `fixtures/real/` and expected answers computed by an independent Python oracle. | Accepted 2026-12-15. The bundles contain the original commit author metadata. |
| D18 | LAMB is an optional submodule at `related/LAMB`, pinned to a commit, with `update = none`. PULSE builds, tests and runs in CI without it. It is developed in parallel and on equal footing; a later pin update is a deliberate commit. LINKZ stays a separate repository, not a submodule. | Accepted by the owner 2026-12-15. Refines D08. |

## Risks that can block release

An incorrect agent status, silent context substitution, repeated action, leak across scopes, hidden contradicting evidence or incomplete recovery blocks the relevant operation. Fail explicitly and preserve evidence. Excessive complexity, redundant features, UI density and energy cost require measured comparison with the user's current workflow. Avoid treating the review ratings as acceptance tests.
