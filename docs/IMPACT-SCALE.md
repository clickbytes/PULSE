# Solution input impact at scale

**Status: record** of 2026-12-18 · not updated

The in-memory fixture changes every stamp in a 12,288-file inventory. Its 259 studies declare 519 bindings, including 256 distinct roots, a lookalike sibling prefix, a duplicate nested scope within one study, and two shared scopes. Both implementations report 36,864 reasons in sorted order. The test also checks role-only binding changes and both repository availability transitions against the same large inventory. Those checks run outside the timed section. [Fixture and assertions](../tests/solution_impact.rs)

```powershell
rtk proxy cargo test --test solution_impact -- --include-ignored --nocapture --test-threads=1
```

Base `74fb9ce` plus the test and, for the later run, the impact optimization. Windows 10 IoT Enterprise LTSC 10.0.19044, Intel Core i5-12600K, 128 GiB RAM, Rust 1.99.0 `x86_64-pc-windows-msvc`, unoptimized Cargo test profile. Eleven calls to `Workspace::changes` per run, with nearest-rank percentiles. The p95 is the maximum at this sample size. Timing includes parsing and validating the previous manifest and building the complete impact output. Fixture generation, file scanning, hashing, SQLite, Git, UI, and CLI JSON serialization are outside the timed section.

| Implementation | Min | Median | p95 |
|---|---:|---:|---:|
| Scan all changed paths for each binding | 151.280 ms | 152.054 ms | 158.498 ms |
| Merge inventories and look up sorted prefix ranges | 39.535 ms | 40.115 ms | 44.818 ms |

The changed-file merge visits each sorted inventory in one pass. Each distinct study scope finds its matching range with binary search using the root and a slash, preserving component boundaries. The root `.` consumes the whole sorted vector. Role is retained for binding-change detection. Overlapping scopes still contribute the union of input reasons. An availability transition produces one repository reason for each bound study, including an otherwise disjoint study whose input availability depends on the same repository.

In the earlier implementation, attribution visited the changed paths for each old and new binding, even when most scopes did not intersect. The current implementation does logarithmic range lookup per distinct restricted scope, then processes matches. Output size and deduplication still cost time, especially when many studies cover the same inventory. The measured median improved 3.8× on this fixture. The test profile and one fixture do not establish release latency, memory demand, or a supported upper bound.
