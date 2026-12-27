# Independent startup check review

**Status: record** of 2026-12-18 · not updated

The Windows regression tests used disposable solutions and real directory
junctions. A registered manifest locator redirected to a different directory
with identical manifest bytes failed both the inventory check and registered
open. A redirected source locator produced an unavailable repository and no
claimed changed paths. The original retained baseline still opened with its
exact source bytes. Redirecting the user’s baseline alias kept the original
canonical receipt as the comparison basis. After a successful inventory
check, a later registered open and comparison used the new workspace
revision, while the original summary kept its earlier revision.

Run the review tests from PowerShell.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$StartupTarget = Join-Path $env:LOCALAPPDATA 'pulse\pulse-research-build-20261218'
rtk proxy cargo test --offline -j 3 --target-dir $StartupTarget --test solution_startup_review
```

## Window call-path review

Registered Open uses the registration’s origin and source checks before
loading a workspace. The initial F5 path instead compared the current manifest
text with the previous text and reused the mounted map on equality. It checked
registration identity after the workspace read. A redirect can preserve
manifest bytes, so that ordering permits source reads before the active
registration verifies the locator. If a mounted canonical source path is
itself redirected, the ordinary folder loader can follow that redirect.
Refresh of a registered workspace should run the same guarded open as the
startup action. A refusal should preserve the last valid displayed workspace.
[Registered open and match](../src/solution/startup.rs) ·
[Window open and refresh](../ui/src/solution/mod.rs)

The initial unregistered-file fallback reused mappings keyed by the lab,
solution, and manifest digest, and visits keyed by lab and solution. Two
distinct file origins can share all those values. Ordinary automatic reuse
needs the approved file origin as well. A new origin should start without a
reused map or visit until explicitly authorized. Distinct registered origins
already carry independent mappings and baseline receipts.
[Window scope keys](../ui/src/solution/mod.rs) ·
[Startup comparison](../ui/src/solution/startup.rs)

Startup scans publish through one receiver per refresh. Replacing the receiver
discards results from the superseded scan, although a provider call already
underway can finish. Registered Open rereads and verifies the current sources
and uses the inventory summary only as context. The tests cover settled
filesystem redirects and stale snapshots. They did not drive the window or
exercise races that replace a directory inside a filesystem operation.
[Scan worker](../ui/src/solution/startup/scan.rs)

## Window follow-up

The file-backed visit and live mapping keys now include the absolute manifest locator. Opening the same manifest bytes from a second location no longer grants that location the first mapping or confirmation. The previous lab/solution-only state continues to support in-memory sessions. Older file-based setups without an origin association may need to apply local mappings and confirm a visit again. The registered F5 path performs the guarded open before loading. A window test moves a mapped directory junction to another root and checks that the original workspace object remains displayed after refusal.

[Window cases](../ui/src/solution/startup/tests.rs) also exercise restoration of two registered locations with identical IDs from the actual window state file, explicit launch precedence, a historical baseline, removal and a pending decision visible only for the active loaded inbox. The [worker test](../ui/src/solution/startup/scan.rs) supersedes a queued response before polling and refuses a late send. This is separate evidence from the original core review above.

## Challenge summary from an explicitly loaded Inbox

Startup Review shows the loaded editorial recording sequence only on the exact
active registration with an explicitly loaded Inbox. It shows the review
point sequence and counts for new, updated, removed, transient and unchanged
challenge chains when the saved prefix can be verified. No review point, an
unavailable ledger and a failed prefix comparison have separate labels. The
counts describe the mounted Inbox snapshot. Finding a newer ledger state
requires an explicit Inbox reload.

**Show challenge review** opens that snapshot's challenge panel. **Startup
review** returns to the registration list. The challenge summary and link
require no store read. Decision counts and file changes since a confirmed visit
retain their own scope. Registration preferences store no SQLite path or
challenge summary. The existing opaque review point can survive a restart and
be verified when the operator explicitly loads its matching store again.

The [startup challenge test](../ui/src/solution/startup/tests.rs) uses a temporary
database and two registered origins with identical solution IDs. A challenge
raised and withdrawn after review point #0 stays absent from the mounted count
until Inbox reload, when it appears as one transient chain through #2. The
direct route shows that chain with no pending decision. Switching origins or
restarting removes the loaded summary. The focused Windows test passed.
