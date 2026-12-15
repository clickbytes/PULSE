# Delivery order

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

## First targets on real repositories

The proposed [real-repository plan](docs/PLAN-REAL-REPOS.md) applies M0 and M1 to three public CC0 repositories (time-matters-paradox-studies, half-life-3 and half-life-3-demo) before the GUI. The synthetic fixtures remain the contract layer.

## Open research backlog

- R06 — historical knowledge vs retrospective corrections, late evidence, withdrawal and changed assumptions.
- R07 — compare existing UI with change-first landing view. Test discoverability and balanced graph summaries.
- R08 — real adapter state, retry, lost acknowledgment, simultaneous clients and PTY behavior.
- R09 — extension isolation, effective configuration and graceful fallback.
- R10 — LINKZ precision, missed matches, review costs, scope boundaries and cycles.
- R11 — Rust renderer feasibility, terminal reuse, Windows/Linux distribution, dependencies, memory and energy.
- R12 — reconcile results, prune redundant components and update decision records.
- R13 — review final implementation specification and release readiness. This handoff is an earlier baseline.

These are proposed investigations, not prerequisites to writing the first local importer. The separate research the owner may conduct while building PULSE remains independent. If LAMB is evaluated later, use the same fixture contract and do not couple product startup to it.
