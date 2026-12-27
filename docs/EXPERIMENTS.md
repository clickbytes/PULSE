# Read-only rule bundles

**Status: current** · checked against the code 2026-12-27

The [SEED and SYNAPSE example](examples/experiments/research.solution.json) adds an optional `experiments` array to a solution manifest. Each entry names a research node, repository, and the two files that make up a contract v1 bundle. Both repository-relative paths must belong to one Data binding on that study.

```json
{
  "id": "seed-grid",
  "node": "seed",
  "repo": "seed-data",
  "manifest": "manifest.json",
  "dataset": "seed.csv"
}
```

The adjacent [local mapping](examples/experiments/local.json) maps each repository to an existing fixture folder. The bundle manifest’s `dataset.file` must resolve relative to the bundle manifest to the exact declared CSV. PULSE reads the explicit file pair through the same captured-source reader as the solution inventory. Each file has the 4 MiB preview limit. `expected.json` remains a test oracle.

| Built-in method | Signed observation | Threshold policy |
|---|---|---|
| SEED `exp-v1` | `100 × (observed / exp(s) − 1)`, in percent. The table retains `s` and `observed`. | Compare the absolute residual with the declared `0.2` percentage point limit. |
| SYNAPSE `budget-v1` | `latency_ms − limit_ms`, in milliseconds. The table retains both inputs. | Compare the signed residual with the declared upper limit of `0 ms`. |

Coverage and exceedances apply to the selected view. SEED’s coarse view contains nine points with maximum absolute residual `0.16%`. Its fine view contains 17 points, with only `S013` above the absolute limit at `+0.34%`. SEED’s `S013` is absent from the coarse view. SYNAPSE’s `S013` is `−1 ms` and remains below budget. Its `S002` is `+4 ms` and exceeds budget. These are sample observations and coverage, separate from a decision about the claim.

The original row ID is retained in each view. The complete sample identity includes the bundle scope and dataset revision, such as `physics/seed/D-031@1#S013`. Exact provenance also requires the solution source revision, the two artifact hashes, and the rule identifier. Folder inventory file hashes are SHA-256 over file bytes. Git inventory file hashes name Git blob objects and identify the hash algorithm. The contract’s dataset SHA-256 always describes the exact CSV bytes, including line endings, for either provider.

Retained folder replay reads the pinned archive objects and reevaluates the same built-in rule. A Git mapping can read the original commit while its objects remain available. Missing files, digest mismatches, unsupported rules, malformed rows, and out-of-scope paths yield an unavailable experiment. The ordinary measurement check, assessment, and handoff workflows continue to use their existing inputs. Experiment sample browsing does not save a verification task or act on a claim.

```powershell
rtk proxy cargo run -p pulse -- solution inspect docs/examples/experiments/research.solution.json --map docs/examples/experiments/local.json
rtk proxy cargo test -p pulse --test rules --test solution_experiments
```

The tests use temporary copies of the synthetic bundles and recover the original anomaly after the live fixture moves it to another sample. A read-only Windows CLI check also mapped the small fixtures to repository Git objects at `7f9df12` and reproduced the signed SEED and SYNAPSE observations.
