# Research debugger delivery log

Owner request of 2026-12-18 in Warsaw. Six-hour session, 2026-12-17 23:53 UTC to 2026-12-18 05:53 UTC. Work on branch `iter/research-debugger-20261218` based on `iter/it4-debt`. The two independent workers use Sol 6.2 low. The lead integrates, reviews and exercises the product. Human usability, release, merging and live providers remain separate from this work.

## Work graph

| Order | Question | Exit evidence |
|---|---|---|
| I1 | Which original requirements have evidence today? | Traceability matrix, verified contradictions, explicit unknowns |
| I2 | What can the two interfaces share? | Composed primitives in both, regression checks |
| I3 | Can a researcher navigate across repositories without losing context? | Same document, source revision and selection on return, keyboard test |
| I4 | What changed since the last confirmed visit? | Explicit acknowledgement, review list at startup, scoped impact without false alerts |
| I5 | Why was a conclusion challenged? | Traceable input, assessment and history with delayed evidence |
| I6 | How can the user discover hidden and competing relationships? | A07 reconciliation and A08 adversarial counts with table and graph |
| I7 | Can a measurement be followed between views? | Stable sample identity, visible missing data, comparable units |
| I8 | Can a second process recover the exact context? | A03 and A14 recovery and integrity checks |
| I9 | What makes verification reproducible? | Frozen local check, durable transitions, explicit review and failure tests |
| I10 | What can be handed to another project? | Bounded local proposal, provenance and recipient checks, no live submission |

I1 informs all work. I2 and I3 can proceed alongside the I4 core. Scope and provenance feed I5–I8. I9 relies on replay, and I10 relies on explicit decisions. This is a prioritized work list, not a declaration that all gates have passed.

## Checkpoints (UTC)

- 23:53. Started from aaedc94 plus the prior UI and research solution implementation. Git identity helper passed for clickbytes. Preserved unrelated untracked files. Published the prior work as b807a99 on the new branch. No change to upstream branches.
- 23:54. Initial inspection found that the solution comparison calls all studies using a changed repository affected, even for disjoint roots. Predict a false alert with sibling roots and a missed change when only the binding role changes. Test those cases before changing the comparison. The first independent audit also found a gap between synthetic sample replay and the separate-process check. Keep those claims separate.
