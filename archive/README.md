# Evidence index

The five reviews are in Polish. Earlier suggestions may have been superseded. Their ratings are judgments with changing criteria. The current handoff documents govern implementation.

| Source | Contents |
|---|---|
| [R01](reviews/PULSE_REVIEW_01_PL.md) | Options, prior art, product rationale and ecosystem boundaries |
| [R02](reviews/PULSE_REVIEW_02_PL.md) · [lab02](lab02/README.md) | Risk register, state model, Linux PTY attempts, optional historical Codex schema inspection |
| [R03](reviews/PULSE_REVIEW_03_PL.md) · [lab03](lab03/README.md) | Reordering, snapshots and reconnect risks |
| [R04](reviews/PULSE_REVIEW_04_PL.md) | Fifteen logic probes on the reference HTML. Run `node archive/lab04/audit.cjs prototypes/PULSE_SEED.html` at the repository root. See lab04/audit.out. Known failures are intentionally captured. |
| [R05](reviews/PULSE_REVIEW_05_PL.md) · [lab05](lab05/README.md) | Recoverable decisions, versioned samples, stress and counterevidence experiments. The review is stored once in reviews. |

The historical HTML sequence is PULSE → PULSE_Cockpit → PULSE_Workspace → PULSE_Research → PULSE_SEED. The first four are in prototypes/history at the repository root. Old scripts and measurements are included for reproducibility. Run each from its own directory as documented. PTY and local CLI probes are optional. No script is executed merely by opening the index.
