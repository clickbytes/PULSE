# Cost of comparing one retained document

**Status: record** of 2026-12-18 · not updated

The original window comparison mounted the entire prior workspace while
keeping the live workspace resident. With the mixed synthetic folder
workload, it took 907–908 ms until the comparison became visible. The
sampled private-memory peak was about 30 MiB above the settled phase. Those
measurements include source checks, parsing, experiment and relationship
projection, the bounded diff, and egui frame work. They do not identify
the cost of any one stage. [Window workload](WINDOW-WORKLOAD.md)

## What the narrower read preserves

The selected-document entry point reads a single prior receipt and validates
its complete manifest, repository inventories, path bindings, revision hashes,
and saved selector. The caller chooses any prior mapping from that same
validated receipt. The result carries the original receipt session and the
existing comparison format. It cannot be used as a mounted workspace.

The optimized branch applies to retained receipts whose captured sources use
the Folder provider and whose original selection is either empty or a document.
It still verifies every captured blob across every repository using the same
file stamp rules. A failed blob invalidates its repository just as in full
replay, even if a different file from that repository was requested. Damage
to an unrelated repository remains an unavailable source and does not
become a false deletion or change in the selected document.

The reader keeps text for at most the requested document and the original
saved document, each with its exact scoped key. It uses their parsed fields
and data bindings to request only their linked measurement files, which are
checked again against the captured stamp. Text and measurement parsing use
the normal decoder and 4 MiB preview rule. The original saved sample is
validated even when the comparison selects another document. Exact sample
absence and null values, unbound paths, unavailable inputs and incomparable
measurements retain their existing meanings. No aliases, derived statistics,
experiments or relationship graph are built for the prior side.

An unretained, Git-backed, or experiment-selected prior receipt continues
through full replay. For example, Git inventory metadata can be present
when a preview blob is unreadable. Full replay keeps that repository-level
failure behavior. Retained Folder replay uses the archive even when a
newer mapped source is reachable. A linked measurement that changes after
the integrity walk fails its stamp recheck and remains unavailable.

Do not treat a previous successful comparison as a fresh archive integrity
check. The narrower reader reuses the captured receipt and verified source
state only within the operation. Later requests reread the receipt and blobs.
No modification-time shortcuts or shared cross-workspace text cache are used.
[Comparison core](../src/solution/compare.rs) ·
[Retained path](../src/solution/compare/retained.rs) ·
[Source reader](../src/solution/source.rs)

## Equivalence and measurement

The paired tests compare the serialized results from full prior replay and
the narrowed entry point. They cover same-alias records within one study’s
separate binding roots, rejection of overlapping bindings, exact older and
current pins, changed series, null versus absent rows, missing retained
blobs in unselected and selected repositories, an invalid original saved
sample, corrupt inventory metadata, and the full-replay fallback modes.
[Equivalence tests](../tests/solution_compare_fast.rs)

The opt-in core timing uses a retained synthetic folder archive with around
16.8 MiB of Markdown, the same exact sample in both comparators, and seven
warm runs of each comparator in alternating order. Both implementations
produce the same result before and during the run. The timer includes source
verification and diff calculation and excludes JSON output. The fixture
does not recreate the experiment data or frames of the mixed UI benchmark.

On Windows 10 IoT Enterprise LTSC 10.0.19044 with an Intel Core i5-12600K
and Rust 1.99.0, the prebuilt unoptimized test generated 16,843,840 bytes
of Markdown. Seven reads produced a median of 703.89 ms for full replay
and 224.24 ms for the narrowed read, about 68% less time. The observed
minimum–maximum ranges were 691.59–1,863.64 ms and 210.19–752.98 ms.
The ranges overlap and the test does not estimate a tail percentile or
isolate disk, parsing and scheduling costs. The full benchmark, including
fixture preparation and correspondence checks, took 14.00 seconds.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$CompareTarget = Join-Path $env:LOCALAPPDATA 'pulse\pulse-research-build-20261218'
rtk proxy cargo test --offline -j 3 --target-dir $CompareTarget --test solution_compare_fast
rtk proxy cargo test --offline -j 3 --target-dir $CompareTarget --test solution_compare_fast retained_compare_warm_timing -- --ignored --nocapture --test-threads=1
```
