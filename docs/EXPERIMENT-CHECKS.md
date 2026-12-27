# Local experiment checks

**Status: current** · checked against the code 2026-12-27

The [experiment browser](EXPERIMENTS.md) displays signed observations from a captured bundle. An explicit check freezes one sample in one declared view. A sample absent from that view cannot be queued. If any exact captured input is unavailable, queuing fails before creating a task.

A frozen experiment task stores the solution manifest digest, bundle scope, claim text and revision, dataset identity and digest, captured manifest and CSV paths and stamps, view coverage, method, and scoped sample identity. It stores the raw numeric operands and threshold as floating-point bit patterns so a later run can recompute the signed observation from the same operands. The method controls the threshold comparison.

| Method | Frozen inputs | Exceedance policy |
|---|---|---|
| `exp-v1` | `s` and the observed value | Compute `100 × (observed / exp(s) − 1)` and compare its absolute magnitude with the declared limit. |
| `budget-v1` | Latency and its budget in milliseconds | Compute `latency_ms − limit_ms` and compare the signed value with the declared upper threshold. |

Both observations retain their sign. The result field reports whether the method’s policy was exceeded. For example, an exponential residual of `−0.34%` exceeds a `0.2` percentage point magnitude limit, while `−21 ms` is within an upper threshold of `2 ms`.

To queue and run the original SEED counterexample in a new local database, run from the checkout root.

```powershell
$experimentRun = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ("pulse-experiment-" + [guid]::NewGuid()))
$receipt = Join-Path $experimentRun.FullName 'seed.json'
$database = Join-Path $experimentRun.FullName 'checks.sqlite'
cargo run -p pulse -- solution capture docs/examples/experiments/research.solution.json --map docs/examples/experiments/local.json --state $receipt --keep --experiment seed-grid --view fine --sample S013
$queued = cargo run -p pulse -- verify queue $database --id seed-queue --receipt $receipt --actor Researcher | ConvertFrom-Json
cargo run -p pulse -- verify run $database --id seed-run --task $queued.task --attempt $queued.attempt
```

`verify queue --receipt` reads either an experiment pin or the existing document and sample pin. Legacy measurement tasks keep their serialized shape and input hashes, so existing command IDs still replay their recorded requests. `run` records the observation. Proposal (`verify propose`) and assessment (`verify accept` with `--finding`, `--reason`, `--reviewed` and `--meaning`) remain separate actions, and a retry starts another attempt with the same frozen inputs. [Experiment handoffs](EXPERIMENT-HANDOFF.md) require the explicit `propose_experiment` action. Document measurements keep the existing handoff action and payload.

The tests cover a retained receipt after the live SEED anomaly moves to a different sample, rejection after loss of a retained artifact, exact replay and a new verification attempt, the two signed policies, and a pre-existing SQLite measurement command. See [process recovery](VERIFICATION-RECOVERY.md) for interruption and repeat-command evidence.
