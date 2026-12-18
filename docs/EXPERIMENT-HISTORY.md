# Opt-in SEED experiment history

The SEED history fixture already supplies eight authored milestones, two scope descriptions, two run references, and three relation declarations. A native reader can show these beside the independently evaluated bundle after an explicit association. The history is synthetic and provides no occurrence timestamps, recording sequence, individual authors, raw wider-scan input, execution receipts, or locally accepted decisions. Its milestone IDs retain their authored order and meaning. They cannot supply a historical cut in the imported review journal or local editorial ledger. [History fixture](../fixtures/seed/history.json) · [Domain](DOMAIN.md) · [Timeline UX](UX.md)

| Authored record | What the exact bundle can show |
| --- | --- |
| Claim C-017 revision 1 from R-014, “sampled points” | A prior scope description. There is no revision 1 contract, full claim wording, or replayable dataset pin in the history. |
| Revision 2 from R-023, “entire restricted interval” | The explicitly associated contract carries C-017 revision 2 and its interval-wide statement. The history also reports a wider-scan violation at R-019 and identifies its raw file as unavailable. |
| RUN-031 at R-031, coarse, F-042 | The bound coarse view has nine passing observations, with maximum absolute residual 0.16%. F-042’s declared support is qualified as “sampled subset only.” It supplies no proof of the interval-wide statement. |
| RUN-041 at R-041, fine, F-057 | The bound fine view covers 17 points. The explicitly named S013 at \(s = 0.0125\) has residual +0.34% and is the only threshold exceedance. RUN-041 declares shared inputs with RUN-031. The two bound views share nine exact row IDs. The declaration and the computed overlap are distinct facts. |
| C-017@2 tests H-03 | An authored relation mentions H-03. No hypothesis document or evaluated result is supplied for H-03 by this fixture. |

This treatment follows the Domain distinction between the evaluator's finite observations and a wider claim. It also uses distinct milestone and run IDs from the actual fixture as the Domain requires. The run fixture does not establish historical execution, independent replication, a prior wider claim's full wording, or when a particular researcher knew about a result. The deterministic evaluator still owns A01–A05. The history viewer can show the authored scope contrast, but delayed evidence and withdrawal remain separate A06 operations. [Domain SEED example](DOMAIN.md) · [Acceptance](ACCEPTANCE.md) · [Experiment lineage](EXPERIMENT-LINEAGE.md)

## Portable binding

Add one optional declaration to an existing `ExperimentRef` in a separate opt-in example solution. Keep the existing solutions, local mapping and fixtures intact. For the actual file under the existing `seed-data` root, the declaration would be:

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

## Validation and projection

Use a small strict parser for this specific version. Require `synthetic: true`, supported authored milestone statuses and relation kinds, nonempty bounded text and IDs, unique milestone/run/finding IDs within their own types, unique positive claim revisions, and resolvable local references. The bound contract revision must be present in the authored revision list. Validate run milestones and named views, and validate an optional sample against that run's exact view. Validate explicit shared-input run references as prior distinct authored runs and reject cycles. A typed external identifier such as H-03 may be displayed as a declaration with no target navigation. There is no fallback to another claim, sample, experiment, alias, or newer bundle.

Expose an absent declaration, available validated authored history, and unavailable declared history as separate read-only states. Each display of available history retains the synthetic label. The optional history projection should have its own structured error state so malformed or missing optional history does not create an experiment finding or prevent intact deterministic inputs from being read. Repository integrity failures continue to honor normal receipt replay. Omit the declaration and serialized projection when absent so legacy manifests and receipt results keep their shape. The history does not enter the editorial ledger, verification queue or relationship index in this slice.

The reader already captures inventory files under bindings. Add preview recognition only for an explicitly declared JSON history path. In the example the history bytes are already inside the mapped Data root, so attachment adds one small UTF-8 preview and parse. Bound the history preview and collection sizes explicitly; the normal 4 MiB cap is an upper bound and the fixture needs far less. Keep inventory-only reads free of history decode. Avoid loading arbitrary history files or hashing the dataset twice. [Source reader](../src/solution/source.rs) · [Inventory](SOLUTION-INVENTORY.md)

## Acceptance

- Load the opted-in example and verify eight authored milestones, both exact scope descriptions, distinct milestones/runs, S013 in RUN-041 and absent from coarse, declared reuse of RUN-031, nine comparable shared rows, and all three relation declarations. Verify there are no local tasks, findings, or editorial decisions.
- Reopen retained receipt bytes in a fresh process after changing a temporary live copy. The original view and history remain stable. An absent, corrupt, modified, or over-limit history file fails visibly with its own status. A damaged repository remains unavailable through normal replay.
- Substitute a newer contract, different dataset, another history with identical aliases, or SYNAPSE's exact look-alike local IDs. None resolves the binding. Exercise unknown format, duplicate IDs, broken run/milestone/view references, wrong sample view, and invalid shared-run references using temporary copies with recomputed test digests.
- Load the existing unbound solution and confirm identical rule outputs and receipt replay. Keeping a history file inside a mapped repository does not opt in to interpretation.
