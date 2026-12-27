# PULSE · Research Studio

**Product handoff · 2026-12-15 · Clickbytes · working name**

[Rozwiązania badawcze po polsku](docs/RESEARCH-SOLUTION-PL.md) · [Acceptance evidence](docs/TRACEABILITY.md) · [Polski start](START_PL.md) · [Offline index](START.html) · [Reference prototype](prototypes/PULSE_SEED.html)

PULSE is a local workspace for coordinating research across projects and AI agents. A researcher can inspect why a claim changed, follow the evidence to a specific sample, ask for a check and see what happened to that request in another project. The terminal and code editor are supporting tools.

This repository contains the product specification, interactive design references, synthetic acceptance data, experiments, and the first implementation: a Rust core with a command line (`pulse`) and a window (`pulse-ui`), both of which read real research repositories without changing them. Run the window with `cargo run -p pulse-ui --release -- <path to a research repository>`. What is built and verified is listed in [Architecture, as built](docs/ARCHITECTURE.md#as-built-iterations-1-to-3). Unpack the whole directory and open START.html in a browser. The prototype alone also works offline. Use the original files locally if a repository viewer displays HTML as text.

## Run it

Build with a Rust toolchain. Git sources need `git` on PATH. The [folder-only workflow](docs/OFFLINE-WINDOW.md) also works in a process without Git. Python 3 runs the oracles and control client. Run these commands from this folder.

| What | Command |
|---|---|
| [Research solution demo](docs/RESEARCH-SOLUTION-PL.md) with two studies and shared measurements | `cargo run -p pulse-ui -- docs/examples/solution/research.solution.json --map docs/examples/solution/local.json` |
| [Two publications in one study](docs/RESEARCH-SOLUTION-PL.md#dwie-publikacje-w-jednym-badaniu) sharing the alias C-0013 | `cargo run -p pulse-ui -- docs/examples/peers/research.solution.json --map docs/examples/solution/local.json` |
| [SEED and SYNAPSE](docs/EXPERIMENT-LINEAGE.md) with annotated protocols | `cargo run -p pulse-ui -- docs/examples/experiments/annotated.solution.json --map docs/examples/experiments/local.json` |
| [Declare an experiment](docs/EXPERIMENT-AUTHORING.md) in a [new study](docs/RESEARCH-SOLUTION-PL.md) | Open Setup → Single research → Add binding. Choose the main repository, set the role to Data and select Apply change. Open Experiments → Add experiment |
| [Click through a lab with real data](docs/examples/radiocarbon/README.md): radiocarbon dating, 1949 and 2020 | `cargo run -p pulse-ui --release -- docs/examples/radiocarbon/radiocarbon.solution.json --map docs/examples/radiocarbon/local.json` |
| [Read SEED's synthetic history](docs/EXPERIMENT-HISTORY.md) and inspect RUN-041 | `cargo run -p pulse-ui -- docs/examples/experiments/named.solution.json --map docs/examples/experiments/local.json` |
| Compare the two views of the same SEED dataset | `cargo run -p pulse -- solution lineage docs/examples/experiments/annotated.solution.json --map docs/examples/experiments/local.json --experiment seed-grid --view coarse --against fine` |
| The window on a research repository | `cargo run -p pulse-ui --release -- <path to your local Git repository>` |
| The window with the DevTool theme editor (debug build only; Ctrl+K, type `devtool`) | `cargo run -p pulse-ui -- <path to your local Git repository>` |
| The window with the wgpu renderer (for machines without OpenGL 2) | `PULSE_RENDERER=wgpu cargo run -p pulse-ui --release --features wgpu -- <repo>`; in PowerShell set `$env:PULSE_RENDERER="wgpu"` first |
| The command line | `cargo run -p pulse --release -- inbox <repo>`; every command is in [docs/CLI.md](docs/CLI.md) |
| A keyboard walkthrough of the window | [docs/UI-WALKTHROUGH.md](docs/UI-WALKTHROUGH.md) |
| All tests | `cargo test --workspace` |
| The real window, driven through the control channel | `pwsh -File tools/windows_window.ps1` on Windows; `tools/linux_window.sh` in Docker (header of the script); both also run in CI |
| All the checks of the workflow on your own computer ([docs/LOCAL-CI.md](docs/LOCAL-CI.md)) | `python tools/ci.py quick` and `python tools/ci.py full` |
| The Linux test suite in Docker | `tools/linux_test.sh` (header of the script) |
| The independent oracles | `py -3 -B tools/oracle_real.py`, `py -3 -B tools/oracle_registry.py` |

The window saves local state. Explicit solution exports create a manifest or a session file with optional folder copies. With `--control` the window also writes a token file, `control.port`, `control.log` and screenshots under the write root given ([docs/CONTROL-CHANNEL.md](docs/CONTROL-CHANNEL.md)).

## Follow one observation in the Rust window

The `research-boilerplate` solution file names studies, groups, repositories, binding roles, relative roots and widgets. A separate local mapping locates each Git repository or folder. Groups can organize several studies without owning a repository. Each study has one main repository and can draw records, code, data or references from additional sources.

1. Open the annotated SEED and SYNAPSE demo above. Select **fine · 17** and **First exceedance**. The synthetic SEED sample **S013** exceeds the absolute error threshold. Its absence from **coarse · 9** is a question of coverage.
2. Return to the fine view. In **Setup → History** choose a new snapshot file outside the sources and enable **Keep folder bytes**. Save the snapshot. **Pin selection** records the exact revision and sample for [later replay](docs/SAVED-PINS.md).
3. Use **Draft claim** to [write a claim and optionally attach the exact sample](docs/CLAIM-DRAFTS.md). Use **Checks** for a separate [local verification](docs/LOCAL-VERIFICATION.md). The [research inbox](docs/RESEARCH-INBOX.md) lists work and decisions from an explicitly opened local database.
4. To track a solution over time, enable its [startup review](docs/STARTUP-REVIEW.md) and confirm a visit on a new save. Checking again preserves that reference point.

These are local research actions. Draft export creates an external Markdown file. Local verification, assessment and handoff commands write to a user-selected SQLite database. They do not publish research or submit work to a network provider.

## A five-minute walkthrough of the HTML prototype

1. Open SEED and select C-017. Inspect F-042 and F-057. A finding about nine samples and a counterexample to a broader claim can both be valid.
2. Compare revisions in History. Open the residual chart, select s = 0.0125, then try Queue verification. The agent and clock are simulated.
3. Propose F-042 to SEED-G and inspect LINKZ. Try Queue, Dev, Extensions and Ctrl+K. Reload clears demo edits.
4. Read the [prototype corrections](docs/UX.md) before turning any interaction into a requirement. The mockup deliberately remains an immutable record.

## Read by purpose

| Need | Start here |
|---|---|
| Product and user outcomes | [Product](docs/PRODUCT.md) |
| Workspace, graph, charts and inspection | [UX](docs/UX.md) |
| Data, identity, provenance and time | [Domain](docs/DOMAIN.md) |
| Execution boundaries, technical choices | [Architecture](docs/ARCHITECTURE.md) |
| LINKZ, agents, MCP, skills, LAMB | [Integrations](docs/INTEGRATIONS.md) |
| Choices, risks and unresolved research | [Decision register](docs/DECISIONS.md) |
| Implementation order | [Roadmap](ROADMAP.md) |
| Open work and how far it is | [Issues](https://github.com/clickbytes/PULSE/issues); a goal that takes several has the label `epic` |
| Testable outcomes | [Acceptance](docs/ACCEPTANCE.md) · [Fixture contract](contracts/README.md) |
| The Rust core, its commands and what was verified | [CLI](docs/CLI.md) · [Implementation report](docs/IMPLEMENTATION-REPORT.md) · [Iteration log](docs/ITERATIONS.md) |
| The first read-only window (M2 slice): how it was planned, its keys and its reviews | [Plan of iteration 2](docs/PLAN-IT2.md) · [Keyboard walkthrough](docs/UI-WALKTHROUGH.md) · [Review of the view layer](docs/REVIEW-UI1.md) · [Review of the window](docs/REVIEW-UI2.md) |
| Agents driving the window, its threat model and security reviews | [Control channel](docs/CONTROL-CHANNEL.md) · [Security review](docs/REVIEW-UI3.md) · [Review of iteration 3](docs/REVIEW-CLOSE1.md) |
| Everything the reviews found and where each item stands | [Open items](docs/OPEN-ITEMS.md) |
| Prior work and evidence | [Archive guide](archive/README.md) |
| Instructions for coding agents | [AGENTS.md](AGENTS.md) · [Launch prompt](prompts/INITIAL_AGENT.md) |

## Reproduce the baseline

From this directory run `python3 -B tools/verify.py` or `py -3 -B tools/verify.py` with Python 3.10+. Only the standard library is needed. This verifies the handoff files and synthetic examples. Historical experiments have separate instructions. Python and Node are tools for reproducing prior work, with no proposed runtime dependency for PULSE.

The archive is historical evidence. Current product documents take priority over old reviews and interactive shortcuts. Technical recommendations are revisable. No external accounts, sibling repositories, credentials or submodules are required to explore the package. There is no license grant or release declaration in this handoff.
