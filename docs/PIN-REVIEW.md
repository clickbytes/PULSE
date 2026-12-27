# Saved pin review

**Status: record** of 2026-12-18 · not updated · today: [Saved research pins](SAVED-PINS.md)

The independent review exercised the public SavedPin and Workspace APIs against disposable folder workspaces. The pin bound the exact saved receipt bytes, scoped solution, manifest and selected record. No substitution was reproduced. The [implementation tests](../tests/solution_pins.rs) and [independent tests](../tests/solution_pin_review.rs) passed six active cases, including reopening from a child process. The child helper was ignored as a standalone test.

| Case | Observed result |
|---|---|
| Retained receipt without a mapping, then changed retained bytes | The intact archive reopened with no live mapping. Corruption was reported as unavailable. A live folder containing the correct bytes did not mask the changed archive. |
| Another manifest with the same lab, solution and repository IDs but swapped study binding roots | A mapping associated with the other manifest was rejected. Supplying the expected manifest hash with the other content still failed exact source verification. The original mapping reopened the pinned sample. Replacing the receipt with the other manifest failed the receipt digest check before opening sources. |
| Same receipt identity and selection with changed serialization | An appended newline caused an exact-receipt mismatch. A moved receipt gave a missing result. A different path can work only when the caller captures or locates a matching receipt explicitly. |
| Serialized pin modified to point at another study’s claim with the same alias, sample and value | The edited selector was valid in shape and resolved to a real record. Its selected revision fingerprint differed, so the pin did not open. |
| Unavailable vs missing sample | A known document sample with a null value retained its exact ID and null value. A nonexistent sample failed capture. An experiment sample absent from the requested view also failed capture. |
| Malformed initial receipt | A valid document key paired with an impossible sample ID caused receipt reconstruction to reject the file, even when the requested pin was an unrelated study. |

Two independent selectors can reference the same receipt. `SavedPin::reopen` validates both the receipt and the selected resources while preserving the original receipt’s default selection. The caller must apply `pin.selector()` explicitly. The independent test pins the second claim while the receipt's default still names the first. Verify that distinction in UI routes and after restart, especially when both claims use the same local ID. [Saved pin implementation](../src/solution/pins.rs)

The pin format checks integrity against its stored hashes. It does not authenticate a preferences file or prove authorship against a coordinated replacement of receipt, pin and hashes. The mapping declares which manifest it accompanies, while exact source comparison supplies the byte verification. The serialized pin contains no source mapping or captured data. The separate archive contains the retained bytes. The review did not exercise device-path I/O, native UI or a new Git checkout. As a follow-up hardening measure, consider an explicit regular-file check for receipt locators before reading. The current byte limit limits allocation, while special filesystem streams can have different I/O behavior.
