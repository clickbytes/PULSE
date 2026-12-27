# Local inbox and editorial ledger scale

**Status: record** of 2026-12-18 · not updated

The benchmark uses a fresh temporary SQLite database for each size. It queues,
runs, proposes, and accepts independent logical checks of the bundled synthetic
A-02 measurement. Every accepted occurrence has its own task, attempt, finding,
and assessment IDs. Each database starts with 100, 500, or 1,000 Link events and
the same number of corrections on the first link’s chain. All state is
constructed through the public command APIs. The timed database has no handoffs.

Each case takes seven serial samples after setup. One sample reads a validated
snapshot from an already open read-only connection, projects it, and averages
512 in-memory exact editorial row lookups. A writable connection then appends
one Link and one Correct, and resubmits that exact Correct with no workspace.
Fresh append measurements include the transaction and commit. The next sample
sees both appended events. The test checks counts, sequence and exact historical
identity. After timing, it damages a checksum in the disposable database and
asserts that both the inbox read and fresh append fail while the event count stays
unchanged. The small default smoke test uses the same protocol.

Run from the repository root in PowerShell.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$InboxScaleTarget = Join-Path $env:LOCALAPPDATA 'pulse\pulse-research-build-20261218'
rtk proxy cargo test --release --offline -j 3 --target-dir $InboxScaleTarget --test verification_inbox_scale
rtk proxy cargo test --release --offline -j 3 --target-dir $InboxScaleTarget --test verification_inbox_scale -- --ignored --nocapture --test-threads=1
```

The measurement host runs Windows 10 IoT Enterprise LTSC 10.0.19044 with an
Intel Core i5-12600K (10 cores, 16 logical processors), 127.8 GiB reported
physical memory, and Rust 1.99.0. These are warm-cache timings from one process
with serial database transactions. A maximum of seven observations can expose a
slow sample but cannot estimate a high percentile. The fixture shares one
frozen measurement target across independent occurrences. Results do not cover
large frozen experiment inputs, mixed-scope stores, handoff ancestry, cold
start, concurrent writes, UI rendering, or other systems.

## Baseline release results

Each timing cell shows the median and the observed minimum–maximum.
The benchmark took 134.98 seconds end to end after compilation. The release
smoke test passed in 0.22 seconds.

| Metric | 100 links + 100 corrections | 500 links + 500 corrections | 1,000 links + 1,000 corrections |
|---|---:|---:|---:|
| Initial SQLite size, bytes | 847,872 | 3,878,912 | 7,684,096 |
| Setup, seconds | 3.360 | 32.511 | 96.968 |
| Snapshot read, ms | 3.081 (2.972–3.133) | 27.177 (25.684–28.001) | 54.565 (53.842–58.457) |
| Projection, ms | 0.412 (0.388–0.567) | 2.861 (2.493–3.087) | 5.870 (5.149–6.723) |
| Exact row lookup, µs | 1.239 (1.227–1.259) | 1.874 (1.826–1.894) | 1.906 (1.850–1.958) |
| Fresh Link, ms | 7.143 (6.774–7.428) | 27.282 (26.459–28.538) | 51.301 (49.632–57.229) |
| Fresh Correct, ms | 6.347 (5.873–7.326) | 27.017 (26.310–29.852) | 48.991 (48.441–124.981) |
| Exact Correct replay, ms | 0.156 (0.127–0.171) | 0.217 (0.196–0.246) | 0.277 (0.242–0.290) |

Between 500 and 1,000 roots, snapshot and fresh append medians roughly doubled.
Snapshot reading consumed about nine times the projection time at the largest
size. The timed row lookup remained near two microseconds. One fresh Correct
took about 125 ms. The protocol cannot isolate whether that sample was limited
by database synchronization, process scheduling, or another cause.

## Same-transaction task reuse and cached statements

The inbox now uses the tasks it already decoded and validated in the same SQLite
read transaction when an editorial Link names an exact task. It still validates
the store, scope, accepted attempt, frozen observation, and claim pin for every
root. A missing lookup calls the original scoped loader. Both paths use the
same recording-sequence and transition checks. Task and event reads reuse
prepared SQL statements. Each fresh write still preflights the full scope and
an exact replay still checks its original acceptance.

The follow-up used the same optimized profile and timed protocol. Cells show
the median and observed minimum–maximum. The release smoke passed in 0.27
seconds and the opt-in run took 124.99 seconds after compilation.

| Metric | 100 links + 100 corrections | 500 links + 500 corrections | 1,000 links + 1,000 corrections |
|---|---:|---:|---:|
| Initial SQLite size, bytes | 847,872 | 3,878,912 | 7,684,096 |
| Setup, seconds | 4.077 | 31.451 | 87.398 |
| Snapshot read, ms | 2.340 (2.280–2.519) | 21.546 (19.207–22.882) | 35.092 (34.315–38.682) |
| Projection, ms | 0.437 (0.408–0.472) | 3.348 (3.001–3.961) | 5.593 (5.168–6.332) |
| Exact row lookup, µs | 1.363 (1.332–1.458) | 2.138 (2.014–2.301) | 1.978 (1.900–2.207) |
| Fresh Link, ms | 6.957 (6.747–7.160) | 30.778 (27.495–49.251) | 42.778 (41.585–43.916) |
| Fresh Correct, ms | 6.382 (5.715–7.295) | 26.597 (26.444–27.694) | 43.041 (42.254–43.827) |
| Exact Correct replay, ms | 0.143 (0.139–0.190) | 0.280 (0.268–0.298) | 0.229 (0.210–0.286) |

Median snapshot time fell by 24%, 21%, and 36% across the three sizes. The
largest case also showed lower write medians, but the differences at smaller
sizes were mixed. This run measures the combined changes and cannot attribute
the gains to either change alone. The tests separately mutate the accepted
assessment behind the first and last Link roots and remove a referenced task
from the temporary database. The inbox and standalone editorial read report
the same errors, and the original checksum and write refusal tests still
pass.

## Validation work as history grows

Each fresh append folds every existing event in its exact scope under the
write transaction. The fold checks recording sequence, event checksums and
identity, claim and acceptance integrity at each Link root, and transition
continuity. Building the ledger through individual appends consequently scans
a quadratic number of prior events. A snapshot folds once and materializes
history, and also reads validated tasks. Current exact replay checks the stored
command and its accepted root. Current navigation looks up one selected
record in the projected index and recomputes that record’s fingerprint.

1. Measure repeated task decoding during standalone history and append. A
   transaction-local cache keyed by exact task ID could help when several links
   reference distinct attempts of one task. The current benchmark uses
   independent task IDs and does not model that reuse.
2. Measure repeated target matching in projection. If matching a mounted
   workspace by exact input hash is significant, memoize the result per
   projection without sharing row, attempt, or decision identity.
3. Before considering a sustained high-write workflow, profile event decode and
   checksum time versus accepted-task validation. Any fold optimization must
   retain verification of the full scoped event sequence and all referenced
   accepted occurrences in the same transaction. A tail-only check, stored
   count, or cached head cannot detect historical edits. Benchmark a corruption
   near the beginning and near the latest event before adopting an alternative.
