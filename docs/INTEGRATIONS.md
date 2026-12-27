# Integrations and authority

**Status: plan** · done: local sample checks, local handoffs between studies and the [control channel](CONTROL-CHANNEL.md); left: a real agent CLI, LINKZ delivery, extensions, MCP and LAMB

## Agent execution

Begin with one deterministic local executor, then one real CLI. Codex, Claude and Qwen are illustrative targets. Record capabilities per adapter and version. Distinguish agent turn, operating-system process, test result, data validity and scientific assessment. Show progress percentages only with a real denominator. State which evidence confirms completion.

Recommended lifecycle: queued → running → awaiting decision / completed / failed / cancelled. Treat unknown or stale confirmation separately. A remote start with lost acknowledgment needs reconciliation by attempt ID. If unsupported, offer a clearly explained manual retry with duplicate risk. A user-approved second attempt gets a separate ID. A duplicate answer to a closed question has no additional effect.

One owner emits a new notification to avoid duplicate speech across clients. Badge the relevant tab, let users mute by lab and choose sound or optional text-to-speech. Avoid reading sensitive content aloud. Do not replay old alerts on reconnect. Keep transcripts, prompts and credentials out of default exports.

## LINKZ

A probe subscribes to an event type, topic, scope and rule revision. A formatting task must not notify a parameter-fit subscriber. Version one is manually reviewed. Show why the candidate matched, the exact approved fragment, recipient, source revision, limitations and dependencies. A project can be stricter than its lab. Do not transfer whole repositories, unrelated conversation or secrets. Recheck access before delivery and on open.

Keep match identity, proposal identity, decision command and execution attempt separate. Several rules may support one proposal. Include purpose when distinguishing separate reviews. Keep origin and route across hops to stop A → B → A. Do not resend the archive on rule changes.

Receiver actions include dismiss, defer, request verification and assess. Sharing an existing finding preserves its identity. A recipient's assessment is separate. Source and recipient see permitted status and reasons. A withdrawal marks affected references for review without deleting audit history. If a probe is disabled, stop new matches and retain the prior decisions.

## Skills, widgets and extensions

A skill defines versioned instructions, inputs, expected output and permissions. A widget displays queries and invokes explicit commands. An extension contributes capabilities such as a viewer or adapter. Start in-process with built-in trusted components. Do not execute discovered project code, hooks or instructions upon opening a directory. Treat content provided by agents or documents as data.

Show global, lab and project configuration, source precedence and effective scope. Support viewing AGENTS.md and CLAUDE.md and eventually editing with diff and stale-write protection. Avoid silently rewriting either. Disable extensions gracefully and preserve the ability to inspect their stored output. Possible widgets include inbox, running agents, latest findings, replication status, data quality, resource usage and model comparison. Detailed widget APIs wait for a second real use.

Optional MCP can expose scoped reads of revisions, neighbors, provenance and pending decisions followed by an explicit verification proposal. It shares the core's validations. An MCP tool description does not grant filesystem or sharing permissions.

## Independent projects

| Project | Cooperation | Independence |
|---|---|---|
| PULSE-LAB | Optional workspace pinning experimental versions | No mandatory build tree |
| LINKZ | Proposal and evidence exchange, with a local review path first | Source-of-truth decisions remain traceable without a running daemon |
| LAMB | Optional typed computation with a reproducible manifest | No dependency on a future language or runtime |
| NERVE | Possible adapter for code navigation and bounded edits | Refresh handles after source or session changes |
| Research templates | Import existing projects or create a blank project | No forced restructuring of repos |

### LAMB direction retained for separate research

The language ambition, a single public Rust crate for scientific work, and typed agent operations are separate hypotheses. A future LAMB Core might expose datasets, units, validation, experiments, analysis, metadata, figures and reproducible reports. Reflection could supply parameter names, ranges and observables to generic PULSE controls. Explicitly declared metadata does not prove a mathematical dependency.

A minimal trial takes one versioned dataset, protocol, model parameters and unit declaration. It returns per-sample values, coverage, diagnostics, artifact digests and a figure recipe. Match the SEED and SYNAPSE reference outcomes before comparing language ergonomics. Measure clean build cost and transitive dependencies even with one public crate.

The LAMB Sentence question about tokens per accepted task requires equal capabilities, discovery, budgets and an independent correctness check. Count failed attempts and repair tokens. Assess standalone learning and a possible Python replacement in different trials. The measurement pilot in the LAMB repository is not a PULSE milestone. See [LAMB hypothesis](https://github.com/clickbytes/LAMB/blob/main/HYPOTHESIS.md) and [Q-0001](https://github.com/clickbytes/LAMB/blob/main/questions/Q-0001.md) for external context. No sibling repository is modified by this package.
