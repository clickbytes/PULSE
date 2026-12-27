# Architecture, as built and as intended

**Status: current** · checked against the code 2026-12-27. The section "As built" describes the program; "Recommended boundaries" is the advice it started from.

<a id="as-built-iterations-1-to-3"></a>

## As built

~~~mermaid
flowchart TB
  CLI["pulse: command line"] --> Core
  Window["pulse-ui: repository window"] -->|draws pulse::view, changes state through pulse::command| Core
  Lab["pulse-ui: lab window"] -->|solution, verification, rules| Core
  Ctl["control channel: loopback, token, off by default"] --> Window
  Core["pulse: core"] --> Repo[("Git objects at a commit")]
  Core --> Folders[("folders listed by a solution file")]
  Core --> Db[("SQLite verification database, chosen by the person")]
  State["state file"] --- Window
~~~

### Crates and modules

Two crates (D20): `pulse`, the core and the command line, with no GUI dependency, and `pulse-ui`, the window.

| Core (`src/`) | What it does |
|---|---|
| `git`, `record`, `formats`, `registry`, `relations`, `evidence`, `timeline`, `retro`, `since`, `pins`, `inputs`, `inbox`, `workspace`, `rules` | Read research repositories at a commit and answer questions about records, claims and rules. |
| `view`, `command`, `state`, `projects` | What the repository window shows, how its state changes and is kept. |
| `solution` | A lab described by a solution file: sources, snapshots, relationships, experiments, drafts, staleness. |
| `verification` | Local checks, assessments, editorial relationships and handoffs in SQLite. |
| `main.rs`, `verify_cli` | The command line ([CLI.md](CLI.md)). |

| Window (`ui/src/`) | What it does |
|---|---|
| `lib.rs`, `shell`, `panels`, `inspector`, `graph`, `explorer`, `suggest`, `keys`, `model`, `worker` | The repository window: a dock of panels and record tabs. |
| `solution/` (`board`, `workbench_layout`, `authoring` and others) | The lab window: pages, panels, palette, setup. |
| `solution/look/` | The parts the lab window is drawn from: rows, cards, tabs, bars, tables, plot, graph and the document page. `layout_rules` checks their layout. |
| `solution/repo/` | A plain repository in the frame of the lab window. Behind `PULSE_NEW_FRAME=1`, off by default (issues #33, #46 to #57). |
| `theme`, `themes`, `fonts`, `icons`, `devtool` | The look. |
| `control` | The control channel. |

### How it works

- Git is the store of a plain repository (D13): PULSE reads objects at a commit through one long-running `git cat-file --batch` process and never needs a checkout. A solution can also read ordinary folders, so Git is not needed for those.
- SQLite (bundled, `rusqlite`) holds local verification records: attempts, findings, assessments, editorial relationships and handoffs.
- PULSE does not change the sources it reads. It writes files the person asks for: the window state, solution and mapping files from Setup, snapshots, draft claims, the verification database and, with the control channel on, a token file, `control.port`, `control.log` and screenshots under the write root.
- The repository window draws only `pulse::view` and changes state only through `pulse::command` (D21; the shell also uses `pulse::state` and `Git::short`, D32), so the CLI (`pulse replay`), the window and agents share one set of commands. The lab window works directly with `pulse::solution` and `pulse::verification`.
- The repository window loads views on a worker thread; the UI thread runs git only for single explicit actions (D37). The lab window loads and scans in background threads.
- The claim page is a document built from the records alone (D54, D56; `solution/board/claim_page/`, `solution/look/document/`).
- A theme is a set of tokens (`theme.rs`). Two are built into the program (`themes.rs`): "Readable" (`ui/themes/readable.json`), the one the window starts with, and "Violet" (`Theme::default()`). The person chooses on the Setup page and the state file keeps the choice. Debug builds also read `ui/theme.json` and have a theme editor; the other files in `ui/themes/` are profiles for it ([themes](../ui/themes/README.md), D53, D56).
- Agents can drive the repository window through the control channel ([CONTROL-CHANNEL.md](CONTROL-CHANNEL.md)). In the lab window it only takes screenshots.
- Checks run with `tools/ci.py` ([LOCAL-CI.md](LOCAL-CI.md)); the jobs of the hosted workflow do not start at present. Independent Python oracles (`tools/oracle_*.py`) compare the answers on real repositories.
- Not built: a terminal UI, LINKZ delivery, executor adapters, a session host, MCP.

## Recommended boundaries

The advice written before the implementation. It is not a description of the program.

Start with a single local application and a testable core. Logical modules need not be separate crates. Choose the fewest dependencies that meet the acceptance cases. Rust is the preferred implementation language. Prototype the GUI in egui before committing to its text, chart and accessibility behavior.

~~~mermaid
flowchart TB
  GUI[Research GUI] --> Core[Operations and queries]
  CLI[CLI / TUI] --> Core
  MCP[Optional MCP adapter] --> Core
  Core --> Store[Local metadata and artifacts]
  Core --> Queue[Tasks and decisions]
  Core --> Graph[Evidence and relationships]
  Graph --> Link[LINKZ proposals]
  Queue --> Adapters[Executor adapters]
  Adapters --> Local[Local checks / agent CLI]
  Adapters --> Lamb[Optional LAMB analysis]
~~~

### Responsibilities

- The core validates identity, preconditions and permissions and owns the operation result. Store local changes together with an intent to notify in one transaction. Repeating an operation with the same key returns the prior result. Conflicting reuse is explicit.
- Prefer SQLite for initial records and indexed relationships in both directions. Use small in-database fixtures first. For large external artifacts stage writes, verify checksums, publish only complete references, reconcile interrupted writes and test backup including both metadata and files. Retain schema versions and reversible recovery plans before migrations.
- Expose read models for inspector, list, graph and timeline. Bound queries by relation, page and revision. Cancel impact analysis off the UI thread and reject stale responses. Avoid full-graph refreshes during token streaming. Keep the idle renderer event-driven where possible.
- GUI renders charts, graph and panels. A terminal client may show relation tables and evidence paths. Commands share semantics across surfaces. No separate scripting platform is needed for widgets.
- Start with a local process. Compare a separate session host only if clients must close while work continues. Authenticate local clients, scope access and arbitrate who can write. Keep running process state separate from persisted research records.
- Terminal transport is a byte stream with ordered delivery, resize, backpressure, incremental decoding, explicit ownership and a bounded history. Metadata snapshots may supersede older snapshots. Do not discard terminal bytes under that policy. Evaluate PTY on Linux and ConPTY on Windows. The lab Linux smoke tests do not establish Windows behavior or emulator fidelity.
- A session snapshot includes host epoch, session, turn, attempt, revision, observed time, active questions, process status and test freshness. Reject stale epochs and revisions. Reconcile on reconnect and before acting. Record decision history separately. Silence, inactivity and a visible prompt are insufficient evidence of task success.

### Packaging and evaluation

A clean checkout of PULSE must eventually build without a sibling lab, language compiler, Git submodules, model credentials or cloud service. Measure cold and warm builds, dependencies, installed size, idle CPU, memory, energy where measurable, input latency, graph expansion and reconnect cost on both platforms. Report hardware, OS, data size, warm-up, sample count and tails. Prior SQLite measurements cover only the queries described in R05. They give no frame-rate or native performance guarantee.
