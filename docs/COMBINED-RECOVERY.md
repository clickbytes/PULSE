# Combined snapshot publication and backup recovery

**Status: record** of 2026-12-18 · not updated

The A14 exercise ran on Windows 10 IoT Enterprise LTSC 10.0.19044 with the
unoptimized test profile, using a local build based on 4110f70. Every source,
archive, restore location, and verification database was disposable. The
included solution and sample were lab-01/sol-01,
lab-01/latency/papers/claims/C-0013.md, and A-02.

| Input | SHA-256 |
|---|---|
| Solution manifest | 3a2e88fadc89dce7a42b20141dddb520e6f71519a42423ae1e5cbbcf6057e499 |
| Captured series | 8a0106f60c9eafb57295ea8786445751746cdc858b6bb5874b6b88f363dac8e5 |
| Captured claim | 8be9803ffbb2742ea27c3495309fec03260d19ba66160336cd42ce2816d740f2 |

| Operation | Expected and observed result |
|---|---|
| Abort the existing snapshot worker after archive flush and before receipt publication | The worker exited unsuccessfully after the expected boundary marker. The orphan archive retained the captured blob. A separate process refused to reopen it, and capture to the same name failed without altering it. |
| Capture to a fresh name and restore into a different directory while deliberately omitting the measurement blob | The receipt, scoped claim key, and sample ID survived. The retained claim was readable and distinct from the same alias in the other study. The series and selected sample were explicitly unavailable. |
| Leave a newer mapped measurement and claim in place | Live inspection found 40 ms. Reopen continued using the captured manuscript and reported the measurement unavailable. Document comparison exposed 40 ms only on the current side. Inventory comparison showed the file stamp changes. |
| Queue verification against the partial restore | The command refused and emitted no successful result. No SQLite database was created. |
| Restore the missing blob from the complete backup and reopen | The exact archived value was 18.4 ms, the captured null sample remained null, and document comparison reported the historical and current values separately. The frozen check reported at-or-below-threshold and created neither a finding nor an assessment. |

Separate production CLI processes performed capture, reopen, inspect, both
comparisons, and verification. Repeated reads preserved the restored receipt
and all archive bytes. The ordinary restore case passed in 0.13 seconds. The
opt-in interruption and restore case passed in 1.25 seconds.

Run from the repository root in PowerShell.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$RecoveryTarget = Join-Path $env:LOCALAPPDATA 'pulse\pulse-research-build-20261218'
rtk proxy cargo test --offline -j 3 --target-dir $RecoveryTarget --test solution_combined_recovery

$artifacts = rtk proxy cargo test --offline -j 3 --target-dir $RecoveryTarget --lib --no-run --message-format=json
$env:PULSE_RECOVERY_LIB_TEST_BIN = $artifacts |
  ForEach-Object { $_ | ConvertFrom-Json } |
  Where-Object { $_.executable -and $_.profile.test -and $_.target.kind -contains 'lib' } |
  Select-Object -ExpandProperty executable -Last 1
rtk proxy cargo test --offline -j 3 --target-dir $RecoveryTarget --test solution_combined_recovery -- --ignored --nocapture --test-threads=1
```

The interrupted child exercised the local snapshot publication boundary.
Power loss, third-party backup programs, and desktop voice alerts were
outside the exercise. The alert evidence here is the absence of a false
verification outcome or finding when the historical measurement is missing
or below the threshold.
