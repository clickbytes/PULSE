# Workspace and interaction specification

**Status: current** · checked against the code 2026-12-27

How the window is laid out and driven today. The look is in [THEME.md](THEME.md), the words in [PLAIN-LANGUAGE-PL.md](PLAIN-LANGUAGE-PL.md), how the frame is built (mockup and code) in [UI-FRAMEWORK-PL.md](UI-FRAMEWORK-PL.md). The first reference was [PULSE_SEED.html](../prototypes/PULSE_SEED.html), a demo with simulated data.

## Two windows

`pulse-ui` has two faces until [#33](https://github.com/clickbytes/PULSE/issues/33) is done:

- **The lab window** (workbench), for a lab file: `pulse-ui <lab.solution.json> --map <map.json>`, or Ctrl+Shift+O from a repository.
- **The repository window**, for a git repository of records: `pulse-ui <repository>`. It is the older docked window ([SHELL.md](SHELL.md), [ARCHITECTURE.md](ARCHITECTURE.md#as-built-iterations-1-to-3)). With `PULSE_NEW_FRAME=1` it is drawn in the frame of the lab window instead, with Records on the left, Queue and History at the bottom and Details on the right.

The rest of this document describes the lab window.

## Frame

| Part | What it holds |
|---|---|
| Top bar | Back and Forward (Alt+Left, Alt+Right), the box "Search or type a command" (Ctrl+P), "What needs your attention" with its number, Help (F1), and More: start page, Checks, Inbox, Draft claim, Setup, Refresh (F5), split, Details, bottom panel, window parts, reset of the layout, Projects, PL / EN. Notes such as "Made-up test data" and warnings stand here too. |
| Column of icons | Lab (Ctrl+Shift+E), Find (Ctrl+Shift+F), What changed (Ctrl+Shift+G), Checks, To review, Records; Settings at the foot. Icons carry their words. |
| Left panel | The chosen one of those six, 300 px. Ctrl+B shows or hides it. The Lab panel is one tree of the lab and its projects, seen "By topic" or as "Files". |
| Pages | Tabs, one per opened thing; Ctrl+W closes, Ctrl+\ splits the page in two. A tab keeps its own page state. |
| Right panel | Details of the selected thing, 320 px, F4. Selecting never changes the page. |
| Bottom panel | Needs attention (Ctrl+Shift+M), Check results, Decisions, To do, Log, AI at work (an example only: PULSE runs no AI). 230 px, Ctrl+J. |
| Status bar | The open thing, sources that are not available, and how many of the lab's folders were found. |

Ctrl+Shift+0 resets the layout. The side panels get narrower when the pages would have less than 420 px. Below 928 px of width one column is shown: the icons become a row and the side panels open on request.

Keys for the selected thing: F12 open, Alt+F12 quick look, Shift+F12 "Where is this used?", Ctrl+. "What can I do?". Alt+F shows the names of the window's parts. Ctrl+Shift+P runs a command, Ctrl+K searches the research. F1 lists the keys.

## Pages

Start, Lab overview, Project, Claim, Record, Object details, Finding, Run, Measurements, Formula, History, Compare, Narrowing the claim, Follow-ups, Map of connections, To review, Help, and "How the window is built".

- The claim page is a document made of the records alone (D56): a fact that is not written down makes no sentence, or says that it is not written down; notes say what PULSE calculated and what the history file only describes.
- A project page shows its question, chain and open decisions. Opening a project does not retarget anything that was being typed.
- Confidence is never derived from the number of runs or agents. Results that use the same input data are said not to be separate confirmations.

## Behaviour that holds everywhere

- A state is told by a word or a sign, not by colour alone.
- Every click target has a name, a visible focus and a way from the keyboard; the layout check of D55 watches this ([THEME.md](THEME.md#layout-rules)).
- Nothing looks done without a record. Simulated and only-declared things are marked.
- PULSE does not change the research files it reads.
- A narrow window never removes the only route to a pending question.

## Intended, not built

The first specification also asked for the following. None of it is in the window; what is being worked on is in the [issues](https://github.com/clickbytes/PULSE/issues).

- A header with an HQ / lab switcher, connection freshness and voice.
- LINKZ, a Dev perspective with files and terminal, extensions, widgets, Ctrl+1 to Ctrl+4 for perspectives.
- Saved searches and watched objects in the tree; an agent composer that shows project, agent, input revision and intent.
- Two revisions of one record side by side in the repository window.
- Graphs of projects and of knowledge; impact over chosen dependency types with cancellation and stated limits; probe routes; a table equivalent of every graph; depth up to six and graph snapshots.
- A parameter control on a formula with a run that captures expression, values, range, units and model revision; figure recipes and exports; more kinds of plots.
- On a finding, the actions reproduce, challenge, visualize, propose, create claim and ask agent.

## Intentional corrections to the HTML

The demo hardcodes SEED at index 4, draws only four lab map projects, keeps separate graph arrays, counts completed tasks as findings and may reopen current data for a historical task. It may shift a selection on filtering, repeat a decision, retain a stale delivery label or notify on unrelated work. Its editor, rules, extensions, terminal and agents simulate behavior. Data disappears on reload. Correct all of these in production. See [R04](../archive/reviews/PULSE_REVIEW_04_PL.md) for reproduction details.
