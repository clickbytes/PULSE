# Mixed research window workload

**Status: record** of 2026-12-18 · not updated

The opt-in Windows workload drives a fresh headless PulseApp through research actions, with a second process sampling the window process by PID. It covers the whole-state peaks identified in the [research workflow review](RESEARCH-NEXT.md).

The parent creates a disposable folder solution, a retained prior receipt, and an external SQLite database before running the measured child. The child uses the ordinary Browser, document view, Setup and Checks surfaces. The generated inputs contain 160 long Markdown claims, 6,000 signed experiment samples shared by 24 views, and 320 verification tasks. The verification fixture includes 160 queued tasks, 80 pending reviews, 80 accepted findings and 40 editorial links on accepted findings. Each phase checks for the expected visible result, including one exact body match, the chosen sample in all 24 views, a real document difference and the expected inbox counts.

The phase timer starts when the input is queued and ends when the expected AccessKit label can be queried. The slowest active harness step records headless main-thread work during that interval. Sixteen later idle steps give settled step timings. The sampler uses Windows process working set and private bytes. The table reports sampled private peaks and retained private bytes near the end of each phase, plus the OS lifetime working-set peak. A sampled peak can miss transients between reads. Activity between timed actions can contribute to the lifetime peak or to memory retained in the next phase.

The child runs the test build and a logical 1440 × 960 viewport. Step timings include harness and accessibility work. They cover neither native compositor frames nor human input latency. The parent prepares the fixture before measurement, so file reads can benefit from OS cache. The test deliberately reuses one open workspace and proceeds through multiple panels, so later memory includes what earlier actions retained. Claims, measurements, opinions and tasks are synthetic and use no real research records.

## Reproduce

Run the [workload suite](../ui/tests/solution_workload.rs) on Windows. The normal suite leaves both workload test cases ignored. Allow about 20 seconds per run after compilation.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$workloadBuild = Join-Path $env:LOCALAPPDATA 'pulse/pulse-research-build-20261218'
rtk proxy cargo test --offline --target-dir $workloadBuild -j 3 -p pulse-ui --test solution_workload -- --ignored --exact measure_mixed_research_window_workload --nocapture --test-threads=1
```

## Two serial runs

Measured on Windows 10 19044, Intel Core i5-12600K, Rust 1.99.0 MSVC, base `15a0720` with local iteration changes. No concurrent Cargo build was scheduled during these runs. Each run spawned a fresh window process. The fixture contained 16,846,543 Markdown bytes. The table shows ranges across the two runs, rounded to the displayed precision. Idle median describes the median within each run. Lifetime working-set peak can carry over from earlier phases.

| Phase | Visible ms | Slowest step ms | Idle median ms | Retained private MiB | Sampled peak private MiB | Lifetime peak working set MiB |
|---|---:|---:|---:|---:|---:|---:|
| Unmounted | 0.6 | 0.6 | 0.8 | 2.2 | 2.2–2.3 | 19.9–20.2 |
| Load workspace | 1,161–1,212 | 76–77 | 4.0–4.1 | 34.7–34.9 | 37.5–39.5 | 54.3–54.5 |
| First body query | 72–78 | 72–78 | 1.7–1.8 | 34.7–34.9 | 34.7–34.9 | 54.3–54.5 |
| First exact sample query | 103 | 102–103 | 2.7 | 35.2–36.3 | 35.2–36.3 | 54.3–54.5 |
| Sample query with built index | 59 | 59 | 2.6–2.7 | 35.2–36.3 | 35.2–36.3 | 54.3–54.5 |
| Open long document | 51 | 42 | 9.2–9.4 | 37.2 | 37.2 | 54.3–54.5 |
| Compare retained revision | 907–908 | 33–35 | 9.9–10.2 | 41.0–41.2 | 70.2–71.8 | 87.0–87.1 |
| Load Checks | 63–67 | 43–46 | 7.3 | 40.0–43.0 | 40.0–43.0 | 87.0–87.1 |
| Load Editorial history | 225–234 | 76–81 | 35.0–36.2 | 59.6–60.6 | 63.0 | 87.0–87.1 |
| Load Inbox | 339–343 | 75–77 | 4.3–4.5 | 62.4–63.3 | 74.9 | 92.3–92.5 |

## Priorities supported by the workload

1. Move body search off the frame path and discard obsolete responses by workspace identity, scope and query. Browser search folds the full body to lowercase for candidate documents on every newly submitted query. Both sample searches also run this body search, so their difference cannot isolate the membership index build. Remeasure exact result counts, Unicode matching, cancellation and scoped Back/Forward before deciding whether a persistent body index warrants its additional memory. [Projection search](../src/solution/projection.rs) · [Browser search](../ui/src/solution/lists.rs)
2. Bound rendered previews in Editorial history and keep the exact statement available through an explicit detail action. The benchmark deliberately puts the entire long prose under `Statement`, with 40 active links to the same claim. Active rows each render the statement, making this a stress case for per-row text layout and repeated provenance. Verify against short statements and more distinct claims before attributing the retained memory increase to a single cause. The document view's sustained 9–10 ms steps also justify measuring section virtualization while checking reading order and text access. [Editorial actions](../ui/src/solution/editorial/compose.rs) · [Document view](../ui/src/solution/board/document.rs)
3. Measure a selected-document Compare path that validates exact retained identity and projects only the required content. Compare currently mounts the prior workspace while the live solution remains resident. Its sampled private peak is roughly 30 MiB above the settled phase. Inbox reaches a higher process-wide peak after Checks and History were loaded, with low settled frame cost. Profile isolated versus stacked desk reads before changing snapshot ownership or sharing. [Compare](../ui/src/solution/comparison.rs) · [Inbox read model](../src/verification/inbox.rs)

The fixture uses local folders and retained data. It does not characterize Git, cold filesystem cache, native rendering or a production latency budget. The peak and retained differences reflect the whole process, including allocator behavior and previous panels.

## Follow-up with asynchronous Browser search and compact Editorial previews

The same fixture and process method were run twice after the changes. Small Browser requests still complete inline. Larger requests run one at a time in a worker and publish only to the same mounted workspace, scope and query. While waiting, the Browser keeps the search control available and clears results for older requests. Exact sample search checks membership in the matching experiment's views without retaining an all-sample index. The follow-up also includes compact active-link statements in Editorial history.

| Phase | Visible before / after ms | Slowest step before / after ms | Idle median before / after ms | Retained private before / after MiB |
|---|---:|---:|---:|---:|
| First body query | 72–78 / 75–76 | 72–78 / 18–19 | 1.7–1.8 / 1.8–1.9 | 34.7–34.9 / 34.3–35.4 |
| First exact sample query | 103 / 66–68 | 102–103 / 9–11 | 2.7 / 2.7–2.8 | 35.2–36.3 / 34.3–35.4 |
| Second exact sample query | 59 / 76–78 | 59 / 12 | 2.6–2.7 / 2.7–2.9 | 35.2–36.3 / 34.3–35.4 |
| Open long document | 51 / 53–54 | 42 / 44–45 | 9.2–9.4 / 9.5–10.2 | 37.2 / 35.4–36.1 |
| Compare retained revision | 907–908 / 916–928 | 33–35 / 33 | 9.9–10.2 / 10.0 | 41.0–41.2 / 38.8–40.4 |
| Load Editorial history | 225–234 / 217–227 | 76–81 / 63–69 | 35.0–36.2 / 15.8 | 59.6–60.6 / 49.4–49.8 |
| Load Inbox | 339–343 / 444–450 | 75–77 / 46–50 | 4.3–4.5 / 4.8–12.6 | 62.4–63.3 / 62.1–62.6 |

Moving search off the frame path reduced the longest measured search step by roughly four to eleven times. The worker and polling path add visible time to a repeated exact sample query compared with the earlier precomputed index. First exact lookup completed sooner and all 24 matching views remained reachable. The Editorial preview change reduced settled frame cost and retained private bytes at the History phase for the deliberately long statements. The two combined runs peaked at 85.2–85.4 MiB working set, during Compare. Inbox appeared later and its settled cost varied. The combined workload cannot isolate an Inbox regression or assign the process-wide peak reduction to either change. The next measurement can isolate Inbox and Compare reads, including runs where neither Checks nor Editorial is mounted.

## Isolating Inbox review-point cost

Replace `measure_mixed_research_window_workload` in the command above with `measure_inbox_cut_cost`. This trial reuses the same generated DB, with 40 long-statement links and 320 verification tasks, without opening a window. It warms a read-only connection and takes seven paired observations. Each observation measures reading and projecting the Inbox, generating a latest review point and comparing the existing full-prefix point against the same snapshot. The comparisons use links marked inconclusive, so the final stage includes validating the full prefix and reconstructing its chains while producing zero challenge rows. It excludes drawing, UI worker scheduling and the Windows sampling process.

The comparison only needs to hash the saved prefix if a review point already matches the loaded scope and store. Compare those identities directly and keep the latest-point digest generation on the explicit Set review point action. A loaded snapshot supplies the exact sequence and events the operator reviewed, even if the store appends later. Neither setting a point nor profiling the prefix changes the Inbox work and decision counts.

One first run passed and spent 49.5 s preparing the fixture and collecting the seven observations. Other builds were active in the adjacent window, and the per-stage wall times were much higher than the earlier whole-window observations, so treat this as a contention-affected attribution run.

| Stage | Min / median / max ms |
|---|---:|
| Read local snapshot | 809 / 881 / 1,054 |
| Project Inbox | 656 / 676 / 864 |
| Generate latest cut | 628 / 702 / 845 |
| Validate and compare matching full prefix | 607 / 683 / 853 |

The direct rerun after the other Pulse measurement finished took 26.8 s end to end. It confirmed the relative cost at lower absolute timings.

| Stage | Min / median / max ms |
|---|---:|
| Read local snapshot | 372 / 440 / 542 |
| Project Inbox | 322 / 351 / 417 |
| Generate latest cut | 306 / 322 / 375 |
| Validate and compare matching full prefix | 242 / 321 / 412 |

In both runs, unused latest-point generation took roughly as long as Inbox projection. The paired stage timings characterize this debug fixture and connection. They do not estimate saved native or optimized-build latency.

## Integrated window check

A single fresh-process run using the frozen tenth workspace build exercised the combined asynchronous search, compact editorial previews, [selective retained comparison](COMPARE-COST.md) and deferred review-point creation. All workload assertions passed in 21.28 s including setup. The first and second exact sample queries took 72.07 and 67.59 ms to appear, with longest steps of 8.91 and 11.69 ms. The body query took 91.87 ms with an 18.07 ms longest step. The retained comparison took 280.27 ms, with a 32.41 ms longest step and 36.32 MiB sampled peak private bytes during comparison. The initial Inbox load took 337.18 ms with no saved comparison point. Editorial idle median was 15.65 ms. Other host workloads were uncontrolled. These numbers characterize one run and do not establish optimized-build timings.
