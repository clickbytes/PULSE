# Navigation on a 50,000-row experiment

**Status: record** of 2026-12-18 · not updated

The opt-in test drives the public Navigation API on a loaded, validated synthetic budget experiment. Its CSV contains 50,000 distinct sample IDs. The full view has all rows, and a prefix view has the first 25,000. The contract is 1,125,425 bytes and the CSV 1,058,364 bytes. The fixture lives in a temporary directory. The test verifies the exact rank or explicit absence, preserves a hidden sample’s ID, and checks that Back and Forward restore both its visible and hidden states. [Benchmark](../tests/navigation_scale.rs) · [Navigation implementation](../src/command.rs)

The baseline used three serial executions on Windows with an Intel Core i5-12600K, Rust 1.99.0 and an unoptimized test build with debug symbols disabled. First workspace reads ran after fixture creation, with no attempt to clear OS caches. Single lookups use 200 samples per case. The timer surrounds Navigate::Experiment after forming the command. Repeating the same selection isolates rank resolution from history growth. These elapsed times cover core operations. Painting, allocator-wide memory use, OS cold startup and native desktop responsiveness were outside the measurement.

| Operation | Measured range across three runs |
|---|---:|
| Load validated workspace | 403–406 ms |
| Resolve first row in full view | Median 0.8–0.9 µs, p95 0.9 µs |
| Resolve row 25,000 in full view | Median 79.9–94.6 µs, p95 129.7–141.9 µs |
| Resolve last row in full view | Median 160.6–160.8 µs, p95 240.9–267.1 µs |
| Retain last-row ID as absent in prefix view | Median 80.3–80.5 µs, p95 145.1–158.2 µs |
| Build 50,000 history entries | 50.5–57.2 ms |
| Back through all entries | 8.2–8.4 ms total |
| Forward through all entries | 5.5 ms total |
| Reconcile against a newly loaded identical workspace | 8.6–9.1 ms |
| Reconcile after captured source revision changes | 16.1–16.2 ms |

History growth alternates the first two samples, then ends on an exact tail selection and a prefix view that hides it. That separates history allocation from repeated linear tail lookups. The test traverses all entries in each direction and checks final locations and history depths. An unchanged reload preserves the hidden sample. A source revision change invalidates the historical experiment locations and leaves no substitute sample selected.

After both directions have reached 50,000 entries, the test counts 21,971,505 bytes, approximately 21 MiB, from reserved history/forward slots and the owned strings present at that point. This lower bound excludes allocator overhead, the workspace and UI presentation state. Before reclamation, history and forward each retained 65,536 slots after invalidation emptied them, which was 20 MiB in reserved slots on this build. This measures container capacity. Process RSS and committed physical memory were outside the measurement.

## Reclamation at discard boundaries

The implementation trims a large forward buffer when a new location discards that branch. When reconciliation invalidates or removes entries, it trims both oversized stacks and preserves every remaining location in its original order. Stack capacity at or below 64 slots stays available for ordinary back-and-forth navigation. The trim threshold also leaves room for twice the retained entries. Back, Forward and a no-op selection leave reclamation untouched, and an unchanged refresh keeps both capacities.

Across three reruns on the same host, both empty stack capacities reached zero after source revision invalidation. The pre-invalidation lower bound remained 21,971,505 bytes. The default regression uses only four sample rows. It verifies retained study and document navigation, unchanged-refresh capacity, a small forward branch that keeps its scratch allocation, and a large discarded branch whose buffer is released.

| Follow-up operation | Measured range across three runs |
|---|---:|
| Resolve last row in full view | Median 162.0–162.8 µs, p95 168.7–189.3 µs |
| Back through all entries | 8.5–8.8 ms total |
| Forward through all entries | 5.5 ms total |
| Reconcile against a newly loaded identical workspace | 9.3–12.9 ms |
| Reconcile and release both buffers after source revision changes | 17.3–23.3 ms |

The first two unchanged reconciliations took 9.28 and 9.38 ms. The third, slower run also had a slower workspace load. These unpaired wall-clock measurements show similar typical scale and run-to-run variance. The test directly verifies that the unchanged path retains entries and capacity. The invalidation path now includes deallocation.

## Implications

- Rank lookup is linear in view position and handles a filtered-out row by scanning the selected view. The measured individual tail lookup stays below 0.3 ms at p95. Keep the existing lookup for occasional selection. If later workloads resolve many IDs in one interaction, measure reusing a per-view reverse index before adding one. Its memory must be weighed against the lookup cost.
- Long history retains meaningful memory while entries remain valid. Establish real session depths before changing which selections receive history entries. The benchmark’s 50,000 retained entries represent a stress case.
- Reconciliation of a very long history can spend close to one 60 Hz frame after source movement. Profile it inside the native F5 path and measure view installation separately from loading. In this fixture, loading the validated workspace costs much more than resolving one selection.

Run the opt-in case with the shared build target.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$build = Join-Path $env:LOCALAPPDATA 'pulse/pulse-research-build-20261218'
rtk proxy cargo test --offline --target-dir $build -j 4 -p pulse --test navigation_scale -- --ignored --nocapture --test-threads=1
```
