# Local verification recovery

**Status: record** of 2026-12-18 · not updated

`VerificationStore` opens a SQLite `IMMEDIATE` transaction before checking a command ID and the current attempt. The task update and serialized command result commit together. When an answer is lost, reopen the store to inspect current state. Replaying the same command ID with the exact request returns the recorded outcome if the transaction committed. That outcome belongs to the original attempt.

| Case | Windows test evidence |
|---|---|
| A10, abort immediately before commit | The child emitted a boundary marker and aborted for Queue, Run, Propose, and Accept. After reopening, each task remained at its previous phase and the command ID had no recorded outcome. The exact replay advanced one phase. |
| A10, abort immediately after commit | The child aborted at the same four phases before returning an outcome. Reopening found the updated task and recorded command outcome. Two exact replays returned that outcome with one task and one attempt. |
| A10, repeated acceptance | The rollback-trigger test left the proposal intact and four store connections replayed 32 identical accepts. Every caller received the same outcome. Conflicting requests with the original ID and a new ID were rejected. |
| A12, lost local CLI reply | The test closed the CLI stdout pipe without reading a reply at Queue, Run, Propose, Accept, and Retry. Two separate CLI processes reopened and agreed on the durable state after each phase. A delayed dismissal for the previous attempt returned an error with no success output. The original accept replay returned its historical decision and left the new attempt queued. |

The crash hooks compile only into the library test binary. The parent test verifies the boundary marker, child failure status, reopened task and recorded command. The CLI test uses a production CLI binary and a temporary receipt and database. It treats the dropped reply as unknown until two fresh clients read the store.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
rtk proxy cargo test --target-dir target/solution-build -p pulse --lib verification::crash_tests::subprocess_abort_separates_uncommitted_and_unacknowledged_phases
rtk proxy cargo test --target-dir target/solution-build -p pulse --test verification --test verification_crash --test verification_cli -- --test-threads=1
```

The tests cover process termination on either side of the SQLite commit. They leave OS power loss, filesystem I/O failures during commit, Linux execution, live providers, and voice alert behavior unverified. A12’s session transport and alert checks remain open.
