# Claim drafts

The claim draft preview lets an author prepare one Markdown claim for an exact research study. Choose a study, a study-scoped identifier in C-0000 form, a title, statement, quantifier, scope and criterion. Assumptions are optional. A new mapped folder can start with an empty inventory. The preview has status **draft**. It records no assessment, claim revision publication, or evidence role. [Research workflow](RESEARCH-NEXT.md) · [Record parser](../src/record.rs)

The selected study’s main binding supplies the target repository and root. The proposed relative path is its root plus the claims directory and the identifier filename. All record bindings of the same study are checked for a claim with that identifier, including existing malformed Markdown at the candidate path and case variants. Another study can use the same alias if its binding does not project the same existing file into this study. Missing inventory is explicit and disables export. There is no automatic registry update or Git action.

A preview optionally refers to an exact pinned document sample or experiment view and sample in the same study. The source must still match its frozen workspace, hash and policy. The generated Markdown stores source identity, revisions, artifact hashes, method where relevant, and the input fingerprint. It contains no raw sample cells or computed value from the check. The context describes what the author consulted. To assign a support or challenge role, use the separate editorial action on an accepted finding. [Experiment selection](EXPERIMENT-REPLAY.md) · [Editorial design](EDITORIAL-DESIGN.md)

The renderer accepts authored prose and generates the Statement, Quantifier, Scope, Criterion and Assumptions sections. Title must be one line. Section text may span lines, and preview normalizes line endings and surrounding whitespace. Controlled metadata and section boundaries belong to the renderer. Raw HTML, injected headings, fences and delimiter lines fail validation. The renderer round-trips the result through the existing claim parser. It does not import or rewrite existing Markdown.

## Confirm and export

The Markdown hash names the exported bytes. The separate confirmation digest also binds the exact target study, main binding, manifest, recorded inventory revisions, availability and optional frozen context. Identical text in a different study or reviewed against a different revision needs its own confirmation.

Export writes one new file named exactly for the claim identifier, such as **C-0007.md**, in an existing external directory. The operation rejects mapped source folders, supplied protected paths and existing destinations. It checks paths against resolved filesystem ancestors, then reloads the mapped sources and checks that the preview still matches. If working from a file-backed manifest, the caller also verifies the manifest against the version presented to the author and supplies any manifest, map, receipt and archive paths for protection. Export never writes the indicated repository target path.

The operation uses exclusive creation and syncs the output. An interrupted or failed write can leave an incomplete external file for the operator to inspect against the Markdown hash. It cannot replace an existing file. Checks cover normal path aliases and selected mapped roots. Concurrent filesystem changes and paths outside the mappings/protected inputs are outside that verification. The preview does not adopt an exported file into a study. [Core API](../src/solution/draft.rs) · [Regression tests](../tests/solution_draft.rs)

## Window

Choose **Draft claim** in a live solution. When starting from a group, choose the intended study. When inspecting a sample, choose **Attach sample** to include its qualified context. The attachment survives navigation and can be removed with **Detach sample**. Switching studies requires a compatible attachment. Edit the fields, choose **Preview claim**, check the proposed study, repository, path, source revision and rendered text. Supply an external path ending with the indicated filename, then choose **Confirm export**.

Research, Setup and Checks hide the form. Return to Draft claim under the same manifest to resume. Refresh invalidates the preview. A file-backed buffer also distinguishes the manifest location and applied source mappings. See [draft origins](DRAFT-ORIGINS.md) for in-memory previews. Discard requires a second click. No draft text is stored in preferences. Quitting discards all unexported buffers. Historical snapshots do not offer drafting.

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
