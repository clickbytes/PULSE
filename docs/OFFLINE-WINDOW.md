# Offline window acceptance

**Status: current** · checked against the code 2026-12-27

The [A13 window test](../ui/tests/solution_offline.rs) runs real `PulseApp` interactions in fresh child processes using egui and AccessKit. The parent starts the test executable by absolute path with its inherited environment cleared. Each child has an empty working directory and tool search path, scratch home/config/temp directories, and an isolated window state file. Windows also receives `SystemRoot`. No provider credentials or sessions are supplied. The retained replay uses a fresh state file and receives no live mapping.

The separate CLI exercises remain documented in [OFFLINE-RESEARCH](OFFLINE-RESEARCH.md). This window test covers the same local-first boundary through user actions. [Acceptance A13](ACCEPTANCE.md) · [D02 and D12–D16](DECISIONS.md)

| Exercise | Observed |
|---|---|
| Folder-only research | Both sources loaded in the isolated child. A-02 opened at 18.4 ms and the UI explicitly named A-03 as missing. |
| Author and export | The operator attached A-02 to a draft, previewed it, and confirmed a new Markdown export outside both sources. The exported record parsed with draft status and its exact source reference. The research folder held no new claim file. |
| Confirm a visit and change a live input | The window saved a retained receipt containing the selected A-02 and the original measurement digest. An external edit to the synthetic input followed by Refresh exposed **Since confirmed visit**. The saved receipt remained exactly the confirmed one. |
| Local verification and inbox | One explicit Queue, Run and Propose sequence produced one pending decision. The operator opened it from the inbox, entered a reason and accepted it. The SQLite record retained the original A-02 observation and its assessment. Neither the database path nor its filename appeared in saved window preferences. |
| Replay from a fresh window | After removal of the live manifest, mapping and fixture inputs, the second process opened the retained receipt and navigated to the same 18.4 ms sample. An explicit task load restored the acceptance and opened its exact sample. The stored task and assessment were unchanged after replay. |
| Optional Git unavailable | A third isolated child requested an optional Git-backed repository. The window named **Git executable unavailable**, showed **2 of 3 folders found**, and the same folder measurement remained usable. This run exercised the negative path. On Windows the test can skip it if Git is installed in an executable-search fallback directory outside PATH. |

The run of 2026-12-18 was observed at `4110f70` plus the test, Windows 10 IoT Enterprise LTSC 10.0.19044, Rust 1.99.0 `x86_64-pc-windows-msvc`, unoptimized test profile. The focused run passed two tests. One subprocess helper was ignored as a standalone test, and three children completed successfully. Observed child elapsed times were 826 ms for the live workflow, 263 ms for retained replay, and 310 ms for the optional Git case. These times include child startup and scripted interaction. They are a single-run observation without a human timing baseline.

## What isolation establishes

- **Git:** The tested folder sources did not rely on Git. The optional Git source received a real executable-unavailable result. The test checks Windows search fallbacks, because PATH alone cannot prevent an executable installed near the app or in a system directory from running.
- **Dev, voice, integrations and frameworks:** The debug build still offers its DevTool. The test never opens it. It configures no voice or provider session and runs no integration commands. The research manifest identifies the supported record format, and the local route uses the bundled parser and SQLite. This establishes that the exercised route does not need those optional capabilities configured.
- **Historical actions:** The replay showed **Historical snapshot** and omitted Draft claim and Load research inbox. A user can still explicitly load and inspect existing tasks. The hidden actions have no individual explanation in this view.
- **Outside this gate:** Host networking, firewall, installed services and system fonts were untouched. There was no OS-level network trace, native compositor/screen reader session, newly installed provider or Linux run. The whole-window A13 gate with capabilities disabled and networking physically unavailable remains unverified.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$build = Join-Path $env:LOCALAPPDATA 'pulse/pulse-research-build-20261218'
rtk proxy cargo test --offline --target-dir $build -j 3 -p pulse-ui --test solution_offline -- --nocapture --test-threads=1
```
