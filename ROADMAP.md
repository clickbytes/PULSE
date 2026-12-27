# Delivery order

Open work is in the [issues](https://github.com/clickbytes/PULSE/issues), not in this file.

Review numbers refer to past experiments or pending investigations. Milestones below are implementation gates, with no dates or implied completed work.

| Gate | Deliverable | Exit evidence |
|---|---|---|
| M0 · contracts | Import the two synthetic datasets and evaluate them deterministically in Rust | Independent tests for scope, numbers, coverage and invalid data |
| M1 · replay | Persist inputs, revision and sample selection. Reopen in a separate process. | Old and new data remain distinct. No hidden fallback. First agent stops here. |
| M2 · inspection | Native GUI feasibility and a read-only vertical slice from claim to sample | Keyboard and pointer walkthrough, grouped evidence, comparison and historical navigation |
| M3 · local execution | Durable queue, local check, proposed finding and explicit assessment | Interrupted writes and repeated decisions tested. Changes visible in all views. |
| M4 · collaboration | One real CLI, manual LINKZ, second project | Reconnect and recipient checks, feedback to source, no replay of stale approvals |
| M5 · portability | Windows and Linux validation, second adapter and terminal client | Same object identity across clients, bounded resources, handoff across agents |
| M6 · optional integrations | Scoped MCP, configurable skills and widgets, research-specific adapters | Optional features can be removed without losing historical access |

## Research solution preview

The [acceptance matrix and evidence](docs/TRACEABILITY.md) and the [iteration log](docs/RESEARCH-ITERATION.md) record how this preview was built.

The [implementation guide and demo](docs/RESEARCH-SOLUTION-PL.md) cover the portable manifest, source snapshots and widget workspace in the [research-boilerplate plan](docs/PLAN-RESEARCH-SOLUTION-PL.md). The original dock retains a single active Git repository. The opt-in solution view aggregates read-only inputs. Next gate is a human walkthrough with two local mappings and independent replay.

## Local implementation checkpoint on 2026-12-18

| Area | Available now | Next evidence |
|---|---|---|
| M1 · replay | [Pinned selections](docs/SAVED-PINS.md), [combined recovery](docs/COMBINED-RECOVERY.md), [document comparisons](docs/DOCUMENT-COMPARISON.md) | Repeat with an owner-selected authored corpus, including relocation and backup policy. |
| M2 · inspection | [Startup review](docs/STARTUP-REVIEW.md), [graph and table](docs/GRAPH-WINDOW-SCALE.md), [experiment lineage](docs/EXPERIMENT-LINEAGE.md), [claim draft preview](docs/CLAIM-DRAFTS.md) | Measure time, errors, focus and context recovery in a human walkthrough. Exercise physical scaling on both systems. |
| M3 · local execution | [Frozen checks](docs/LOCAL-VERIFICATION.md), [research inbox](docs/RESEARCH-INBOX.md), [editorial recovery](docs/EDITORIAL-RECOVERY.md) | Verify how a researcher tracks a newly recorded challenge and distinguishes its exact scope from its wider impact. |
| M4 · collaboration | [Bounded local handoff](docs/EXPERIMENT-HANDOFF.md) with explicit decisions, retry and recipient checks | Live provider authority, reconnect, notifications and identity remain separate D12 questions. |
| M5–M6 · portability and integrations | [Isolated process exercise](docs/OFFLINE-WINDOW.md) and [navigation workload](docs/NAVIGATION-SCALE.md) on Windows | Repeat the current solution path on Linux. A second adapter, terminal client and extension boundary remain open. |

These are partial implementation results. The milestone gates above still require the user-facing and cross-platform evidence described in the [acceptance matrix](docs/TRACEABILITY.md).

## Status on 2026-12-18

- **Merged to `main`.** The stacked chain (PRs #1 to #7) and the research solution work were merged in PR #12 (owner decision O1).
- **M0 and M1:** met.
- **M2:** met in tests. A person's walkthrough (O2) is still open.
- **M3 and M4:** local slices exist. These are a SQLite verification store, explicit assessments, an inbox and bounded local handoffs. M3 has no executor adapter. M4 has no live provider. Both wait for D12.
- **M5 and M6:** not started. Windows is the only desktop where the window has been run. Linux has run only under Xvfb and in containers.
- **Work plan at that date:** the waves in [OPEN-ITEMS.md](docs/OPEN-ITEMS.md).

## Status on 2026-12-15 (after iteration 3)

- **M0 met.** Both synthetic datasets and three real repositories are evaluated in Rust and compared with independent Python oracles; acceptance A01 to A05 pass (`docs/ACCEPTANCE.md`).
- **M1 met.** `capture`, `reopen`, `compare` and `visit` persist a selection and reopen it in a separate process; absent records are never filled from another revision.
- **M2 slice met, with one gap.** The read-only window shows grouped evidence, the correction overlay and historical navigation. Every keyboard step is driven by a test, and the real window runs in CI on Linux. A person has not yet walked it by keyboard and pointer (`docs/OWNER-DECISIONS.md` O2).
- **M3 to M6 not started.**

## First targets on real repositories

The [real-repository plan](docs/PLAN-REAL-REPOS.md) applied M0 and M1 to three public CC0 repositories (time-matters-paradox-studies, half-life-3 and half-life-3-demo) before the GUI; the [report](docs/IMPLEMENTATION-REPORT.md) records the result. The synthetic fixtures remain the contract layer.

## Research backlog of 2026-12-15

- R06 — historical knowledge vs retrospective corrections, late evidence, withdrawal and changed assumptions.
- R07 — compare existing UI with change-first landing view. Test discoverability and balanced graph summaries.
- R08 — real adapter state, retry, lost acknowledgment, simultaneous clients and PTY behavior.
- R09 — extension isolation, effective configuration and graceful fallback.
- R10 — LINKZ precision, missed matches, review costs, scope boundaries and cycles.
- R11 — Rust renderer feasibility, terminal reuse, Windows/Linux distribution, dependencies, memory and energy.
- R12 — reconcile results, prune redundant components and update decision records.
- R13 — review final implementation specification and release readiness. This handoff is an earlier baseline.

These are proposed investigations, not prerequisites to writing the first local importer. The separate research the owner may conduct while building PULSE remains independent. If LAMB is evaluated later, use the same fixture contract and do not couple product startup to it.
