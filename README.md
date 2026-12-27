# PULSE · Research Studio

**Clickbytes · working name**

[Polski start](START_PL.md) · [All documents](docs/README.md) · [Offline index](START.html) · [Reference prototype](prototypes/PULSE_SEED.html)

PULSE is a local workspace for coordinating research across projects and AI agents. A researcher can inspect why a claim changed, follow the evidence to a specific sample, ask for a check and see what happened to that request in another project. The terminal and code editor are supporting tools.

The repository holds a Rust core with a command line (`pulse`), a window (`pulse-ui`), the product specification, design references, synthetic example data and experiments. PULSE reads research repositories and folders and does not change them.

## Start it

You need a Rust toolchain. Git sources need `git` on PATH; the [folder-only workflow](docs/OFFLINE-WINDOW.md) works without it. Python 3 runs the checks and the control client. Run these commands from this folder.

The first example is a lab with real data, radiocarbon dating in 1949 and 2020 ([guide](docs/examples/radiocarbon/README.md)):

```
cargo run -p pulse-ui --release -- docs/examples/radiocarbon/radiocarbon.solution.json --map docs/examples/radiocarbon/local.json
```

On a research repository of your own:

```
cargo run -p pulse-ui --release -- <path to your Git repository>
```

The command line:

```
cargo run -p pulse --release -- inbox <repo>
```

`pulse help` lists every command; [docs/CLI.md](docs/CLI.md) explains them.

| More to try | Command |
|---|---|
| [Research solution](docs/RESEARCH-SOLUTION-PL.md) with two studies and shared measurements | `cargo run -p pulse-ui -- docs/examples/solution/research.solution.json --map docs/examples/solution/local.json` |
| [Two publications in one study](docs/RESEARCH-SOLUTION-PL.md#dwie-publikacje-w-jednym-badaniu) sharing the alias C-0013 | `cargo run -p pulse-ui -- docs/examples/peers/research.solution.json --map docs/examples/solution/local.json` |
| [SEED and SYNAPSE](docs/EXPERIMENT-LINEAGE.md) with annotated protocols | `cargo run -p pulse-ui -- docs/examples/experiments/annotated.solution.json --map docs/examples/experiments/local.json` |
| [SEED's synthetic history](docs/EXPERIMENT-HISTORY.md), run RUN-041 | `cargo run -p pulse-ui -- docs/examples/experiments/named.solution.json --map docs/examples/experiments/local.json` |
| Two views of the same SEED data set on the command line | `cargo run -p pulse -- solution lineage docs/examples/experiments/annotated.solution.json --map docs/examples/experiments/local.json --experiment seed-grid --view coarse --against fine` |
| The wgpu renderer, for machines without OpenGL 2 | `PULSE_RENDERER=wgpu cargo run -p pulse-ui --release --features wgpu -- <repo>`; in PowerShell set `$env:PULSE_RENDERER="wgpu"` first |

## What works today

- **A lab.** A solution file (`*.solution.json`) names studies, groups and repositories; a separate local file says where each repository or folder is. The window shows projects, claims, experiments, measurements, checks and decisions.
- **The claim page is a document** made of the records alone. A fact that is not written down makes no sentence, or the page says that it is not written down.
- **A plain repository** of records opens in a window with a queue, an inspector, evidence and history ([keyboard walkthrough](docs/UI-WALKTHROUGH.md)).
- **The same repository in the look of the lab window** is in progress and off by default. Set `PULSE_NEW_FRAME=1` to try it.
- **Two looks.** The window starts in the grey theme "Readable". The violet theme can be chosen on the Setup page (the gear in the lab window), and the choice is kept.
- **Agents** can read and drive the window through the [control channel](docs/CONTROL-CHANNEL.md), which is off by default.

Local sample checks, assessments and handoffs are written to a SQLite database that you choose. PULSE does not publish research or submit work to a network provider. It writes files when you ask: the window state, solution and mapping files, snapshots, draft claims and, with `--control`, a token file, `control.port`, `control.log` and screenshots.

## Follow one observation

1. Open the annotated SEED and SYNAPSE example. Select **fine · 17** and **First exceedance**. The synthetic sample **S013** exceeds the absolute error threshold. Its absence from **coarse · 9** is a question of coverage.
2. In **Setup → History** choose a new snapshot file outside the sources and enable **Keep folder bytes**. Save the snapshot. **Pin selection** records the exact revision and sample for [later replay](docs/SAVED-PINS.md).
3. Use **Draft claim** to [write a claim with the exact sample](docs/CLAIM-DRAFTS.md), and **Checks** for a [local verification](docs/LOCAL-VERIFICATION.md).

## The HTML prototype

Unpack the whole directory and open `START.html` in a browser; the prototype also works alone and offline. If a repository viewer shows HTML as text, open the local files.

1. Open SEED and select C-017. Inspect F-042 and F-057. A finding about nine samples and a counterexample to a broader claim can both be valid.
2. Compare revisions in History. Open the residual chart, select s = 0.0125, then try Queue verification. The agent and clock are simulated.
3. Propose F-042 to SEED-G and inspect LINKZ. Try Queue, Dev, Extensions and Ctrl+K. Reload clears demo edits.
4. Read the [prototype corrections](docs/UX.md) before turning an interaction into a requirement. The mockup stays as it is.

## Check the repository

| What | Command |
|---|---|
| Quick and full checks on your computer ([docs/LOCAL-CI.md](docs/LOCAL-CI.md)) | `python tools/ci.py quick` and `python tools/ci.py full` |
| All tests | `cargo test --workspace` |
| Handoff files and synthetic examples only, standard library of Python 3.10+ | `python -B tools/verify.py` |

## Where to read on

- [All documents](docs/README.md): product, design, domain, architecture, verification and records.
- Open work is in the [issues](https://github.com/clickbytes/PULSE/issues); a goal that takes several has the label `epic`.
- Coding agents: [AGENTS.md](AGENTS.md).

The archive is historical evidence ([guide](archive/README.md)); current documents take priority over old reviews. No external accounts, sibling repositories, credentials or submodules are required. No license is granted and no release is declared.
