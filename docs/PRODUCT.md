# Product charter

**Status: plan** · done: a local window and command line over research files; left: agent requests to outside tools, sharing between projects and the rest in the [issues](https://github.com/clickbytes/PULSE/issues)

## Purpose

A researcher managing independent repositories, simulations and concurrent agent sessions needs to answer three questions quickly. What needs my decision? What exact evidence supports this conclusion? What changes if the evidence is revised?

The differentiating workflow is tracing a conclusion across files, versions, people, agents and experiments. We call that workflow the **Research Debugger**. Whether it saves time compared with existing tools remains an empirical question.

## Workspace

- HQ groups labs, e.g. Clickbytes. Its overview aggregates pending decisions, new challenges, blocked work and disconnected sessions without copying every dataset.
- A lab is the research equivalent of a solution, e.g. Physics / Theory of Objectivity. It defines a default sharing boundary. A project may impose narrower permissions.
- A project is an investigation with one or more local workspaces. Accept a folder without Git, a repository, worktree or optional submodule. Separate identity from path and remote URL.
- Start with one research template. Treat research-boilerplate or ResearchGraph as possible import sources. Preserve existing layout and avoid rewriting user instructions on discovery. A blank investigation must work.
- Tracks, hypotheses, claims, observations, experiments and artifacts form a graph. A tree is a useful navigation projection. Multiple projects can refer to one observation without creating additional observations.

## Target day

At launch, show changes since the last confirmed visit. A challenged claim presents the new observation, former scope and impact. The researcher follows an evidence edge, compares two revisions and selects a particular measurement. They send a bounded request to an available agent, work elsewhere and receive a single decision notification. An agent result opens as a proposed finding. The researcher records an assessment and shares a permitted fragment with another project. Later, opening the original request resolves the same data even if the default branch has moved.

## What success means

The user can distinguish a narrower observation from a wider claim, recover historical context and identify the destination and consequences of a decision without reading raw logs. Measure elapsed time, actions, unnecessary view switches, lost context, false alerts, mistaken versions and mistaken recipients against the user's existing workflow. A silent substitution of evidence or an unintended transfer is release blocking.

## Scope boundaries

Local single-user use first. Windows and Linux are targets. English UI follows the prototype. Keep room for localization. External agents may require network access under their own configuration. Core inspection should remain available offline.

A full IDE, mandatory cloud, autonomous cross-lab knowledge sharing, a new runtime, public extension marketplace and a new programming language are outside the first delivery. Do not start a dedicated Electron replacement. Reconsider additional technology only after a measured gap. The next real investigation is intentionally unassigned.
