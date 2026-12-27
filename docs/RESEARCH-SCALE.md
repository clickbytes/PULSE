# Git-free solution scale

**Status: record** of 2026-12-18 · not updated

The opt-in test generated 10,000 Markdown claim files totaling 730,490 bytes. A second solution mapped 64 additional one-file folders containing the same claim alias. Exactly 256 documents referred to the overloaded alias, producing 16,384 extra candidate targets. Both cases used the same generated main folder. No real research data, Git process, UI, network, or provider was involved. [Synthetic test](../tests/solution_scale.rs)

Run from the repository root.

```powershell
rtk proxy cargo test --test solution_scale -- --ignored --nocapture --test-threads=1
```

Measurement at base `2b4dec5` plus the current working tree and the new benchmark. Windows 10 IoT Enterprise LTSC 10.0.19044, Intel Core i5-12600K (10 cores, 16 logical processors), approximately 128 GiB RAM. Rust 1.99.0, `x86_64-pc-windows-msvc`, unoptimized Cargo test profile. The target was on D: (exFAT) and the generated files were under the system temporary folder on C: (NTFS). Measurements are elapsed times taken inside the test, excluding fixture generation and compilation. Other work was running on the machine. The first loads omit in-process caches, while OS file caches were already affected by fixture creation and the scenarios ran in order. Physical cold-start I/O remains unmeasured.

| Operation | Unique aliases median / p95 | Bounded ambiguity median / p95 |
|---|---:|---:|
| First solution load, 1 observation | 2,511.201 ms | 2,155.656 ms |
| Subsequent loads, 3 per case | 2,239.561 / 2,410.814 ms | 2,503.953 / 2,597.540 ms |
| Alternating case-insensitive search hit and miss, 30 per case | 3.346 / 5.819 ms | 5.435 / 6.268 ms |
| Relationship index build from loaded solution, 9 per case | 67.115 / 82.019 ms | 109.301 / 128.826 ms |
| 1,000 bounded neighborhood queries, 9 batches per case | 0.769 / 1.468 ms | 1.601 / 1.794 ms |

Percentiles use nearest rank. At three and nine observations the reported p95 is the maximum. Search maxima were 5.962 ms and 6.501 ms. The relationship query repeatedly reused one already indexed endpoint, covering the latency of category counts and bounded pages for that endpoint. It leaves broad multi-document browsing and UI responsiveness unmeasured. The run passed all identity and count assertions in 23.40 s.

The projection held 9,999 and 26,383 resolved mention targets, using at least 569,943 and 1,550,679 bytes for target strings and their owned buffers. The relationship index then held 19,999 and 36,447 edges, with at least 4,799,760 and 8,747,280 bytes in the edge structs. Those lower bounds omit several allocations, including endpoint string buffers in edge structs, adjacency entries, map and allocator overhead, and the rest of the solution. A separate PowerShell observer sampled the child by process name at 200 ms intervals. It observed a peak working set of 87,793,664 bytes and a largest sampled private allocation of 97,705,984 bytes across the whole run. These figures include test setup and both cases. They cannot isolate memory by code path.

## Shared ambiguous aliases

The solution now stores each ambiguous alias once per study, with its source mentions and target documents indexed in both directions. Graph and table pages report the full number of logical candidate pairs. Each page constructs only its visible rows. Ambiguous pages are ordered by scoped alias, then by the other endpoint key. A missing alias has an explicit status in the document and does not create an edge to an unavailable endpoint. The serialized document link now carries a `status` of `missing`, `resolved` (with a key), or `ambiguous` (with an exact candidate count). Candidate endpoints are available through the existing paged relationship query.

The same adversarial fixture kept 36,447 logical edges. The index stored 19,807 ordinary edges and 321 shared ambiguous endpoint entries (256 sources and 65 targets), in place of 16,640 materialized ambiguous pairs. The ordinary edge structs occupy at least 4,753,680 bytes, before counting shared endpoint entries and their buffers. The before/after counts compare equivalent logical neighborhoods. Small active tests varied source count and candidate count independently and checked exact counts, stable page order without duplicate targets, inverse pages, a page across two aliases and an unresolved identifier.

The post-change run used the same Windows benchmark and dev toolchain. It invoked the debug executable directly after workspace compilation completed, while workspace tests were also running.

```powershell
rtk proxy .\target\debug\deps\solution_scale-1ef452a18cbfa78f.exe --ignored --nocapture --test-threads=1
```

| Operation | Unique aliases median / p95 | Bounded ambiguity median / p95 |
|---|---:|---:|
| First solution load, 1 observation | 2,372.405 ms | 5,439.060 ms |
| Subsequent loads, 3 per case | 2,049.203 / 6,050.585 ms | 6,039.639 / 6,064.143 ms |
| Alternating case-insensitive search hit and miss, 30 per case | 5.800 / 7.997 ms | 6.270 / 14.170 ms |
| Relationship index build from loaded solution, 9 per case | 120.192 / 151.886 ms | 104.813 / 118.203 ms |
| 1,000 bounded neighborhood queries, 9 batches per case | 2.233 / 2.623 ms | 12.608 / 22.734 ms |

The run completed in 41.83 s with an observed peak working set of 74,285,056 bytes and largest sampled private allocation of 77,438,976 bytes. Load and search timing varied with host activity, including in the unchanged search, so the latency comparison does not isolate a speedup or quantify a regression. The former index returned references to prebuilt candidate edges. The new index constructs page-sized edge rows on demand, so the higher observed neighborhood cost is consistent with the change. The measured median batch corresponds to roughly 13 µs per bounded ambiguous query. The exact storage counts establish the improvement independently of host timing.

## What bounds the next implementation

1. **Alias pages.** The previous index needed storage proportional to *M × K* for *M* references and *K* candidate documents. The shared representation needs storage proportional to *M + K*. A query skips earlier buckets by their counts and creates at most the configured page limit of candidate edges. Queries still copy the endpoint and revision strings for the visible ambiguous rows. If profiling identifies that as significant, pass borrowed endpoint views to the table and graph while retaining the same counts and serialized edge fields.
2. **Search.** Each nonempty query scans the in-scope documents, allocating a lowercase key and, when needed, a lowercase body. An allocation-free ASCII match covers the current fixture. Preserve current Unicode lowercase semantics with a fallback and add multilingual regression queries. If repeated long-body queries still dominate, benchmark a bounded, revision-keyed folded-text cache against the ASCII fast path before choosing an index. Cache budgets must include encoded text size and evict by source revision.
3. **Load.** The folder reader walks and hashes the inventory twice to detect concurrent edits. At this scale, the end-to-end load is measured in seconds and an index build in tens of milliseconds. Preserve exact-content verification. Profile enumeration, file open/read, hashing, parser and alias stages separately before using file metadata for an incremental path. A metadata cache can prioritize work and reuse already verified content. Pinning a reproducible snapshot still requires content verification.

The benchmark intentionally caps fan-out. It establishes a Windows debug-profile baseline for these generated inputs. Release timing, Linux, large Markdown bodies, hostile memory limits, GUI frame delays and the maximum supported dataset size are separate measurements.
