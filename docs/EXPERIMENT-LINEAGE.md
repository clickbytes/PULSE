# Read-only experiment lineage

**Status: current** · checked against the code 2026-12-27

The lineage report shows the question, evaluation protocol, exact inputs, and view results together ([research workflow gap 3](RESEARCH-GAPS.md)). The original SEED scenario illustrates this with H-03, EXP-03, R-031, R-041, F-042 and F-057. Product identity separates an occurrence from the bytes used by it. Use the prototype to guide navigation and keep its illustrative run, finding and timeline identifiers out of the imported data. [Product](PRODUCT.md) · [Domain](DOMAIN.md) · [SEED](../prototypes/PULSE_SEED.html#desk)

The separate [declared history](EXPERIMENT-HISTORY.md) example attaches the existing synthetic history file explicitly. Its milestone and run labels do not come from evaluation of the bundle. This analysis of the original contract and CSV pairs remains independent of that additional source.

## What the sources establish

| Fact | SEED | SYNAPSE |
|---|---|---|
| Bundle scope and claim | Physics / SEED, C-017 revision 2, interval-wide `exp(s)` residual criterion | Systems / SYNAPSE, C-017 revision 2, each workload within latency budget |
| Dataset | D-031 revision 1, one CSV with 17 exact rows | D-031 revision 1, one CSV with three rows labeled small, medium and large |
| Recipe | `exp-v1`, signed percent residual, absolute 0.2 percentage point threshold | `budget-v1`, signed latency minus budget in milliseconds, upper threshold 0 ms |
| Declared and checked inputs | Grid from −0.02 to +0.02, spacing 0.0025, 17 declared grid points. Coarse selects every other verified grid row, spacing 0.005. Fine selects all 17. | The contract declares three required row IDs and one view, `all`. There is no grid. The CSV workload labels describe the rows. The current typed evaluator consumes latency and limit. |
| Results | Coarse 9/17, maximum absolute residual 0.16%, zero exceedances. Fine 17/17, S013 alone exceeds at +0.34%. | 3 required rows included. S013 and S001 are −1 ms each. S002 is +4 ms and exceeds. |

The two SEED views use one exact dataset and overlap on nine rows. Fine contains eight additional rows (S001, S003, S005, S007, S009, S011, S013 and S015). These counts establish shared rows, coverage and scope. They leave acquisition order and separate run occurrences unspecified. SEED S013 and SYNAPSE S013 have different scoped identities despite their identical local aliases. The accurate SEED result is a nine-point coarse observation alongside a counterexample in the fine view. The coarse observation remains valid within its recorded coverage. [SEED contract and bytes](../fixtures/seed/manifest.json) · [SYNAPSE contract and bytes](../fixtures/synapse/manifest.json)

The original contract and CSV pairs do not record who ran an acquisition, why it ran, when it occurred, when it was recorded, environment or seed, source generator version, run ID, independence judgment, authored finding, or editorial decision. Git commits and filesystem metadata give source provenance and storage history. An optional protocol description can explain the declared evaluation. Data-generation method and separate attempts require explicit records.

## Small typed slice

The core uses the existing experiment declaration, validated bundle, and receipt as authority. Three read-only calls share that exact pin: `Workspace::experiment_lineage(id)` for the protocol and all compact view summaries, `Workspace::experiment_view(id, view)` for one view, and `Workspace::experiment_overlap(id, left, right)` for one requested pair. They resolve a loaded live or retained workspace and fail explicitly on unknown names or unavailable inputs.

| Type | Fields and meaning |
|---|---|
| BundlePin | Solution lab/solution, study and experiment IDs, solution manifest hash, exact source repo/provider/revision, contract and CSV paths and inventory stamps, CSV byte SHA-256, bundle lab/project, scoped claim/dataset aliases and revisions, and built-in method. The sample selection receipt format remains compatible. |
| ProtocolSummary | Method, unit, threshold, comparison policy, and optional declared grid. Expose the grid already parsed by the rules evaluator as a typed start/step/end record. Show actual view coverage and derived grid stride separately. For nonuniform subsets, report coverage and point count without a nominal step. |
| ViewSummary | Exact view name, validated bundle row count, coverage, maximum absolute result, exact exceedance count and up to 32 exceeded sample IDs in declared view order, with an explicit truncation flag. The existing typed evaluation still supplies all member IDs and signed sample inputs. A selected point still uses ExperimentSelection. |
| ViewOverlap | For two views of the same bundle pin, both view denominators and exact shared/left-only/right-only row counts. The query compares stable IDs only after validating the exact dataset pin. It computes the requested pair on demand. Comparing changed pins requires separate historical views. |
| LineageNote | Optional authored question ID and text (with an optional short `name` and `summary`), and optional protocol ID, revision label and description. Display the exact solution manifest hash as the note's provenance. Keep this apart from the protocol derived directly from the contract. |

The existing solution declaration accepts one optional field, `experiments[].lineage`. It can contain a `question` object with `id` and `text`, a `protocol` object with `id`, `revision` and `description`, or both. The core validates local IDs, nonempty texts and a nonnegative protocol revision. The manifest pin still distinguishes edits when an author reuses that label. A genuinely linked question document or a real acquisition record can follow when a corpus supports the additional shape. Older solution manifests and receipts omit the field and still work. A manifest that opts in requires a build that recognizes the new field. Contract v1 JSON, CSVs and oracle fixtures stay as supplied.

The derived experiment identity combines its scoped declaration and exact artifact pins. The text of a newer claim sharing an alias cannot substitute for a pinned claim. Folder SHA-256 stamps and Git blob stamps retain their existing formats. Equality of CSV bytes across different scoped pins is content identity information. Independence or historical reuse requires declared provenance. A current or historical report can mark the missing pin explicitly and retain its known identity without reporting current results as replayed.

## Local recomputation

1. Capture the chosen solution with the existing receipt. Use retained inputs for folders and an exact local mapping containing the captured commit for Git. A selected-sample receipt may highlight one point, while both views are still defined by the captured contract.
2. Reopen that receipt in a new process. The existing source reader verifies the inventory, the experiment reader binds the exact declared JSON and CSV, and the rules evaluator verifies the CSV digest and computes the declared views. Project the requested view summaries and overlap from those recomputed rows. SEED accepts coarse and fine separately or together. SYNAPSE accepts its single declared all view, with a second view request rejected as unknown.
3. Keep the display labeled as recomputed from pinned data. Each call creates a fresh local computation and returns its result. It adds no stored occurrence, finding, assessment or transfer. If a later feature needs to record a reproducibility attempt, give that occurrence its own ID, recorder/time if known, execution method/version, exact recipe and result status. Never reuse R-031/R-041 or an editorial event ID for that purpose.

Counts, membership and exceedance IDs should be deterministic for these fixtures. Use the established `1e-9` comparison against the SEED oracle for exponent-derived values. A bit-for-bit result across mathematical libraries has not been established. SYNAPSE's fixture values are integral differences. [Typed bundle reader](../src/solution/experiment.rs) · [Evaluator](../src/rules.rs) · [Pinned sample replay](EXPERIMENT-REPLAY.md)

## Implementation checks

| Case | Expected outcome |
|---|---|
| Legacy manifest and retained receipt, with no lineage field | Evaluation and replay still work. The view can show generated protocol and coverage. Authored question and protocol notes are absent. |
| Authored teaching note in a temporary solution manifest | Read its exact authored text and revision separately from the contract. Restore the original note when reopening the old receipt after an edit. |
| SEED coarse and fine | Recompute both, confirm 9/17 and 17/17, nine exact shared keys and eight fine-only keys, stable exceedance IDs, and explicit S013 absence from coarse. Present the common input as a dependency. |
| SYNAPSE all and cross-bundle collision | Recompute signed −1/−1/+4 ms, with S002 alone above threshold. A nonexistent view fails explicitly. SYNAPSE S013 and SEED S013 resolve to different scoped observations, even though dataset and claim aliases are reused. |
| Change dataset or claim text without updating its logical revision, then reopen | The exact artifact/source pin detects the change. The old receipt resolves its own bytes or reports unavailable. An unrelated live row cannot fill a missing result. |
| Nonuniform view, altered row order, corrupt/absent artifact | Show unknown uniform stride for nonuniform members, preserve declared view order and stable keys, and fail closed on invalid data. No run or scientific assessment is inferred. |

Reviewed at `92ca957`. A read-only Python calculation parsed the actual fixture CSVs and contracts, matched both SHA-256 digests, independently reproduced the results above, and counted the nine shared and eight fine-only rows. The Windows core tests cover the lineage API, compatibility, malformed notes, and exact replay; historical scientific execution and validation on a new corpus remain outside this check. [Lineage tests](../tests/solution_lineage.rs)

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
rtk proxy cargo test --offline --test solution_lineage --test solution_experiments --test solution_experiment_replay --test rules
```

## Inspect and reproduce the example

The [annotated demonstration](examples/experiments/annotated.solution.json) adds two illustrative questions and protocol notes to the unchanged data. They are authored for this demonstration, separate from the captured bundle. The [original manifest](examples/experiments/research.solution.json) still has neither note.

```powershell
$file = 'docs/examples/experiments/annotated.solution.json'
$map = 'docs/examples/experiments/local.json'
cargo run -p pulse -- solution lineage $file --map $map --experiment seed-grid
cargo run -p pulse -- solution lineage $file --map $map --experiment seed-grid --view coarse --against fine
cargo run -p pulse -- solution capture $file --map $map --state grid-review.json --keep --experiment seed-grid --view fine --sample S013
cargo run -p pulse -- solution lineage grid-review.json --replay --experiment seed-grid
```

The [fresh process test](../tests/solution_lineage_cli.rs) compares the complete live and retained reports, then reconstructs the overlap and SYNAPSE summary with no mapping. An unretained receipt may require `--map` for the pinned inputs. A missing view, unavailable bundle or wrong mode is an error.

In the [experiment window](../ui/src/solution/lineage.rs) choose **Show protocol and coverage**. The report is computed on demand in the workspace reader. Inspect an exceedance to navigate directly to its view and stable sample. Reloading the solution discards the report. The [window test](../ui/src/solution/lineage/tests.rs) checks the two grid spacings, the shared count, the exact S013 destination and the change to a separate workload dataset.
