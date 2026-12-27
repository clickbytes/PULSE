# Initial local implementation brief · PULSE M0–M1

**Status: plan** · done: M0 and M1 (2026-12-15); left: nothing of this brief. The window came after it: [Architecture](../docs/ARCHITECTURE.md)

You are implementing the first local, reproducible investigation in the current PULSE repository. Work autonomously through M0 and M1 only. Start by inspecting the repository and existing user changes. Respect AGENTS.md. Read README.md, docs/DOMAIN.md, contracts/README.md, docs/ACCEPTANCE.md and the two fixture manifests. Look at prototypes/PULSE_SEED.html for intent. Keep the prototype intact.

## Outcome

Build a minimal Rust executable and tests. Prefer one package and small modules. Select and justify a minimal dependency set for JSON, CSV, hashing and local persistence. SQLite is the current preference. Work offline where possible. If the toolchain is unavailable, report the exact blocker and complete independent validation without inventing results.

1. Implement generic manifest discovery by path. Reject unsupported rules and escaping paths. Validate raw digest, row identity, required coverage, grid, finite arithmetic and units. Treat missing data as incomplete or invalid. Never use expected.json to compute observations.
2. Implement exp-v1 and budget-v1 as explicit bounded functions. Produce a machine-readable result listing scope, revision, rule, units, count, coverage, exceedances and source sample keys. Keep the domain claim separate from the sampled result.
3. Persist an immutable snapshot sufficient to reopen a selected sample and the version that created it in another process. Keep a distinct choice to compare against current data. Do not silently substitute a different sample when the source is missing.
4. Generate new synthetic revisions in temporary test directories. Shuffle inputs, move the anomaly to S003, introduce invalid rows, isolate duplicate local IDs across projects and verify A01–A05 at the core/CLI level. For A04 return an explicit absent-in-series response. GUI verification remains pending.
5. Provide example commands for import, inspect, capture, reopen and compare, plus a short design record, implementation report and repeatable tests. Document the command names you choose. Keep code independent of case names and paths.
6. Run formatting, tests and lint checks available in this environment. Verify at least one separate-process reopen and the negative cases. Run the package verifier for baseline files. Preserve the original handoff manifest for reference.

Do not start GUI, external agent execution, LINKZ delivery, LAMB implementation, network daemons or extension marketplaces in this task. If a separate research project exists, leave it independent. Finish with demonstrated results, exact commands, limitations and the next M2 experiment. No remote writes.
