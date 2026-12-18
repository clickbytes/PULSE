# Inventory-only solution comparison

The inventory reader collects exact repository revisions and file stamps from
the current mapped sources. It loads a solution manifest, records unavailable
repositories and diagnostics, and leaves Markdown, series, experiments and
the relationship graph unprojected. Compare its stamps with a validated
receipt through the same sorted change calculation used by a loaded workspace.
The earlier checkout and archive are unnecessary for this comparison.

Git inventory uses the current committed tree and the existing recursive
listing, with the same binding, path, symlink, and submodule rules as ordinary
loading. It does not open the blob content batch reader. Git subprocesses
disable lazy fetching and Git transports. An object without available size
metadata makes the repository inventory unavailable. Successful inventory
collection verifies the tree metadata needed for stamps. Preview and parse
availability require the separate full workspace read.

Folder inventory uses two matching scans, hashing the exact file bytes and
checking for changes during each read. This preserves existing revision and
unsafe-path rules, including when a same-size edit leaves the names unchanged.
It avoids retaining text but still reads the selected bytes twice. On large
folder sources, latency can remain dominated by filesystem traversal and
hashing. Metadata timestamps and file sizes cannot substitute for hashes.

Receipt comparison keeps provider and repository revision changes, sorted
changed paths, study binding changes, and changes of repository availability.
When one side is unavailable, the available side’s inventory is known and the
other side’s individual paths remain unknown. The affected study has a
repository availability reason. Present per-path changes as verified only
when both inventories were captured.

The caller can compare the inventory with a later full workspace before
navigation. An exact match checks the raw manifest hash, provider-qualified
revisions, file stamps, and current repository availability. The receipt
session identifier is independent of those inputs. The inventory reader
does not advance a prior visit, write a receipt, or establish that a previous
selection can be opened.

The focused Windows test uses disposable folders and Git repositories. It
covers same-size edits, renamed paths, unchanged binding exclusions, a shared
change calculation, binding-only and provider changes, uncommitted Git edits,
unsafe Git links, and a local partial clone whose unavailable blob is never
fetched by inventory or normal inspection.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$InventoryTarget = Join-Path $env:LOCALAPPDATA 'pulse\pulse-research-build-20261218'
rtk proxy cargo test --offline -j 3 --target-dir $InventoryTarget --test solution_inventory
```
