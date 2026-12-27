# Reopen a selected experiment sample

**Status: current** · checked against the code 2026-12-27

The SEED and SYNAPSE rule bundles can be inspected through a [solution manifest and mapping](examples/experiments/research.solution.json). Capture a named experiment, view and sample to make the selection reproducible across processes. This uses the same receipt and retained archive publication as a document selection.

```powershell
$work = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))
$receipt = Join-Path $work 'seed-fine.json'
$manifest = 'docs/examples/experiments/research.solution.json'
$map = 'docs/examples/experiments/local.json'
cargo run -p pulse -- solution capture $manifest --map $map --experiment seed-grid --view fine --sample S013 --keep --state $receipt
cargo run -p pulse -- solution reopen $receipt
```

The optional receipt field `experiment_selection` names the solution study, experiment and source revision and records the view, local row ID, and scoped row identity. In this example the identity is `physics/seed/D-031@1#S013`. It also records claim and dataset aliases and revisions, the contract rule, the inventory hashes of the two artifacts, and the SHA-256 of exact CSV bytes including line endings. A Git inventory identifies blob objects separately from the CSV digest. The observation is evaluated from the pinned bytes at reopen. The receipt excludes the derived value so it cannot direct replay away from the captured artifacts.

The CLI returns `experiment_selection.status` as `available` with the signed result, inputs and exceedance flag, or `unavailable` with the reason. The pinned selection stays in the receipt either way. `--keep` copies folder data, so a replay can work without a mapping. A Git experiment needs a local mapping containing its captured commit. A missing retained blob or unavailable Git source leaves the selected point unavailable. Reopening retains the original view and sample.

An experiment capture requires all three flags. A row outside the requested view fails before publication. For example, SEED S013 belongs to the fine view and is absent from the coarse view. Document captures use their existing `--select` and optional `--sample` flags. A receipt can contain either selection type. Older document and unselected receipts remain readable.

The [separate-process test](../tests/solution_experiment_replay.rs) captures SEED S013, moves the anomaly to S003 in a temporary new dataset revision, and reopens the original +0.34% point. It also checks the independent SYNAPSE S013 at −1 ms, missing retained bytes with matching live data, a structurally valid but unavailable Git pin, malformed selection flags and inconsistent receipt metadata. The test makes no commits or changes to the baseline. This verifies selection capture and replay. A scientific assessment is a separate action.

A read-only Windows smoke test mapped a temporary SEED solution to this checkout's Git objects. The source commit was `e5a70a392e62b7d576db8016a0aa0d4958bfa02c` and the CSV blob was `f4ed18828528888f9ba033e99eeb97657e37d251`. A separate process reopened S013 at +0.34% with the mapping. Without the mapping it retained the selection and reported it unavailable.

```powershell
rtk cargo test --offline --test solution_experiment_replay --test solution_experiments --test solution_recovery --test solution_replay
```
