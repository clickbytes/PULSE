# Claim drafts

**Status: current** · checked against the code 2026-12-27

The claim draft preview lets an author prepare one Markdown claim for an exact research study. Choose a study, a study-scoped identifier in C-0000 form, a title, statement, quantifier, scope and criterion. Assumptions are optional. A new mapped folder can start with an empty inventory. The preview has status **draft**. It records no assessment, claim revision publication, or evidence role. [Research workflow](RESEARCH-NEXT.md) · [Record parser](../src/record.rs)

The selected study’s main binding supplies the target repository and root. The proposed relative path is its root plus the claims directory and the identifier filename. All record bindings of the same study are checked for a claim with that identifier, including existing malformed Markdown at the candidate path and case variants. Another study can use the same alias if its binding does not project the same existing file into this study. Missing inventory is explicit and disables export. There is no automatic registry update or Git action.

A preview optionally refers to an exact pinned document sample or experiment view and sample in the same study. The source must still match its frozen workspace, hash and policy. The generated Markdown stores source identity, revisions, artifact hashes, method where relevant, and the input fingerprint. It contains no raw sample cells or computed value from the check. The context describes what the author consulted. To assign a support or challenge role, use the separate editorial action on an accepted finding. [Experiment selection](EXPERIMENT-REPLAY.md) · [Editorial design](EDITORIAL-DESIGN.md)

The renderer accepts authored prose and generates the Statement, Quantifier, Scope, Criterion and Assumptions sections. Title must be one line. Section text may span lines, and preview normalizes line endings and surrounding whitespace. Controlled metadata and section boundaries belong to the renderer. Raw HTML, injected headings, fences and delimiter lines fail validation. The renderer round-trips the result through the existing claim parser. It does not import or rewrite existing Markdown.

## Confirm and export

The Markdown hash names the exported bytes. The separate confirmation digest also binds the exact target study, main binding, manifest, recorded inventory revisions, availability and optional frozen context. Identical text in a different study or reviewed against a different revision needs its own confirmation.

Export writes one new file named exactly for the claim identifier, such as **C-0007.md**, in an existing external directory. The operation rejects mapped source folders, supplied protected paths and existing destinations. It checks paths against resolved filesystem ancestors, then reloads the mapped sources and checks that the preview still matches. If working from a file-backed manifest, the caller also verifies the manifest against the version presented to the author and supplies any manifest, map, receipt and archive paths for protection. Export never writes the indicated repository target path.

The operation uses exclusive creation and syncs the output. An interrupted or failed write can leave an incomplete external file for the operator to inspect against the Markdown hash. It cannot replace an existing file. Checks cover normal path aliases and selected mapped roots. Concurrent filesystem changes and paths outside the mappings/protected inputs are outside that verification. The preview does not adopt an exported file into a study. [Core API](../src/solution/draft.rs) · [Regression tests](../tests/solution_draft.rs)

## Window

Choose **More → Draft claim** in a live solution. When starting from a group, choose the intended study. When inspecting a sample, choose **Attach sample** to include its qualified context. The attachment survives navigation and can be removed with **Detach sample**. Switching studies requires a compatible attachment. Edit the fields, choose **Preview claim**, check the proposed study, repository, path, source revision and rendered text. Supply an external path ending with the indicated filename, then choose **Confirm export**.

Research, Setup and Checks hide the form. Return to Draft claim under the same manifest to resume. Refresh invalidates the preview. A file-backed buffer also distinguishes the manifest location and applied source mappings. See [draft origins](DRAFT-ORIGINS.md) for in-memory previews. Discard requires a second click and removes the saved copy. Historical snapshots do not offer drafting.

## Saved draft

A draft survives a restart. The window saves each non-blank buffer in its own state file, next to the other solution preferences (`drafts` in the window state). It is never written to a research repository, a mapped source or an exported file (owner decision, 2026-12-18). [Core format](../src/solution/draft/saved.rs) · [Core tests](../tests/solution_draft.rs) · [Window tests](../ui/src/solution/drafts/tests.rs)

- **Format.** Each entry has `version` (1), the window's buffer `key`, an `origin` (the solution identity and manifest file, without the manifest content), the `manifest_hash`, the eight claim fields, and the sample pin if one is attached. The pin is a reference, not frozen values: the document key or the experiment and view, the sample, and the SHA-256 of its frozen input. The preview, the export path and the confirmation are never saved. A draft with no text and no pin is not kept. At most 20 readable entries are kept (see below).
- **Unknown or newer versions.** An entry that this build cannot read (another `version`, an unknown field, a malformed hash) is kept as raw JSON and written back unchanged, in the same way as saved pins. It is never overwritten, even when a readable entry for the same manifest is edited.
- **After a restart.** Opening **Draft claim** restores the entry for the same buffer key: the text, the study and the sample. The sample is frozen again from the loaded sources and is attached only if its input hash is the saved one. If the manifest file or its applied sources changed, the entry of the same origin is offered instead, under the new key.
- **What is missing is named.** The **Restored draft** card lists, in amber, each part that could not be restored exactly: the manifest or applied sources changed, the study is not in this manifest, the sample or its document or experiment is missing (with the reason from the source), or the sample's frozen input changed (both hashes, shortened). The text is always kept. No other sample, revision or study is chosen. A pin that was not restored stays in the saved entry as **Saved sample, not attached**, so a later start with the source back restores it. **Forget saved sample** removes it; attaching another sample or discarding the draft also replaces it. **Dismiss notice** hides the list for this session.
- **Cleared.** **Confirm discard** removes the saved entry. A successful create-new export removes it too; the text stays on screen, and the next edit saves it again.
- **Where it is written.** In the window state file: the path given with `--state`, and without it the per-user default, `%APPDATA%\pulse\state.json` on Windows or `~/.config/pulse/state.json` where `APPDATA` is not set. So a draft is written there by default, with no option given. Only a window started with no state file at all (no `--state` and neither `APPDATA` nor `HOME` set) writes nothing.
- **A part that cannot be read is kept.** The window reads each saved solution setting on its own. A setting it cannot read (an unknown widget in `hidden`, say) or does not know is kept as it was read and written back, and the window shows an error that names it; the drafts and the other settings still load. An unreadable draft entry is kept the same way. "As it was" means the same JSON value: it is parsed and written again, so spacing and key order can change, not the content.
- **Not covered.** A draft is not carried to another manifest file or another solution. The whole state file is rewritten on each save from what this window holds, so two windows on one state file, or an older build next to a newer one, overwrite each other's drafts: the last save wins, and nothing merges them. Use one window per state file (`--state`). Past 20 readable entries the oldest are dropped without a message, except an entry whose draft is open in this window.

## CLI walkthrough

Run at repository root with a built pulse binary on PATH. The bundled JSON is an illustrative hypothesis about synthetic data. Review the result before executing the second command.

```powershell
$Example = 'docs/examples/experiments'
$Options = @('solution', 'draft', "$Example/annotated.solution.json",
  '--map', "$Example/local.json", '--input', "$Example/claim-draft.json",
  '--experiment', 'seed-grid', '--view', 'fine', '--sample', 'S013')
$Result = pulse @Options | ConvertFrom-Json
$Result.preview.target
$Result.preview.markdown
```

Choose a new external location. The exact Markdown digest is in `preview.hash`. The confirmation binds that digest and the reviewed source identities.

```powershell
$Out = Join-Path ([System.IO.Path]::GetTempPath()) 'C-0042.md'
pulse @Options --out $Out --confirm $Result.preview.confirmation
```

For a document use `--select KEY --sample ID` instead of the experiment, view and sample arguments. Omit the selection for a draft without sample context. The command returns a JSON object with `exported` and `preview`. Reusing the confirmation after an input change fails before file creation. [CLI tests](../tests/solution_draft_cli.rs) · [Window tests](../ui/src/solution/drafts/tests.rs)

The 4 MiB limit applies to the complete rendered UTF-8 document, including its provenance section. [Independent review](DRAFT-REVIEW.md) exercised the exact size boundary and read the export from a disposable folder in another process.
