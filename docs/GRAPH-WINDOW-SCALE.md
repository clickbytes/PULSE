# Combined graph, table, and inspector scale test

**Status: record** of 2026-12-18 · not updated

The A07/A08 window exercise generates a folder-mode solution in a disposable
directory. It creates a study containing source claims that refer to one
ambiguous alias, with independently keyed candidate claims carrying that alias.
A separate study is isolated. One explicit imported journal entry challenges
the anchor from a candidate in its final relationship page. The same two records
also have an ambiguous mention in the other direction. The fixture therefore
tests both the role distinction and the direction, even when the endpoint
pair is shared.

The default case has 3 source claims and 83 candidate claims, giving 249
logical ambiguous pairs. The opt-in case has 200 source claims and 250
candidate claims, giving 50,000 logical pairs from 450 shared endpoint
entries. The test checks the exact pair count and both directional category
counts in the projected graph before opening the window.

The harness renders the same egui PulseApp code used by the desktop window
at 650 × 950 and 1,366 × 950 logical points. It imports the journal at an
explicit cut, enters the isolated study and verifies zero relationships, and
uses the scoped Browser to open the anchor. It follows the majority category
through every graph page, verifies the bounded row count, and switches to the
table on the same last page. It opens the single challenge with Enter and
checks the exact journal entry, reason, and source and target revisions.
After switching display mode it opens the candidate’s record, confirms the
inverse ambiguity count, and inspects the same challenge from the opposite
direction.

The initial test exposed an accessibility issue in Setup. The visible
journal fields were separate from their text input accessibility names. The
passing run addresses the fields by their linked accessible names, then uses
focus and keyboard input to operate them.

Run on Windows PowerShell from the repository root.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$GraphTarget = Join-Path $env:LOCALAPPDATA 'pulse\pulse-research-build-20261218'
rtk proxy cargo test --offline -j 3 --target-dir $GraphTarget -p pulse-ui --test solution_graph_scale graph_window_scale_smoke -- --nocapture --test-threads=1
rtk proxy cargo test --offline -j 3 --target-dir $GraphTarget -p pulse-ui --test solution_graph_scale graph_window_scale_50k -- --ignored --nocapture --test-threads=1
```

The timings are unoptimized test-profile wall time. Open includes initial
egui frames and waiting for background load. Journal time includes opening
Setup, keyboard editing, and waiting for the imported cut. Paging and
inspector times include the associated AccessKit queries and frame settling.
These measurements describe a headless egui viewport exercise and do not
isolate render cost, prove native OS compositor or accessibility behavior,
or characterize a different corpus. Each width is exercised once per case.

## Windows observations

The host was Windows 10 IoT Enterprise LTSC 10.0.19044 with an Intel Core
i5-12600K (10 cores, 16 logical processors). The smoke completed in 5.74
seconds and the opt-in run in 104.41 seconds after compilation. All page and
inspector assertions passed. Fixture generation plus the count checks took
57.89 ms for the smoke and 241.56 ms for 50,000 pairs.

| Fixture | Width | Open, ms | Journal, ms | Next actions | Page traversal, ms | Inspector flow, ms |
|---|---:|---:|---:|---:|---:|---:|
| 249 pairs | 650 | 336 | 727 | 2 | 175 | 298 |
| 249 pairs | 1,366 | 367 | 771 | 2 | 183 | 323 |
| 50,000 pairs | 650 | 669 | 1,683 | 6 | 1,243 | 783 |
| 50,000 pairs | 1,366 | 6,510 | 15,421 | 6 | 25,915 | 11,842 |

Other Rust compilation processes were active during the wide 50,000-pair
case. The single-run wall timings therefore cannot establish a difference
between widths or identify a rendering bottleneck.

A second execution used the already built test executable directly. It
passed in 59.47 seconds end to end. Fixture generation and count checks took
213.32 ms. Other Rust compiler processes still ran alongside it, so the two
widths remain incomparable as performance samples.

| Width | Open, ms | Journal, ms | Next actions | Page traversal, ms | Inspector flow, ms |
|---|---:|---:|---:|---:|---:|
| 650 | 511 | 1,521 | 6 | 1,259 | 782 |
| 1,366 | 549 | 10,693 | 6 | 10,730 | 6,667 |
