# Review of look round 3 (commits 1823e69, 09e22a5, a010261)

**Status: record** of 2026-12-17 · not updated

Scope: `git diff c8147ba HEAD` for `ui/` and `tools/`, checked against the sections "Specyfikacja docelowa", "Fala 1" and "Fala 2" of the round-3 plan. Visual checks on `ui/tests/snapshots/*.png` (palette, gallery, window_c0013, window_queue_selected, window_suggest, window_help, window_projects, window_narrow, window_wide, window_relations_c0013, window_history_c0012, window_retro_c0012) and on the real-window capture `windows-c0013.png`; 300% nearest-neighbour crops of the header, the Inspector head, the Queue rows and the Explorer top. Old snapshots were compared through `git show c8147ba:...`. I did not run the test suite and did not edit source. `cargo clippy -p pulse-ui --all-targets -- -D warnings` is clean (exit 0; the only output is the NTFS hard-link cache warning).

Overall: the system is in. One id style, Lucide icons at a 1.5 px stroke, four type sizes, neutral surfaces and status colours that stay on statuses all hold on screen. The faults are a few violet leftovers, one surface rule that was not implemented as specified, a regression in the Inspector layout, and fragile or leftover code around the icon and tab helpers.

## Findings

| # | Severity | Where | Summary |
|---|---|---|---|
| 1 | Spec deviation | `panels.rs:1267`, `theme.rs:284` | Violet is still used for two non-interactive things in the Keys dialog |
| 2 | Spec deviation | `shell.rs:~404` (`fill = theme::PANEL`) | The Queue is on PANEL, not CHROME; Explorer, Queue, Inspector, Evidence, History are now one surface |
| 3 | Defect (layout regression) | `inspector.rs:~389` | The statement moved above Show relations and DIRECT RELATIONS; relations are pushed below the fold |
| 4 | Spec deviation | `icons.rs` (Clock, Branch, File, Arrow, ...), `inspector.rs:51-60` | Dead icons including the three old colliders; a hand-painted "absent" icon; the `Cube` and `Projects` pair |
| 5 | Spec deviation | `inspector.rs` relations rows, Evidence "also supports" | Id style is not uniform: relations ids have no kind icon, "also supports" ids are plain muted text |
| 6 | Nit | `panels.rs:77,804,885` | `Color32::from_rgb` and `Color32::WHITE` outside `theme.rs`; the Fala 2 exit criterion is not met |
| 7 | Nit | `widgets.rs:436,422`, `icons.rs:470` | Leftovers: unused `_kind` parameter, `ID_FONT()` as a function with `allow(non_snake_case)`, stringly icon names that fail silently |
| 8 | Nit | `widgets.rs:42,137` | `paint_tab` and `tab_title` decide "record tab" from the title text |
| 9 | Nit | `inspector.rs:307` | `first_paragraph` heuristic and raw Markdown in the paragraph |
| 10 | Nit | `theme.rs:16` | `TEXT_3` is #93959d, the spec says #90929a |
| 11 | Nit | `theme.rs:27`, palette.png, graph nodes | Claims lilac (#d3aee4) is close to the interaction violet (#bcb3fa) |
| 12 | Nit | `ui/tests/explorer.rs` | The "No projects in the list" text is no longer asserted anywhere |
| 13 | Nit | `graph.rs:33-45`, `main.rs:73` | Local colour aliases in the graph; window icon violet #ad96ff is not a token |
| 14 | Nit | `inspector.rs:226` | The status-change link ends in a text glyph "\u{2197}" instead of the arrow-up-right icon, at a different size from other links |

### 1. Violet that is not interaction (spec deviation)

Evidence: `window_help.png`: every key label (Ctrl+K, J / Down, F5 ...) is set in violet mono, and the Keys title band is tinted violet. Code: `panels.rs:1267` `ui.label(mono(c.key).color(ACCENT_TEXT))`; the title band comes from `visuals.widgets.open.weak_bg_fill = SELECTED` (`theme.rs:284`), which egui also uses for a window's title bar. The plan lists violet for selection, focus line, links, primary action, logo, active rail icon only. Neither a key label nor a dialog title is any of these. Other violet found and allowed: logo and PULSE word (`panels.rs:160`), the rail's active icon and left edge, the focus line of the focused tab (`widgets.rs:106`), the selection bar and fill of rows, links ("Add project", "N status change", project folder links at `panels.rs:945`), Show relations (soft fill, accent text), the `Open` button fill, the "2 hops" chip, separator hover. The graph's centre glow (`graph.rs:232`, ACCENT_SOFT) is violet too; it marks the selected record, so I count it as selection.
Fix: key labels in `TEXT_2` (still mono, they are code-like) in `panels.rs`; give the Keys window its own title frame (OVERLAY, no violet) or set `widgets.open.weak_bg_fill` to `HOVER` in `theme.rs::apply` and let the explicit `SELECTED` fills in `panels.rs`/`widgets.rs` carry selection.

### 2. Surfaces: Queue and graph canvas (spec deviation)

Spec: `CHROME` is "szyna, naglowek, pasek zakladek, pasek statusu, plotno grafu i kolejki"; `PANEL` is the dock panels. Code: `shell.rs` fills every tab with `theme::PANEL`; the graph paints its own CHROME canvas, the Queue does not. Pixel samples of `window_c0013.png`: Explorer body, Queue body, Inspector body, History body and Evidence body are all #18191f; only the 1 px separators distinguish them, where round 2 had TREE, CANVAS, INSPECTOR as three tones. Visible in `window_wide.png`: the Explorer column, the Queue and the Inspector read as one sheet. The layers chrome (#111218) / panel (#18191f) / raised (#212229) / overlay do read correctly, and the active tab text and top line merge cleanly with the panel.
Fix: in `shell.rs`, `Tab::Queue` (and the empty area around the table) on `CHROME`; keep the active-tab fill rule by drawing the Queue tab on CHROME as well, or decide with the owner that one PANEL surface is intended and update the plan and docs/THEME.md.

### 3. Inspector: statement placement (defect, layout regression)

Evidence: `window_c0013.png` against the old snapshot. Round 2 showed the title, the pill, Show relations, DIRECT RELATIONS (a full row of ids), then the paragraph. Now the paragraph (7 lines for C-0013) comes first, so Show relations moves from y=280 to y=433 and DIRECT RELATIONS shows one row clipped at the dock bottom; in `window_queue_selected.png` (T-0001) the paragraph is 9 lines, "Direct relations" is cut to its caption and the relations are not visible without scrolling. The plan asked to show the full paragraph with its list or nothing, not to move it. The diff (`inspector.rs:386-396`, the removed block at 407-424) moved it above the button.
Fix: restore the order (title, pill, Show relations, DIRECT RELATIONS, paragraph, FIELDS) in `inspector.rs`, or cap the paragraph at about 4 lines with a "more" affordance if the owner wants it above.

### 4. Icons: one icon per concept (spec deviation)

Evidence: `gallery.png`, `icons.rs`. The enum still holds `Clock`, `Branch`, `File`, `Arrow`, `Voice`, `Code`, `Gear`, `Terminal`, `Enter`, `Expand`, `Play`, `Pause`, `Alert` and `Cube`, and the gallery shows them (clock, branch, file are the three colliders the plan wanted gone). Grep finds no use of Clock, Branch, File, Arrow, Voice, Code, Gear, Terminal, Enter, Expand, Play, Pause by name outside `icons.rs`; `Alert` is reached only through `for_kind("absent")`, which no caller passes while the real absent state paints its own icon by hand (`inspector.rs:51-60`: a circle and a slash at stroke 1.8, drawn by the painter, plus a `Frame` stroke of 1.5). That is a sixth, unnamed icon and the "absent" concept has two meanings (`Alert` in the table, circle-slash on screen). Project has two icons: `Cube` for project rows in Explorer (`explorer.rs:81,104`) and `Projects` (folder) on the rail. The uniqueness test (`icons.rs:527`) only checks that Lucide names differ, so it cannot catch a concept shown with two icons or an unused icon. The unlabelled third rail icon (`Link`, "LINKZ", disabled) has no row in the plan's table.
Fix, in `icons.rs`: delete the unused variants and `DEFS` rows (keep what a caller uses), draw the absent banner with one Lucide icon (for example `ban`) through `icons::paint`, decide whether projects are folder or cube, and extend the test so every `Icon::ALL` member is referenced (or add the missing ones to a "used by" list asserted against the code).

### 5. Id style uniformity (spec deviation)

Where it holds: Explorer rows, Queue, Inspector header, Evidence list, History, suggestions, breadcrumbs, record tab title, graph node ids are all Inter SemiBold 13 in TEXT with the kind icon in front (`widgets.rs:422`, `suggest.rs:284`, `panels.rs:706,1162`, `graph.rs:341`). Deviations: (a) the Inspector's DIRECT RELATIONS values ("S-0001 S-0003 ...", `window_wide.png`) are bold white ids without a kind icon, while the Evidence rows below show the same S-ids with the green book icon; (b) "also supports: C-0006, C-0014" in Evidence is regular-weight `TEXT_3` text; (c) the Keys dialog and hashes use mono, which is allowed (hashes, code). (b) is prose and can stay; (a) is a real inconsistency.
Fix: `inspector.rs` relation rows through `record_row` or `kind_mark` + `id_label`; leave (b) or set it in `TEXT_2`.

### 6. Literal colours outside the token file (nit)

`grep Color32::from_rgb` outside `theme.rs` finds `panels.rs:77` (`lighten`, computes a pale colour for pill text) and `Color32::WHITE` at `panels.rs:804` (project name in the dialog) and `885` (Open label). The Fala 2 exit criterion says no `from_rgb` outside `theme.rs`. Fix: move `lighten` into `theme.rs` (or give statuses explicit `*_TEXT` tokens), and use `TEXT` for the two white literals.

### 7. Leftovers and fragile API (nit)

- `widgets.rs:436` `id_label(ui, id, _kind)`: `_kind` is unused after the style change; callers still pass it. Drop it (all call sites in `inspector.rs`, `panels.rs`, `suggest.rs`).
- `widgets.rs:422` `pub fn ID_FONT()` with `#[allow(non_snake_case)]`; make it a snake-case function `id_font()` (or a function returning a `FontId` const-like helper) in `widgets.rs` and fix callers.
- `widgets.rs:23-29` `paint_icon(name: &str)` and `icons::from_name` keep the stringly path: an unknown name paints nothing and nothing complains (an icon that vanishes is invisible in review). `TreeRow.icon`, `TabMark.icon`, `Tab::icon()` and `kind_icon` still pass strings, and `from_name` keeps legacy aliases ("panel", "folder", "question", "task"). Fix: pass `Icon` in `TreeRow`, `TabMark` and `Tab::icon`, and drop the aliases; at least `debug_assert!` that the name resolves.
- Stale comment `inspector.rs:57` says the fonts have no absent glyph so the icon is painted; it goes with finding 4. `graph.rs:33` still speaks of "docs/THEME.md section 3" and a "violet glow".

### 8. `paint_tab` decides a record tab from the title (nit)

`widgets.rs:42` (`tab_title`) and `:137` (`paint_tab`) call `panels::looks_like_id(title)`: letters, a dash, digits. It works for today's ids and tab names (Explorer, Queue, Relations, Inspector, Evidence, History contain no dash), but it is a text heuristic living in two places, and `tab_title` must make the title transparent while `paint_tab` redraws it; if the two disagree (a future tab "Q-1" or a record kind with a different id shape) the title is invisible or doubled. `TabMark` already carries `icon`; add a `record: bool` set from `Tab::Record(..)` in `shell.rs` and pass it into both functions.

The per-size icon stroke cache (`icons.rs:432`) is fine: the key is (icon, stroke in steps of 0.25), bounded by about 11 strokes per icon, and the leak is one string pair per entry; `stroke_for` gives 1.5 px at 14, 16, 20 and 24 px, confirmed by the crops.

### 9. `first_paragraph` (nit)

`inspector.rs:307`: a paragraph ending in a colon pulls in the next paragraph. It fixes T-0001 (the full list shows) but is a heuristic: a body whose first paragraph ends in ":" followed by a long section pulls it all in, and the unit test covers only two cases. The result is also shown as raw text: `window_queue_selected.png` prints a Markdown link to HYPOTHESIS.md (brackets and target) and a backtick command verbatim. The statement path (`i.statement` present) ignores it. Fix: cap the joined text (about 8 lines) and strip Markdown link and code markers, in `inspector.rs`; add a test for a trailing colon at the end of the body.

### 10. `TEXT_3` value (nit)

Spec #90929a (5.6:1 on PANEL, 5.1 on RAISED); code #93959d, slightly lighter. The contrast test passes at 4.5 on all six surfaces. If this was chosen on purpose (for SELECTED/HOVER), record it in docs/THEME.md; otherwise set the spec value in `theme.rs:16`.

### 11. Claims colour versus accent (nit)

Evidence: `palette.png`, breadcrumb and Inspector crops: the claims icon (#d3aee4, hue 315) sits next to violet links and selection (hue about 285); at 16 px the quote icon in the breadcrumb and the Inspector head reads as "accent" at first glance, and all claim nodes in the graph have a lilac ring and tinted fill like the violet glow behind C-0013. This is the spec's choice, but it weakens "violet only means interaction". Fix, if desired: move claims to a pinker hue (about 340) in `theme.rs` and check the contrast test.

### 12. Test asserts less (nit)

`ui/tests/explorer.rs`: the old assertion that "No projects in the list. Ctrl+O adds them." is shown was replaced by its negation plus the new "Ctrl+O adds more projects." The `shown == 0` branch (no repository, empty list) at `explorer.rs:~68` has no test. The count (`PROJECTS · 1`) and the new text are covered. Fix: a test of the empty Explorer (no repository open) in `ui/tests/explorer.rs`. The accessible names of the rows, buttons and bands that `control_client.py` and the tests click are unchanged; the `control_client.py` change (test 22 reads state through `call_state`) is a harness fix, not a UI one.

### 13. Local aliases (nit)

`graph.rs:33-45` define `CANVAS`, `DOT`, `NODE_FILL`, `TITLE`, `CHIP`, `CHIP_TEXT` as aliases of tokens (acceptable, they carry no literal values). `main.rs:73` documents the window icon as violet #ad96ff, which is not `ACCENT_TEXT` (#bcb3fa), so the taskbar mark and the in-window logo differ slightly. Fix: take the colour from `theme::ACCENT_TEXT` in `main.rs`.

### 14. History link (nit)

`inspector.rs:226`: "N status change" ends in the text character U+2197 in Inter 12 Regular, while links elsewhere are 13 ("Add project"). One link colour is respected, the arrow is not the `ArrowUpRight` icon and the size differs. Fix: `size::BODY` and the icon, in `inspector.rs`.

## Checked and fine

- Clippy with `-D warnings` on `pulse-ui --all-targets`: clean. No unused tokens (clippy would flag them in the private `theme` module); no stale references to `MUTED`, `SELECTION`, `TREE`, `ROW_LABEL`, `CARD`, `SKY`, `MINT`, `ID_SIZE` or the 0.94 mono scale remain in `ui/src` or `ui/tests`.
- Type scale: no numeric font sizes or `Color32::from_rgb` remain outside `theme.rs`, except the two items in finding 6. All text uses `size::{CAPTION 11, SMALL 12, BODY 13, TITLE 16}`; the graph uses `size::* * z`. `palette.png` shows the four sizes and the three greys plus disabled; no off-scale text found in the window snapshots (the only sub-11 text is the graph's at low zoom, by design).
- Ids: Inter SemiBold 13 in TEXT, no chip, no mono, kind colour only on the icon (Explorer, Queue with kind icon, Inspector header, Evidence, suggestions, breadcrumbs, record tab title, graph node ids), apart from finding 5. Mono only on hashes, paths, key labels.
- Icons: Lucide drawn at about 1.5 px at every size, crops at 300% show crisp, recognisable shapes (inbox, history, share-2, panel-right, file-search, folder-tree, quote, circle-help, circle-dot, scale, book-open, repeat-2); weight matches the 13 px text beside them. Rail icons are 20 px with the same stroke. Queue, History, Relations, Explorer concepts no longer collide (the old clock/branch/file reuse is gone from every screen).
- Statuses: green, amber and rose appear only on status pills, the Ready and Needs author chips, the retro banner and "later correction", the absent box, "missing" in the projects dialog and the Knowledge counters; kind colours appear only on kind icons and graph nodes. The unknown-status pill ("other") is neutral.
- Surfaces: chrome, panel, raised (bands, badges, fields, the "NEEDS YOU" bands) and overlay (suggestions, dialogs) read as four layers; the active tab has its panel's colour; the status bar is neutral CHROME with a top line and no violet; the start card and Projects dialog sit on CHROME.
- Explorer projects count: `PROJECTS · 1` with the open project and "Ctrl+O adds more projects." instead of the contradictory text (`explorer.rs:46-80`, logic correct for the listed, unlisted and empty cases).
- Primary action: `Open` in the Projects dialog is the only full ACCENT fill; Show relations is the soft fill with accent text, as specified.
- Real window capture matches the snapshots: same header, rail, tab bar, Queue ids with icons, Explorer tree; the focused Queue tab shows the 2 px accent line.
- The per-size icon stroke cache and `stroke_for` are bounded and correct; the icon renders test and the table-order test cover the data.
- Contrast test covers TEXT, TEXT_2 and TEXT_3 on all six surfaces and the status, kind and accent colours on PANEL at 4.5:1.

## Outcome (lead, wave 4)

| # | Outcome |
|---|---|
| 1 | Fixed: key labels in the Keys dialog are `TEXT_2` mono; open widgets (the dialog title band, menus) use `RAISED`, not `SELECTED` |
| 2 | Kept on purpose: every docked panel is `PANEL`, the colour of its active tab, so tab and panel read as one piece; regions are separated by hairlines and their tab strips, and the graph keeps its `CHROME` canvas. The spec's "Queue on CHROME" is superseded (docs/THEME.md section 10) |
| 3 | Fixed: the statement stays under the title, capped at 4 lines with an ellipsis and the full text on hover; Show relations and the relations follow it |
| 4 | Fixed: 14 unused icons deleted (32 remain); the absent banner uses `Icon::Alert` (`circle-slash`); projects use one icon (`folder`) in the Explorer and on the rail; legacy names gone from `from_name`; a test checks that no two concepts share an icon |
| 5 | Fixed: DIRECT RELATIONS ids carry their kind icon, icon and id as one clickable unit. "also supports" ids stay muted text on purpose (a secondary list) |
| 6 | Fixed: no `Color32::WHITE` left; `panels::lighten` still computes a colour, which is allowed |
| 7 | Partly: `ID_FONT()` is `id_font()`. Open: icons are still passed by name as strings in several call sites, and `id_label` keeps an unused kind parameter |
| 8 | Fixed: record tabs are known from `TabId.record` (`TabMark.record`), not from the title text |
| 9 | Fixed: the paragraph is plain text (Markdown links, backticks and emphasis removed), with unit tests |
| 10 | Kept: `TEXT_3` is #93959d because #90929a fell under 4.5:1 on `HOVER`; docs/THEME.md gives the final value |
| 11 | Kept for now: the claims hue (315) is the nearest kind hue to the accent (290); it appears only on small icons, never on a fill or text. Revisit if the owner sees them confused |
| 12 | Fixed: a test covers the empty list with no open project |
| 13 | Fixed: the window icon takes `theme::ACCENT_TEXT` |
| 14 | Fixed: "N status change" is followed by the `ArrowUpRight` icon; its accessible name is unchanged |
