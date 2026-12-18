# Solution snapshot recovery

A receipt records the solution manifest, captured source inventories, and an optional document and sample. The reader checks the manifest and folder inventory digests, the Git hash format, and whether each captured path belongs to the manifest’s bindings. It checks that a selected document belongs to a captured record binding. After reopening, a sample must exist in the exact captured series when that series is available. If a captured source is unavailable, the receipt keeps the selection and the view reports the unavailable input. A captured sample with a null value remains a valid selection.

Retained folders reopen using the adjacent `.files` archive. PULSE checks the bytes and digest of each required object. A missing or damaged retained file leaves that source unavailable even when its mapped working folder still matches. Receipts without retained folder copies can reopen a mapped folder whose complete scoped inventory matches the receipt. Git sources need their pinned commit and an optional local mapping. A source recorded as missing at capture remains missing on reopen.

To publish a retained snapshot, PULSE stages the files on the destination volume, reserves the archive directory, writes and flushes the verified objects, and publishes the receipt last. The receipt is the publication marker. If interruption leaves `name.files` without `name`, use a fresh destination name. Recovery tests preserve the orphan and verify that another attempt cannot overwrite it. If the receipt exists, reopen it to verify integrity before using the retained data.

| Test | Windows evidence |
|---|---|
| Restore damaged or missing data | Removed a retained document blob and changed or removed a retained measurement blob. Recovery preserved the original pinned selection and reported the unavailable source. Restoring the original blob recovered the exact value. |
| Reject invalid receipt metadata | Rejected foreign, unbound, and absent document keys, sample IDs absent from available captured data, a sample on a document without a measurement, a sample without a document, an out-of-scope inventory with a recomputed digest, and inconsistent Git blob digests. |
| Concurrent and interrupted publication | Two writers to one destination produced one complete receipt. Separate processes aborted after flushing archived files and immediately after receipt publication on C: NTFS and D: exFAT. Before publication, reopening failed and a fresh destination succeeded. After publication, reopening recovered the pinned sample even after the working folder changed. |

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
rtk proxy cargo test --target-dir target/solution-build -p pulse --lib solution::archive::crash_tests::aborted_publication_reopens_only_after_receipt_marker
rtk proxy cargo test --target-dir target/solution-build -p pulse --test solution_recovery --test solution -- --test-threads=1
```

The Windows runs used the system temporary directory on C: and a temporary directory on the checkout’s D: volume. The installed `tempfile` uses a same-volume, no-overwrite move for the final receipt on Windows. Some Unix platforms can use a no-replace rename and may require hard links when that operation is unavailable. Linux and Unix exFAT behavior remain unverified. These tests cover process aborts outside the filesystem operations. Power loss and failures during a move or write remain unverified.

The receipt is unsigned JSON. Validation checks internal consistency and the pinned bytes. An independently trusted copy is needed to detect someone replacing a valid selection or rewriting consistent metadata and its digests.
