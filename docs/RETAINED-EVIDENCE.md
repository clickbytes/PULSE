# Reconstruct an archived observation behind a finding

**Status: current** · checked against the code 2026-12-27

The researcher can choose a retained receipt and inspect the exact archived inputs behind a finding. The finding's frozen target chooses the document and sample, or the experiment, view and scoped sample. The receipt may have been saved while another document or sample was selected. Its saved selection is still validated during replay. The evidence report uses the finding's target within that receipt and gives the receipt session and manifest hash. [Receipt replay](SOLUTION-RECOVERY.md) · [Frozen experiment replay](EXPERIMENT-REPLAY.md)

The core `retained::inspect` operation requires an explicitly retained receipt for the same lab, solution and manifest hash as the frozen inputs. It reopens with an empty mapping. It performs no store access, receipt update or sample pin update. A Git source without retained folder bytes remains unavailable. The report lists both expected inputs with repository, path, source revision, digest and byte count. For a document these are the claim file and measurement series; for an experiment they are the contract and CSV. [Retained evidence reader](../src/verification/retained.rs) · [Workspace replay](../src/solution/snapshot.rs)

An input is exact when the replayed source provides its full pin. A valid retained copy with a different revision or stamp reports changed. Missing, unreadable or damaged archives report unavailable. Reopening an archive validates all captured files of each repository, so losing one file can make other inputs in the same repository unavailable. A file with identical bytes under a different repository revision remains changed. The live working copy is never consulted to fill these gaps. [Archive verification](../src/solution/source.rs)

Only when both inputs and the reconstructed frozen selector match does the report include a recomputed observation. It uses the original deterministic policy and reports signed value, unit, threshold, band, and whether the comparison uses upper bound or absolute magnitude. It creates no finding or editorial decision. An exact series cell containing no value stays unavailable in the observation, with its input pins still reported as exact. The UI can show this recomputation beside the observation already recorded for the finding. [Verification rules](../src/verification.rs)

The core regression uses disposable source copies and verifies independent paper and measurement changes, replay after live drift, missing archived input despite live matching bytes, and exact experiment selection when both bundles use S013. It checks signed SYNAPSE and absolute SEED comparisons. A retained receipt whose saved focus is an unrelated experiment or document still supplies a matching finding target from its captured inputs. [Retained evidence tests](../tests/verification_retained.rs)

## CLI

`pulse verify evidence DB --task TASK --attempt ATTEMPT --receipt FILE [--store STORE_ID]` prints the same report for one attempt.

## Window

In the loaded Inbox, use **Choose archive** or keep the path from Setup. Select a check with a recorded finding, a handoff, an editorial decision or a challenge. **Inspect retained inputs** uses the exact frozen check target. **Compare claim wording** looks up a peer statement independently and can still show changed text when the pair no longer matches. Neither action grants access to the missing source on the live board. Inspect again to recheck the archived files.

[Window tests](../ui/src/solution/inbox/tests.rs) compare wording and inspect a changed paper, recover A-02 at +18.4 ms from an exact archive, remove its measurement blob and check the remaining paper and stale response guards. A second case reconstructs SEED's absolute-threshold result from a retained source after the live mapping is removed. [Keyboard checks](../ui/src/solution/inbox/retained_view.rs) exercise both digests at 410 logical pixels.

## Which attempt is being inspected?

**Choose archive** in Inbox accepts a typed path or a recent entry on this device. The override belongs to the currently loaded Inbox. It leaves the Setup destination, active sources and saved preferences alone. Reloading the Inbox drops the override. Selecting a path opens no repository or receipt. **Inspect retained inputs** reads the file again and shows the inspected session. Run it again after replacing files under the same name.

Only an attempt with a recorded observation and finding offers reconstruction. The report binds to the task, attempt, finding, input fingerprint and loaded store snapshot. The recorded result remains visible separately when archive reconstruction fails. [Retry test](../ui/src/solution/inbox/tests/attribution.rs) · [Window archive chooser](../ui/src/solution/inbox/tests.rs)
