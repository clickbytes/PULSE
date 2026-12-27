# Opt-in SEED experiment history

**Status: current** · checked against the code 2026-12-27

The SEED history fixture already supplies eight authored milestones, two scope descriptions, two run references, and three relation declarations. The reader shows these beside the independently evaluated bundle after an explicit association. The history is synthetic and provides no occurrence timestamps, recording sequence, individual authors, raw wider-scan input, execution receipts, or locally accepted decisions. Its milestone IDs retain their authored order and meaning. They cannot supply a historical cut in the imported review journal or local editorial ledger. [History fixture](../fixtures/seed/history.json) · [Domain](DOMAIN.md) · [Timeline UX](UX.md)

| Authored record | What the exact bundle can show |
| --- | --- |
| Claim C-017 revision 1 from R-014, “sampled points” | A prior scope description. There is no revision 1 contract, full claim wording, or replayable dataset pin in the history. |
| Revision 2 from R-023, “entire restricted interval” | The explicitly associated contract carries C-017 revision 2 and its interval-wide statement. The history also reports a wider-scan violation at R-019 and identifies its raw file as unavailable. |
| RUN-031 at R-031, coarse, F-042 | The bound coarse view has nine passing observations, with maximum absolute residual 0.16%. F-042’s declared support is qualified as “sampled subset only.” It supplies no proof of the interval-wide statement. |
| RUN-041 at R-041, fine, F-057 | The bound fine view covers 17 points. The explicitly named S013 at \(s = 0.0125\) has residual +0.34% and is the only threshold exceedance. RUN-041 declares shared inputs with RUN-031. The two bound views share nine exact row IDs. The declaration and the computed overlap are distinct facts. |
| C-017@2 tests H-03 | An authored relation mentions H-03. No hypothesis document or evaluated result is supplied for H-03 by this fixture. |

This treatment follows the Domain distinction between the evaluator's finite observations and a wider claim. It also uses distinct milestone and run IDs from the actual fixture as the Domain requires. The run fixture does not establish historical execution, independent replication, a prior wider claim's full wording, or when a particular researcher knew about a result. The deterministic evaluator still owns A01–A05. The history viewer can show the authored scope contrast, but delayed evidence and withdrawal remain separate A06 operations. [Domain SEED example](DOMAIN.md) · [Acceptance](ACCEPTANCE.md) · [Experiment lineage](EXPERIMENT-LINEAGE.md)

## Portable binding

The [explicit example solution](examples/experiments/history.solution.json) adds an optional `history` declaration to `seed-grid`. The two original experiment solutions, local mapping and baseline files remain unchanged. The example uses these exact inputs from the `seed-data` root.

```json
{
  "format": "seed-history-v1",
  "path": "history.json",
  "sha256": "6268e1f4f33879420e289a556af6450618a421dfba1dd0e40da55a6fbee867e0",
  "contract_sha256": "6896046807e927d4105ddbe22770edd924ca558b12e246be2195b30cd6b5523b",
  "dataset_sha256": "4542a486e38f903d52df95148932935334e1badce391fd8471bd8ae2209dd2b7",
  "artifact_experiment": "EXP-03"
}
```

Attach it to the explicitly scoped `seed-grid` experiment. Its solution manifest names the study, repository, contract and dataset paths. The declared history path must be safe, distinct from other experiment artifact paths, and inside the same Data binding as the contract and dataset. Match the payload's declared experiment label and claim alias against the binding and exact evaluated contract after all hashes pass. The portable manifest is the author of the association. Hashes make that association reproducible for the chosen receipt and prevent remapped or newer bytes from borrowing its history. They supply no signer identity or certification of the authored statements. [Experiment declarations](../src/solution/experiment.rs) · [Manifest validation](../src/solution/manifest.rs) · [SEED contract](../fixtures/seed/manifest.json)

Use raw SHA-256 for the three declared digests. Preserve normal provider source stamps and byte counts in the projected provenance, since Git source stamps represent blob objects and are not the raw SHA-256 binding. Validate raw contract and history digests from the verified UTF-8 previews and the dataset digest by reusing the hash already verified by evaluation. The view provenance should identify the exact solution lab, solution, study, repository and revision, the three artifact paths and stamps, and the scoped bundle/claim/dataset identity. A receipt pin can then reopen the same binding and report missing or incorrect history explicitly even when a newer live workspace resolves.

## Names in the lab file

An experiment of the lab file may carry a `name` and a `summary` for itself, its claim (`claim`, which also names the `revision`) and its question (`lineage.question`), and for its runs, its results and its data set (`data`) (D47). Runs and results are named by their ids in the history. All are optional; the codes stay beside the names. A name is one line, and no words are blank. A build from before the last three fields refuses a lab file that has them.

```json
"runs": {"RUN-041": {"name": "Fine check, every point"}},
"results": {"F-057": {"name": "Fine points: S013 is over the limit"}},
"data": {"name": "Made-up values compared with exp(s)"}
```

## Real histories

The format `research-history-v1` has the same fields and checks. Its file states with `synthetic` whether the data are made up, so published data can be declared too. `seed-history-v1` still accepts made-up data only. Example: [radiocarbon dating](examples/radiocarbon/README.md).

## What a claim's scope covers

A revision in `revision_history` may carry `covers`, which is `points` or `range`: whether the claim at that revision speaks of the checked points only or of a whole range.

```json
{"revision": 2, "from": "EX-1", "scope": "the last 9,000 years", "covers": "range"}
```

The field is optional. Without it nothing is recorded, so the window raises no row about a range; it does not guess from the wording of the scope (D48). The SEED history is a baseline fixture and does not carry it. A build from before the field refuses a history that has it.

## Validation and projection

The parser is small and strict. It requires `synthetic: true` for `seed-history-v1` (`research-history-v1` states it either way), supported authored milestone statuses and relation kinds, nonempty bounded text and IDs, unique IDs across milestones, runs and findings, unique positive claim revisions, and resolvable local references. The bound contract revision must be present in the authored revision list. Validate run milestones and named views, and validate an optional sample against that run's exact view. Validate explicit shared-input run references as prior distinct authored runs and reject cycles. A typed external identifier such as H-03 may be displayed as a declaration with no target navigation. There is no fallback to another claim, sample, experiment, alias, or newer bundle.

The optional projection is omitted when history is undeclared. The [source reader](../src/solution/source.rs) only requests the history preview for a declared JSON path. The ordinary preview has a 4 MiB limit. The [history parser](../src/solution/experiment/history.rs) accepts at most 64 KiB with 1–128 entries per collection. [Inventory](SOLUTION-INVENTORY.md) remains independent of the history parser. More than one study can explicitly refer to the same history source. Each association checks its own bundle and pins independently.

## Inspect the synthetic record

Run these commands from the PULSE checkout with the local binary available. The file they open is the example above plus names in words, which the window shows beside the codes.

```powershell
$solution = "docs/examples/experiments/named.solution.json"
$map = "docs/examples/experiments/local.json"
pulse solution history $solution --map $map --experiment seed-grid
pulse solution history $solution --map $map --experiment seed-grid --run RUN-041
pulse-ui $solution --map $map
```

The general CLI query gives `pin`, `history` and `recomputed`. History status is `not_declared`, `available` or `unavailable`. The latter includes a reason. The intact contract and CSV remain independently evaluable when the optional history is malformed. Losing a captured repository or the contract itself prevents this read. Selecting a run requires an available history and the exact declared run ID. A finding ID, milestone or a run of another experiment cannot select a row.

With `--run RUN-041`, the result separates the authored milestone, declaration and finding relations from the recomputed view, sample and overlap with the explicitly named shared-input view. `RUN-031` has no selected sample. A null sample leaves all nine coarse points available through the view. The window shows **Show declared history** alongside the protocol. Opening a declared view does not create an attempt, assessment or evidence edge.

## Follow a claim in Research

The Lab tree in a solution with a history declaration exposes the bound claim revision under its project. Select a row by clicking it or moving focus with the arrow keys to update **Details**. Double-click the row or press Enter to open its tab. The claim text and revision come from the evaluated contract. The finding and run pages show the authored relation and run declaration, and the sample page shows the independently recomputed observation and its CSV source. For SEED, follow **C-017@2 → F-057 → RUN-041 → fine / S013**. Switch to **coarse** to see that S013 is absent, then return to **fine** to see the same observation. **Back** returns through those views and pages.

Research also opens canonical Git records in the existing Records inspector and returns to the originating card. The SEED claim comes from an experiment contract, so its path ends in the sample and CSV source in Research. Opening a plain repository of records in the new window is tracked in issue #33.

## Replay in a new process

```powershell
$receipt = Join-Path $env:TEMP ("pulse-seed-" + [guid]::NewGuid().ToString() + ".json")
pulse solution capture $solution --map $map --experiment seed-grid --view fine --sample S013 --state $receipt --keep
pulse solution history $receipt --replay --experiment seed-grid --run RUN-041
```

Keep the receipt and its adjacent `.files` directory together. [CLI process tests](../tests/solution_history_cli.rs) change the live history and CSV after capture, then remove and restore one archived blob. Even a matching live history cannot supply a missing retained blob. [Core cases](../tests/solution_history.rs) cover opt-in, bad references, missing data, digest checks and view membership.

## Acceptance

- Load the opted-in example and verify eight authored milestones, both exact scope descriptions, distinct milestones/runs, S013 in RUN-041 and absent from coarse, declared reuse of RUN-031, nine comparable shared rows, and all three relation declarations. Verify there are no local tasks, findings, or editorial decisions.
- Reopen retained receipt bytes in a fresh process after changing a temporary live copy. The original view and history remain stable. An absent, corrupt, modified, or over-limit history file fails visibly with its own status. A damaged repository remains unavailable through normal replay.
- Substitute a newer contract, different dataset, another history with identical aliases, or SYNAPSE's exact look-alike local IDs. None resolves the binding. Exercise unknown format, duplicate IDs, broken run/milestone/view references, wrong sample view, and invalid shared-run references using temporary copies with recomputed test digests.
- Load the existing unbound solution and confirm identical rule outputs and receipt replay. Keeping a history file inside a mapped repository does not opt in to interpretation.
