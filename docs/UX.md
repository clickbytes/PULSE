# Workspace and interaction specification

The reference is [PULSE_SEED.html](../prototypes/PULSE_SEED.html). Preserve the dense desktop layout, dark neutral surfaces, subtle dividers, violet selection, mint positive cues, amber decisions and rose challenges. Use text and shape alongside color. Borrow familiar IDE docking and command discovery. Make research the default.

| Surface | Destination and behavior |
|---|---|
| Header | HQ / lab switcher, search, back and forward, connection freshness, voice and settings. Ctrl+K searches IDs, terms, tasks and commands. |
| Activity rail | Research, Queue, LINKZ, optional Dev, extensions, widgets. Preserve pending counts across views. |
| Explorer | Projects, saved searches, watched objects, research questions, hypotheses, claims, findings, experiments, datasets, formulas, artifacts and probes. Files belong in Dev. Ctrl+B toggles. |
| Documents | One tab strip scoped to the lab. Open objects from different projects and two revisions of one claim. Store selection, filter, zoom and scroll per document. No global tab per project. |
| Inspector | Single selection previews object or relationship. Enter or double-click opens. Pin for comparison. Back restores previous context. Right click offers permitted actions, also accessible by keyboard. |
| Bottom panel | Agent queue, outputs, decisions and logs. Ctrl+J toggles. Full Queue shows the same records. The composer always displays project, agent, input revision and intent. |
| Status | Lab, active project, repository state when known, pending decisions, offline/demo and stale information. |

At narrow widths collapse peripheral panels into explicit drawers. Never remove the only route to a pending question. Support visible focus, screen-readable names, reduced motion and keyboard equivalents. Ctrl+1 through Ctrl+4 may switch perspectives where available. Resolve collisions with terminal input and host shortcuts explicitly.

## Object details

- Project overview shows question, protocol, changes, disputed claims, affected dependencies, agent work, inbound and outbound probes. Opening a project must not silently retarget a drafted command.
- Claim shows exact wording, domain, assumptions, criterion, version, assessment, evidence for and against, limitations, independent checks, discussion, dependencies, impact and change history.
- Finding shows observation separately from interpretation, uncertainty, limitations, inputs, execution, method, reproducibility steps, artifacts, claims and delivery decisions. Offer reproduce, challenge, compare, visualize, propose, create claim and ask agent. Actions may be unavailable with a reason.
- Run shows inputs, working copy, version, configuration, executor, exit details and resulting artifacts. Never derive confidence from the number of agents.
- Timeline compares wording and assessments independently. Examples R-014 and R-041 show what was known at each point. Display subsequent corrections in a distinct overlay.

## Graphs

Projects shows actual project relationships. Knowledge connects concepts, models and symbols. Evidence explains why a revision was assessed. Impact traverses selected dependency types with a visited set, cancellation and stated limits. Probe routes remain a separate selectable overlay. Clicking an edge explains direction, scope, justification, provenance and reviewer. Offer a table equivalent.

Begin with direct neighbors, group by relation, expose hidden counts and preserve each nonempty evidence category. A visible subset must be marked as a subset. Never imply weight from displayed proportions. Show shared data lineage. Expand, isolate, zoom, fit and find paths first. Later evaluate depth up to six, graph snapshots, cycles, shared assumptions, missing evidence, orphans and saved layouts.

## Data

Link table and plot by stable sample key. Label units, series, transformations, thresholds and uncertainty. Explicitly flag missing data. If a selected point is filtered away keep its identity with Restore source series and disable operations requiring a visible replacement. Start with scatter, residual, line and table. Preserve a figure recipe and artifact hash for export. The demo CSV viewer is separate from project ingestion.

Formula preview changes a parameter locally. Turning the preview into a run captures expression, parameter values, range, units and model revision. Later candidates include error bars, histograms, heatmaps, contours, surfaces, correlations and parameter sweeps. Prioritize a verified use case before each additional viewer.

## Intentional corrections to the HTML

The demo hardcodes SEED at index 4, draws only four lab map projects, keeps separate graph arrays, counts completed tasks as findings and may reopen current data for a historical task. It may shift a selection on filtering, repeat a decision, retain a stale delivery label or notify on unrelated work. Its editor, rules, extensions, terminal and agents simulate behavior. Data disappears on reload. Correct all of these in production. See [R04](../archive/reviews/PULSE_REVIEW_04_PL.md) for reproduction details.
