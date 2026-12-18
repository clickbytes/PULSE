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
- 23:55. A server restart interrupted both workers. Resumed with the same model and two roles under the names trace and components. The project and branch were intact. Both predicted impact failures reproduced in tests/solution_impact.rs before the fix.
- 23:59. Published 70c928c, a7c5c7a, d4eb39b and 000a28b. Tests cover two distinct roots, alias collisions, role-only changes, separate-process sample recovery, interrupted reservation, concurrent archive writers and shared widget behavior. The lead reviewed the worker changes and reran the core replay and impact tests. The components worker independently reviewed the impact logic and requested assertions for each reason. Added those assertions. The archive reservation requires hard link support. Recovery uses a new output name after an interrupted reservation. A process kill at each write boundary and actual power loss are unverified.
- 00:00. I3 navigation and I4 confirmed visits are in integration. The visit test restores serialized preferences and rejects a replaced receipt after repeated refreshes. I6 starts with a bounded relationship index and a 50,000-neighbor test before any renderer. Next review the navigation and UI behavior, then exercise the combined workspace. The six-hour deadline remains 05:53:23 UTC.
- 00:03. First priority review. Published through 2b4dec5. Windows workspace run during integration with `cargo test --workspace --target-dir target/solution-build --no-fail-fast` (debug symbols and incremental compilation disabled) passed 405 tests, one screenshot case ignored. The initial focused document batch had one deadline miss under contention. Serial rerun passed all 28 targeted cases. Scope-aware back/forward and typed relationship indexing justify moving to I5–I7. Keep real usability and scale tests open.
- 00:10. I5 history separates recording sequence from occurrence time. I6 renders the relationship counts from a shared core and I7 links a plot with the keyboard sample table. I9 uses bundled SQLite via rusqlite for local atomic updates, with the same version on both target platforms and no service. The selected-sample CLI round trip passed across processes. Review of the UI found a risk of using another task when switching databases. Guard interactive writes with a frozen input hash inside the write transaction. I10 is limited to explicit local transfers, with no external service.
- 00:20. Second combined Windows run passed 424 tests, with two ignored. The keyboard matrix uses logical egui sizes at six display and scaling combinations. The focus defect reproduced before the fix. Physical scaling remains open. Retained copies now use verified file creation with no hard links for blobs. Both NTFS and exFAT passed on this host. See RESEARCH-SCALE.md for the 10k baseline. The next risks are repeated UI scans on idle frames and quadratic storage of ambiguous aliases. Keep exact counts and bound visible rows. Local consent tests remain in progress.
- 00:30. The I6 shared alias index preserves 36,447 logical edges at 10k documents. See RESEARCH-SCALE.md. Targeted UI checks confirmed alias paging and automatic search invalidation. The first review test identified an unnamed manifest editor. After connecting its accessible label the complete test passed. Review edges now require all exact inputs. The A10/A12 local crash exercise in VERIFICATION-RECOVERY.md passed across eight aborts. New priorities are source/database separation, validating retained bytes even with live mappings, and a complete local A16 restart. Reproduced an unsafe mapped-folder DB location using a temporary copy. Audit physical scaling separately.
