# PULSE mockup model

[prototypes/PULSE_SEED.html](../../prototypes/PULSE_SEED.html) is written as one HTML page whose JavaScript glues strings together. This folder holds the same mockup as an object model:
- the screens are trees of typed components;
- the state is a list of variables;
- the actions form a small vocabulary;
- the data is stored separately and tagged with its origin.

The model exists so the window can be translated from it into egui code one object at a time. The plan is in [docs/PLAN-SEED-UI-PL.md](../../docs/PLAN-SEED-UI-PL.md).

The prototype's data is simulated. A picture of the mockup shows a layout, never a result.

## Two models

| Folder | What it is | Viewer |
|---|---|---|
| `model/` | v1: a faithful copy of the prototype, kept as the reference | `mockup.html` |
| `workbench/` | v2: the IDE-style workbench proposed in [docs/RESEARCH-MODEL-PL.md](../../docs/RESEARCH-MODEL-PL.md) | `workbench.html` |

`mockup.html` and `workbench.html` are build output. They hold everything in one file on purpose, so they open without a server. Never edit them.

The two models do not share files. v1 is frozen, with its own viewer (`viewer/`), [schema.json](schema.json) and [catalog.json](catalog.json). Everything from "Files of v1" down describes v1.

Two features exist only in the workbench:
- **Scenarios**, the walkthroughs S-A to S-E and S-G to S-I: `workbench.html#scenario=problem`, or Alt+S to pick one. Each step has a Polish caption.
- **Shots**, which cover every scenario step besides the named states.

## The workbench: one part per file

The window is made of parts that know only what they are given. Why, and how the window in Rust follows, is in [docs/UI-FRAMEWORK-PL.md](../../docs/UI-FRAMEWORK-PL.md) §9.

| Path in `workbench/` | Holds |
|---|---|
| `mockup.json` | Title, keys, shots and scenarios; all three are lists of commands |
| `framework.json` | The registry: contexts, places, panels, pages, kinds, relations, actions |
| `contexts/<name>.json` | The shared state: `app`, `lab`, `project`, `selection` |
| `commands.json` + `viewer/commands/` | The only way to change a context: arguments, contexts touched, commands run in turn |
| `widgets.json` + `viewer/widgets/` | What each widget takes (props, slots, events); for each one file of code and, next to it, its style sheet |
| `components/{shell,panels,pages,dialogs,parts}/` | What is drawn: one component per file |
| `content/<context>/` | The example data, one file per name; `lab.tasks` is `content/lab/tasks.json` |
| `words/en.json` | Every text a person reads |
| `theme/` | Every colour and icon by name. Grounds, lines and texts are named as in `ui/theme.json`; `theme` says which colour of the window plays the same part. |
| `viewer/style/` | What widgets share (`base.css`), how they sit in a narrower place (`places.css`), the tools of the mockup (`tools.css`) |
| `viewer/core/` | Reading paths, drawing nodes, the store, the context object of a widget |
| `viewer/tools/` | Keys, the origin overlay, the scenario player, the hooks for tests |
| `schema.json` | The form of every file above |

### A component

```json
{
  "id": "panels.tasks", "kind": "panel", "doc": "Things to do.", "origin": "simulated",
  "input": { "tasks": "lab.tasks" },
  "badge": [ ... ],
  "view": [ ... ]
}
```

| Field | Meaning |
|---|---|
| `props` | What the one who draws it must give. A page gets `doc`. |
| `input` | What it follows, each with a name. **This is the only place that names a context.** |
| `state` | Its own state, kept apart for every open page |
| `commands` | The commands its view may run |
| `parts` | Pieces of the view used more than once. A part sees the props and inputs, and what it is given, but not the loops around it. |
| `title`, `tools`, `badge` | What the frame of a panel draws for it |
| `view` | The nodes |

In a view, `@name` reads a prop, an input or a loop variable, `$name` reads the own state and `@w.key` reads a text of `words/en.json`. `@event.x` exists inside the actions of an event.

Local actions are `set`, `toggle` and `reset` for the own state, and `run` for actions kept in the content. Everything else is a command.

### A widget

A widget is one function that gets one object, its context (`viewer/core/cx.js`). Through it the widget reads its props, draws its slots and children, takes colours and icons by name, and fires its events. It imports nothing but the drawing helpers. It never reaches a context, a command, the page or another widget.

Its style sheet has the same name and styles only what the widget draws. The classes begin with the name of the widget: `tree-item`, `tree-item-name`. A sheet says `var(--green)`, never a value. A colour that comes from the data is handed over as `--ink`.

### What `check` refuses

- a component that reads or runs something it did not declare, or declares something it does not use;
- a widget whose code and entry in `widgets.json` disagree, and a command whose code and entry in `commands.json` disagree;
- a text, a colour or a code of the example (C-017, SEED) written into a view or into the viewer;
- a style rule for something its widget does not draw, or with a colour that has no name;
- a path, page, panel, icon, word or row that does not exist;
- a word, a content file, a widget, a command, a component, a colour or an icon that nothing uses.

Each rule has a change that breaks it in `tools/test_mockup_structure.py`.

The layout is a proposal. The owner decides after seeing it (docs/RESEARCH-MODEL-PL.md §9).

## Files of v1

| File | Holds |
|---|---|
| [schema.json](schema.json) | JSON Schema of the files of v1 |
| [catalog.json](catalog.json) | Component types with their props, actions, conditions, text filters, and the egui code each type translates into |
| [model/mockup.json](model/mockup.json) | Entry point: files in load order, root template, viewport, keys, named start states for screenshots |
| [model/state.json](model/state.json) | Every state variable, with a default and the window field it becomes |
| `model/tokens.json`, `model/icons.json` | Colours, tones, kind colours, fonts and sizes (with names from `ui/src/theme.rs`); the prototype's icon paths (with `ui/src/icons.rs` variants) |
| `model/data/*.json` | Prototype data, each item tagged with what stands for it in PULSE |
| `model/screens/*.json`, `model/documents/*.json` | Templates: the frame, the views, the SEED desk documents, the dialogs |
| `viewer/` | The page that draws v1, built into one file by `tools/mockup.py build` |

## Commands

```
py -3 tools/mockup.py check            # every model: schema, catalog, paths, templates, ids, origins
py -3 tools/mockup.py build            # writes design/mockup/mockup.html and workbench.html (open them in a browser)
py -3 tools/mockup.py build --verify   # fails if a committed page differs from a fresh build
py -3 tools/mockup.py shots [NAME...]  # headless screenshots to %TEMP%/pulse-mockup-shots, next to tools/prototype_shots.py
py -3 tools/mockup.py shots --model design/mockup/workbench --scenario all   # one picture per scenario step
py -3 tools/mockup.py shots --errors   # lists error boxes instead of writing pictures
py -3 tools/mockup_clicks.py           # clicks and keys through the workbench pages headless; lists dead clicks and keyboard faults (15 s)
py -3 tools/layout_compare.py          # measures where the panels and their rows stand in workbench.html and in the program's test pictures
```

The workbench page carries the fonts of the program (`ui/assets/fonts`: Inter Regular and Medium, JetBrains Mono NL), so it is drawn as the window is; `tools/mockup_fonts.py` lists the faces. Medium stands for every weight above 450, as the program has no heavier face. The page of v1 carries no fonts.

## Conventions of v1

The workbench kept the conditions, the text filters, the origins and the plan fields below.

### Nodes

A node is `{"type": ..., "props": {...}, "children": [...]}` with optional fields:

| Field | Meaning |
|---|---|
| `id` | Stable dotted id, unique in the model. It becomes the egui id salt and the test name, so every interactive node outside a Repeat has one. |
| `slots` | Named child lists, e.g. a Card's `actions` and `body`. |
| `when` | A condition. The node is drawn only if it holds. |
| `on` | Event → action list: `click`, `dblclick`, `change`, `enter`, `select`, `toggle`. |
| `origin` | Where the node's data comes from. |
| `plan` | Status and phase in the plan. |
| `a11y` | Role and accessible name, when they differ from the label. |
| `note` | Free text. |

Logic nodes take the place of code:
- **`Switch`** draws one case, chosen by the value at `props.on`.
- **`Repeat`** draws `template` once per item of `props.over`. The item is `@name` and its index is `@name_i`. Optional props: `where`, `limit`, `reverse`, `sortBy`.
- **`Use`** draws the template `file.name` with `args`, which the template reads as `@arg`.

### Paths

| Form | Reads |
|---|---|
| `$view`, `$layout[0]`, `$folded[8]` | A state variable |
| `@p`, `@p.n`, `@p_i` | A Repeat item, its field, its index, or a Use argument |
| Anything else | The data root, e.g. `labs[$lab].jobs`, `seed.records['C-017'].title` |

Brackets index lists and maps. The index may itself be a path.

### Text

In text props, `{path}` inserts a value. Filters:
- `{path|count}` counts the items in a list;
- `{path|count:s=done}` and `{path|count:s!=done}` count the items whose field matches or does not match;
- `{path|fixed:4}`, `{path|pct}`, `{path|on_off}`, `{path|upper}`, `{path|lower}`, `{path|join:, }` format a value;
- `{path|text}` fills in a value that is itself a text with `{paths}`.

A literal brace is written `{{` or `}}`.

### Conditions

| Form | Holds when |
|---|---|
| `{"path": "$view", "eq": 4}` | The value equals 4. Also `ne`, `in`, `gt`, `lt`. |
| `{"path": "$toast", "truthy": true}` | The value is set and not empty. |
| `{"all": [...]}`, `{"any": [...]}`, `{"not": {...}}` | Combinations of the above. |

### Actions

Every action comes from the vocabulary in [catalog.json](catalog.json). Arguments that start with `$` or `@` are paths; text arguments are interpolated. An action may carry `when`.

**`simulate` is special.** It marks a prototype behaviour that changes simulated data, such as queuing an agent task, finishing a run, approving or enabling a probe. The viewer only shows a toast, and the translation drops it.

### Origin and plan

`origin` and `plan` pass down to child nodes. Each screen file sets both for its root.

A node needs its own `origin` in two cases:
- its data comes from somewhere else than its parent's;
- it reads data through `bind`, `over` or `{path}` and its parent's origin is `static`.

`origin` takes one of six values:

| Origin | Meaning |
|---|---|
| `static` | Interface text and layout only |
| `simulated` | Prototype-only data or behaviour |
| `recorded` | Stored by PULSE (review journal, editorial store, local checks, Git) |
| `computed` | Derived on every read |
| `declared` | Written by an author in a file such as `fixtures/seed/history.json`; nothing executed it |
| `absent` | PULSE has no such thing |

Owner decision of 2026-12-18:
- declared items are shown with an origin badge;
- a declared run reads "declared, not executed".

The `plan` fields are:
- `status`: `built`, `partial`, `planned` or `out`;
- `phase`: S0–S5, wave3, out or done;
- `pulse`: the closest existing code or data;
- `target`: the egui function, when it is not the catalog's.

### Data

Every key of a data file is a data root, except `$schema`, `id`, `doc`, `origin` and `source`. Two files may not define the same root.

An item the prototype invented carries `real`:
- `{"origin": "declared", "id": "RUN-031", "source": "fixtures/seed/history.json"}` when PULSE has a counterpart;
- `{"origin": "absent"}` when it has none.

Prototype identifiers such as R-031 stay in the mockup data, because they are what the mockup shows. [docs/DOMAIN.md](../../docs/DOMAIN.md) requires the real identifiers in production, so `real.id` holds them.

The frame ([model/screens/shell.json](model/screens/shell.json)) already reads these paths, so the data files must provide them:

| Path | Fields |
|---|---|
| `labs[i]` | `name`, `area`, `projects[]` (`n`, `q`, `dot`: green/amber/mut), `edges[]` (`a`, `b`, `label`, `on`), `jobs[]` (`t`, `p`, `agent`, `s`, `pct`, `result`), `signals[]`, `counts.review` |
| `extensions[]` | `name` |
| `skills[]` | `name`, `text` |

### Rules settled while building the viewer

The checker (`tools/mockup.py`) and the viewer apply these rules, and the translation keeps them:
- **Conditions:** in `eq`, `ne` and `in`, an operand that starts with `$` or `@` is a path, not text.
- **Truthiness:** `truthy` treats a missing value, `""`, `[]` and `{}` as false. The number 0 counts as true.
- **Repeat indexes:** `@x_i` is the item's index in the full `over` list, before `where` or `limit` are applied.
- **Text filter `pct`:** takes a value that is already in percent.
- **Graph events:** `select` fires on a node and provides `@id` and `@kind`. `click` fires on an edge and provides its index `@i`.
- **ProjectMap events:** `select` fires on a project card, `change` on a probe chip, and `click` on the map itself.
- **Legend** is a separate node, not a prop of Graph or Plot.
- **Plot series** take either a data `field` or a function `fn` of x. The formula document uses `fn` to draw the model curve.
- **Strict structure:** the checker rejects `children` on a type whose catalog entry does not allow children, and `on` on a type without actions.

### Comparison with the prototype

`py -3 tools/prototype_shots.py` and `py -3 tools/mockup.py shots` render the same 12 states at 1440×900.

On 2026-12-18, with a threshold of 24, the share of differing pixels was:
- 0.2–0.5% for ten shots;
- 1.8% for claim, from small vertical gaps;
- 2.3% for data, from the table header height.

Other known differences:
- the footer has no flask icon;
- the prototype's simulated progress moves between renders (61% or 62%);
- the breadcrumb link colour differs.

## Translating into egui

| Model | egui |
|---|---|
| Component type | A function: `egui.target` in [catalog.json](catalog.json), or the node's `plan.target`. `egui.now` names the closest code that exists today. |
| Template | A function taking the template's `params` |
| `Switch` | `match` |
| `Repeat` | `for` loop |
| `when` | `if` |
| `state.json` | One state struct; `rust` names each field |
| Actions | Commands applied in one place (the `Command` and `Navigate` pattern in `src/command.rs`) |
| `tokens.json` | `ui/src/theme.rs` tokens |
| `icons.json` | `ui/src/icons.rs` |

Only nodes whose `plan.status` is not `out` are translated. Data comes from the `real` side, never from the mockup's simulated values.
