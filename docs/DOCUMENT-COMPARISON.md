# Compare the same document across solution snapshots

`current.compare_document(&previous, key, sample)` compares a loaded solution with a workspace reopened from a saved receipt using its exact pins. Both workspaces must belong to the same lab and solution. The caller supplies one full `lab/study/repository/path.md` key and, optionally, one stable sample ID. Matching aliases in another study or repository cannot satisfy the key. A comparison can inspect any scoped document already captured by the receipt, even when the receipt selects a different document.

Each side identifies the manifest hash, repository and file path, and the known provider, source revision, file hash and byte count. A side can report the document present, absent from its captured inventory, outside its study bindings, or unavailable. For example, an unreadable retained blob or a Markdown file too large to preview is unavailable. The comparison produces no text or field delta when a side is unavailable. A confirmed absence yields a one-sided addition or removal from that scope.

## Text and metadata

The Markdown comparison uses exact lines, including line endings. Common prefix and suffix lines delimit the relevant spans. Shared unique heading lines split the middle into ordered blocks when they occur in compatible order. The blocks display ranges of changed text and are not a minimal edit script. Raw Markdown detects differences in metadata formatting even when the normalized metadata fields agree.

The importer previews files up to 4 MiB. The comparison indexes at most 32,768 lines per side. Larger line counts produce a summary and a bounded preview. It keeps up to 12 difference blocks and displays up to 48 lines per side in total. Individual lines and metadata excerpts keep at most 320 UTF-8 bytes at character boundaries. The result marks shortened excerpts, omitted blocks, and summary-only output explicitly. Metadata comparison reports the exact number of changed fields and up to 64 sorted examples.

## Linked measurements

Each present document reports its declared measurement, availability and provenance, and shows its units and threshold when the input resolves. The selected ID preserves three states: row absent, row present with a null value, and row present with a numeric value. A value pair is comparable only when both inputs have the same scoped measurement key and unit and both selected rows are numeric. Units and measurement changes stay visible without an inferred conversion or delta.

The [targeted tests](../tests/solution_compare.rs) exercise two studies with the same claim alias, matching exact keys, retained replay, changed text and fields, normalized fields with raw formatting changes, incompatible units and measurement links, null versus absent rows, missing retained text, and rejected receipt pins.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
rtk proxy cargo test --offline --target-dir target/solution-build --test solution_compare
```

## Run a comparison

In History, choose a previous receipt and use **Compare selected document**. The report follows the full document key and selected sample. A different manifest requires an explicit prior mapping for any inputs that were not retained.

```powershell
cargo run -p pulse -- solution diff docs/examples/solution/research.solution.json --map docs/examples/solution/local.json --state before.json --select lab-01/latency/papers/claims/C-0013.md --sample A-02
```

Use a receipt from `solution capture` as `before.json`. Add `--prior-map old-local.json` to supply a separate prior mapping. The [CLI tests](../tests/solution_diff_cli.rs) exercise both mapping choices.
