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

The workbench shares v1's tokens, icons, SEED data and document templates through `../model/...` paths in its `files`. It adds:
- its own state;
- the data roots `docinfo`, `problems`, `checks`, `changes`, `reviews`, `impact`, `stacks` and others in `workbench/data/workbench.json`;
- the lab tree, the nodes Details knows and the overview pages in `workbench/data/lab.json` ([docs/EXPLORER-PL.md](../../docs/EXPLORER-PL.md));
- the registry of the window (contexts, places, panels, pages, kinds, relations, actions) in `workbench/data/framework.json` ([docs/UI-FRAMEWORK-PL.md](../../docs/UI-FRAMEWORK-PL.md)). The bars, the panels and the choice of a page read it, and `tools/mockup_framework.py` checks the rest of the model against it;
- the views, panels and documents of the workbench.

Two features exist only in the workbench viewer:
- **Scenarios**, the walkthroughs S-A to S-E and S-G to S-I: `workbench.html#scenario=problem`, or Alt+S to pick one. Each step has a Polish caption.
- **Shots**, which cover every scenario step besides the named states.

The layout is a proposal. The owner decides after seeing it (docs/RESEARCH-MODEL-PL.md §9).

## Files

| File | Holds |
|---|---|
| [schema.json](schema.json) | JSON Schema of every file in this folder |
| [catalog.json](catalog.json) | Component types with their props, actions, conditions, text filters, and the egui code each type translates into |
| [model/mockup.json](model/mockup.json) | Entry point: files in load order, root template, viewport, keys, named start states for screenshots |
| [model/state.json](model/state.json) | Every state variable, with a default and the window field it becomes |
| `model/tokens.json`, `model/icons.json` | Colours, tones, kind colours, fonts and sizes (with names from `ui/src/theme.rs`); the prototype's icon paths (with `ui/src/icons.rs` variants) |
| `model/data/*.json` | Prototype data, each item tagged with what stands for it in PULSE |
| `model/screens/*.json`, `model/documents/*.json` | Templates: the frame, the views, the SEED desk documents, the dialogs |
| `viewer/` | A page that draws the model, built into one file by `tools/mockup.py build` |

## Commands

```
py -3 tools/mockup.py check            # every model: schema, catalog, paths, templates, ids, origins
py -3 tools/mockup.py build            # writes design/mockup/mockup.html and workbench.html (open them in a browser)
py -3 tools/mockup.py build --verify   # fails if a committed page differs from a fresh build
py -3 tools/mockup.py shots [NAME...]  # headless screenshots to %TEMP%/pulse-mockup-shots, next to tools/prototype_shots.py
py -3 tools/mockup.py shots --model design/mockup/workbench --scenario all   # one picture per scenario step
py -3 tools/mockup.py shots --errors   # lists error boxes instead of writing pictures
```

## Model conventions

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
- `{path|text}` fills in a value that is itself a text with `{paths}`, such as a badge of `data/framework.json`.

A literal brace is written `{{` or `}}`.

### Conditions

| Form | Holds when |
|---|---|
| `{"path": "$view", "eq": 4}` | The value equals 4. Also `ne`, `in`, `gt`, `lt`. |
| `{"path": "$toast", "truthy": true}` | The value is set and not empty. |
| `{"all": [...]}`, `{"any": [...]}`, `{"not": {...}}` | Combinations of the above. |

### Actions

Every action comes from the vocabulary in [catalog.json](catalog.json). Arguments that start with `$` or `@` are paths; text arguments are interpolated. An action may carry `when`.

**`show` opens a panel by its name.** It takes the place from `framework.panels`, so a panel can move without other changes. Shots and scenario steps have the same: `"show": ["history"]`. Setting the place directly is an error.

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
