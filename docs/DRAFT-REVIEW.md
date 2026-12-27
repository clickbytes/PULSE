# Independent claim draft review

**Status: record** of 2026-12-18 · not updated · today: [Claim drafts](CLAIM-DRAFTS.md)

The Windows process tests create a temporary folder-mode solution with a
claim under a nested binding root. They preview a draft in one process,
confirm export in a second, and read the exported Markdown from a separate
folder root in a third. The exported bytes match the preview and its hash.
The normal record parser reads the exact Statement and draft status. The
solution projection resolves the Statement’s reference to the claim in the
same study, preserves unknown metadata on that neighboring claim, and keeps
a same-ID claim in a different study distinct. The source copy stays
byte-for-byte intact. The generated context names the captured source and
sample and carries hashes without the raw measurement.

The tests also cover refusal when a changed measurement invalidates the
confirmation, including the core export call with a stale attached sample.
A same-study existing ID conflicts under the nested binding. A missing
claim inventory permits an explicitly unchecked preview, leaves the target
revision absent, and prevents export. Under Windows, the external path guard
rejects an uppercase path with a parent traversal into a mapped root and an
attempt to export onto the exact draft input path. Neither creates or replaces
the protected file.

The review identified a mismatch between the editor’s parser round-trip and
the solution’s document preview limit. The export path now uses the same
4 MiB limit as the source reader. The regression test measures the rendered
UTF-8 bytes, exports and reads back a draft at exactly 4 MiB, and verifies that
one extra byte makes both preview and export fail.

The window’s draft buffer belongs to a manifest hash. The code review checked
that changing fields or installing a new workspace clears the preview, that
the selected study and attached sample reach the core validation, and that
receipt-backed views hide authoring. The CLI and window both pass protected
file paths into export. Export resolves the destination again after refreshing
the source inventories. The tested guarantee covers stable local paths.
Concurrent changes to ancestor directories or Windows reparse points during
the final filesystem operation are outside the guarantee. The review did not
run the window, exercise a Git provider, or test a second platform.

Run the four independent integration tests from PowerShell.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$DraftTarget = Join-Path $env:LOCALAPPDATA 'pulse\pulse-research-build-20261218'
rtk proxy cargo test --offline -j 3 --target-dir $DraftTarget --test solution_draft_review
```
