# Recommended implementation boundaries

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

## Responsibilities

- The core validates identity, preconditions and permissions and owns the operation result. Store local changes together with an intent to notify in one transaction. Repeating an operation with the same key returns the prior result. Conflicting reuse is explicit.
- Prefer SQLite for initial records and indexed relationships in both directions. Use small in-database fixtures first. For large external artifacts stage writes, verify checksums, publish only complete references, reconcile interrupted writes and test backup including both metadata and files. Retain schema versions and reversible recovery plans before migrations.
- Expose read models for inspector, list, graph and timeline. Bound queries by relation, page and revision. Cancel impact analysis off the UI thread and reject stale responses. Avoid full-graph refreshes during token streaming. Keep the idle renderer event-driven where possible.
- GUI renders charts, graph and panels. A terminal client may show relation tables and evidence paths. Commands share semantics across surfaces. No separate scripting platform is needed for widgets.
- Start with a local process. Compare a separate session host only if clients must close while work continues. Authenticate local clients, scope access and arbitrate who can write. Keep running process state separate from persisted research records.
- Terminal transport is a byte stream with ordered delivery, resize, backpressure, incremental decoding, explicit ownership and a bounded history. Metadata snapshots may supersede older snapshots. Do not discard terminal bytes under that policy. Evaluate PTY on Linux and ConPTY on Windows. The lab Linux smoke tests do not establish Windows behavior or emulator fidelity.
- A session snapshot includes host epoch, session, turn, attempt, revision, observed time, active questions, process status and test freshness. Reject stale epochs and revisions. Reconcile on reconnect and before acting. Record decision history separately. Silence, inactivity and a visible prompt are insufficient evidence of task success.

## Packaging and evaluation

A clean checkout of PULSE must eventually build without a sibling lab, language compiler, Git submodules, model credentials or cloud service. Measure cold and warm builds, dependencies, installed size, idle CPU, memory, energy where measurable, input latency, graph expansion and reconnect cost on both platforms. Report hardware, OS, data size, warm-up, sample count and tails. Prior SQLite measurements cover only the queries described in R05. They give no frame-rate or native performance guarantee.

## As built (iterations 1 to 3)

The sections above are the original recommendation. This is what exists on 2026-12-15, with the decisions that changed it.

~~~mermaid
flowchart TB
  UI["pulse-ui window (egui, egui_dock)"] -->|draws| View["pulse::view: queue, inspector, retro, revisions"]
  UI -->|changes state only through| Cmd["pulse::command: one registry"]
  Worker["worker thread"] --> View
  UI --> Worker
  Ctl["control channel: loopback, token"] --> Cmd
  CLI["pulse CLI: scan, inbox, evidence, retro, replay, workspace"] --> View
  CLI --> Cmd
  View --> Core["record, relations, registry, timeline, since, rules"]
  Core --> Git["pulse::git: one git cat-file --batch reader"]
  Git --> Repo[("research repository: git objects at a commit")]
  State["state file: window layout, cursors, frozen selections"] --- Cmd
~~~

- Git is the store (D13): PULSE reads objects at a commit through one long-running `git cat-file --batch` process and never needs a checkout. No SQLite yet. PULSE never writes into a research repository; it writes its state file and, only when the control channel is on, a token file, `control.port`, `control.log` and screenshots under the write root the user names.
- Two crates (D20): `pulse`, the core with no GUI dependency, and `pulse-ui`, the window. The window draws only `pulse::view` and changes state only through `pulse::command` (D21; the window shell also uses `pulse::state` for the state file and `Git::short`, D32), so the CLI (`pulse replay`), the window and agents share one set of commands.
- The window loads views on a worker thread; the UI thread runs git only for single explicit actions (D37).
- Agents can drive the real window through the control channel (`docs/CONTROL-CHANNEL.md`), which is off by default, bound to 127.0.0.1 and protected by a per-start token.
- Verified on Windows (local) and Linux (CI, and the real window under Xvfb with `tools/linux_window.sh`). Every view is compared with an independent Python oracle on real repositories (`tools/oracle_*.py`).
- Not built yet: the terminal UI, LINKZ proposals, executor adapters, the session host, MCP. A person has not yet walked the window by keyboard (`docs/UI-WALKTHROUGH.md`).
