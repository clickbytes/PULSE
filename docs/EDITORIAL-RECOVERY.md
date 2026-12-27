# Editorial process termination

**Status: record** of 2026-12-18 · not updated

The local SQLite editorial ledger has a subprocess test for two frozen inputs,
the measured-document sample A-02 and the SEED experiment sample S013 in the
fine view. For each input it terminates the child immediately before or after
the editorial commit for Link, Correct, and Withdraw. Each of the 12 cases
starts with a fresh temporary database and uses a retained copy of the input.
The abort worker flushes a boundary marker before it terminates, and the parent
requires the marker and an unsuccessful process exit.

- Before commit, writable reopen recovers the prior ledger and the interrupted
  command has no persisted event. Retrying adds exactly one event at the
  expected sequence.
- After commit, writable reopen finds the event. The same command returns the
  exact persisted event without mounting the workspace.
- In both cases, the accepted task survives unchanged. Replaying a second time
  without the workspace leaves one event for the command. A read-only reopen
  confirms the earlier cut still has the same events and active links, while
  the latest cut shows the linked role, corrected role, or withdrawal.

Run on Windows PowerShell from the repository root.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
rtk proxy cargo test --offline --target-dir target/solution-build --lib subprocess_abort_recovers_editorial_history
```

The hooks compile only in the library test build. The test covers process abort
at the SQLite commit call boundary on Windows. Power loss, faults within the
commit call, direct read-only recovery of a hot journal, and other platforms
remain untested by this case.
