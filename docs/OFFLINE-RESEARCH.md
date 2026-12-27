# Offline research acceptance

**Status: record** of 2026-12-18 · not updated

This Windows test exercises the local CLI slice of [A13](ACCEPTANCE.md). It starts the already built `pulse` executable by absolute path in separate child processes, with an empty working directory and an empty tool search directory. Child processes clear their inherited environment and receive only the scratch directory variables, the isolated `PATH`, and `SystemRoot` on Windows. The parent environment, host networking, firewall, and services remain as they were.

```powershell
rtk proxy cargo test --offline --test solution_offline -- --nocapture --test-threads=1
rtk cargo test --offline --test solution_offline --test solution_replay
```

Observed at base `7f9df12` plus the test and Git diagnostic change, Windows 10 IoT Enterprise LTSC 10.0.19044, Rust 1.99.0 `x86_64-pc-windows-msvc`, debug test profile. The generated measurement bytes have SHA-256 `fbaf34013a1cf090b2022627d371a3e204c254bb52aef292c675904f2a4ab64b`. Both offline tests passed, including the missing Git case. The combined run passed all three tests.

| Exercise | Expected and observed |
|---|---|
| Inspect temporary ordinary folders | The claim, its linked measurement and A-02 at 18.4 ms are readable. A-03 is explicitly missing. |
| Capture, remove live files and reopen | The separate process reopens the retained claim and A-02 using the exact receipt pins without a mapping. |
| Verify from retained inputs | The bundled SQLite store records the 18.4 ms observation against 20 ms, a separately proposed finding and an explicitly accepted review. A new process reads the same persisted state. |
| Request an optional Git source | The unavailable source is named with `Git executable unavailable`. Folder records and samples remain readable. Windows can also search its system directories and the application directory, so the launch-negative case prints a skip if those locations can supply Git. |
| Queue a database under the archive without a mapping | The command rejects the known `.files` directory before opening SQLite. No database is created. |

The test leaves provider credentials and tool configuration out of the child environment and uses no provider, Dev, voice or integration commands. This demonstrates that these CLI operations have no configured external dependency in the exercised path. It leaves network disconnection, application-wide network activity, native GUI behavior with optional capabilities disabled, and installed-provider negative cases unverified. Cargo used cached dependencies with `--offline`.

## Linux runner check

Windows read-only command, service, process, and registry inspection found WSL and Docker executables, existing backend processes, and the Docker Desktop system distribution. It identified no separate preconfigured Linux test environment to use without launching either runtime. The [repository's Linux script](../tools/linux_test.sh) expects a container and runs package-manager commands. Neither runtime was started or queried through its CLI, and no Linux execution was claimed.

## Verification path review

Retained queueing protects the receipt and its archive even without source mappings. The [shared path validator](../src/verification/paths.rs) also checks the database and SQLite sidecars against the mapped roots and other protected paths supplied by the caller. [Path regressions](../tests/verification_paths.rs) cover resolved directory aliases, missing nested tails, and a sidecar alias into a mapped source. A protected file can also be the exact database path, because the comparison includes equality. An unresolved dangling alias fails closed.

A portable receipt contains no private local source paths, and an explicitly database-only operation cannot recover them. Put the database outside the live research sources, retained archive, and any separate Git administrative directory used by a linked worktree. The guard follows ordinary path aliases. Separate hard links and concurrent changes to the filesystem path remain outside this check's coverage. [Local verification boundaries](LOCAL-VERIFICATION.md#boundaries)
