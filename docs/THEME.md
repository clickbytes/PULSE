# THEME: how to make the window's layout and look match the prototype

Status: research, 2026-12-16, on the owner's request ("we want this layout and design theme to be nicer; we need to research how"). The owner then asked for 40 minutes of work on the look ("fresh, compact, orderly"). Built in 0dcda99 and b2c0901:
- **T1:** role tokens.
- **T2:** Inter 4.1 in three weights (OFL), with the caption and heading helpers.
- **T3:** `theme::dock_style`.
- **T4 and T6, in part:** tinted pills, full-width tree rows, quieter chips, an accent primary button, and the violet status bar.
- **T8:** the Relations canvas: dot grid, glow, halo nodes and label chips.

Not done: T5 (the prototype's icons; the rail still has drawn shapes), the `widgets.rs` component module, and the gallery snapshot (T7). O12 to O14 were taken at the recommended answers, since the owner asked to proceed. The reference is [PULSE_SEED.html](../prototypes/PULSE_SEED.html) (its dark theme). The window today is [ui/src/theme.rs](../ui/src/theme.rs), [panels.rs](../ui/src/panels.rs), [explorer.rs](../ui/src/explorer.rs) and [graph.rs](../ui/src/graph.rs).

## 1. Method

1. **Prototype tokens.** A worker read the prototype's CSS and extracted its design system: colours, type, spacing, shape, components and icons, with line numbers. The extract is summarised in section 3.
2. **egui baseline.** The defaults were read from the local egui 0.38.1 source: `Visuals::dark()` and the widget visuals.
3. **What egui 0.38 and egui_dock 0.23 can do.** Read from their source in the cargo registry.
4. **How others do it.** Rerun's `re_ui` is the most worked-out egui design system. Icon and font crates were checked on crates.io for egui 0.38 compatibility and licence.
5. **The window as it is.** Compared with the snapshots in `ui/tests/snapshots/` and the owner's screenshot of the prototype.

## 2. Why the window looks plain today

Ranked by how much each one shows.

| # | Cause | Where |
|---|---|---|
| 1 | **One font weight.** egui draws `.strong()` in a brighter colour, not in a heavier weight; a weight needs its own font file. The prototype's hierarchy is mostly weight: 500 for rows, 500 for tabs, 600 for pills, 700 for group captions, 720 for node names, 780 for the logo. Ours has none of it. | `theme.rs` uses `default_fonts` only |
| 2 | **Dock chrome is egui's default.** `Style::from_egui` gives a grey tab bar, rounded tab tops and a thin line. The prototype's tabs are square, with a 2 px violet top line on the active tab over `#22242d`, 1 px dividers, and a `#191a21` strip. egui_dock exposes all of this (`TabBarStyle`, `TabStyle`, `TabInteractionStyle`, `SeparatorStyle`, `TabBodyStyle`), but we do not set any of it. | `lib.rs`, `DockArea::style` |
| 3 | **Surfaces are not layered.** The prototype uses seven blue-tinted levels: app `#15171d`, rail `#17181e`, header `#1a1b22`, tab strip `#191a21`, panel `#1b1d24`, tree `#1e2028`, inspector `#1f212a`, separated by 1 px hairlines `#343640`. We have three levels, and a lavender outline around the focused panel that is heavier than anything in the prototype. | `theme.rs`, `lib.rs` (panel frame) |
| 4 | **Selection is egui's.** The prototype selects a tree row with a full-width `#343049` fill and `#ded6ff` text, and the rail with a 2 px left edge. Ours uses egui selectables and text colour. | `explorer.rs`, `panels.rs` |
| 5 | **No tracked uppercase captions.** "RESEARCH EXPLORER" in the prototype is 10 px, uppercase, with 1.1 px letter spacing in `#b6baca`. egui can do this through `TextFormat::extra_letter_spacing` in a `LayoutJob`, but we do not. | `explorer.rs` |
| 6 | **Status colours are loud or flat.** The prototype's pills are dark tints with pale text: running `#1d413d`/`#6be0c1`, waiting `#483728`/`#ffd08c`, done `#293853`/`#9bbfff`. Ours are outlines in the full colour. | `panels.rs` `pill` |
| 7 | **Icons.** Ours are five hand-drawn line shapes. The prototype has a 27-icon outline set: one SVG path each, 24×24, stroke 1.75, round caps. | `panels.rs` `draw_icon` |
| 8 | **Density.** The prototype: 13 px body, 31 px tree rows, 42 px header, 24 px status bar in violet `#372d57`, 48 px rail. Ours: 14 px body, a 40 px header and a neutral status bar. | `theme.rs`, `panels.rs` |

## 3. The prototype's design system, in short

The full extract is kept in the session's scratchpad. It is reproduced here only where the plan needs it.

- **Accent.** Violet: primary `#7153d6` (hover `#8365ee`), active tab line `#ac95ff`, lavender `#b2a1ff`, soft fill `#383151` with text `#d5c8ff`.
- **Text.** Primary `#eee` or `#dfe3ef`, secondary `#c1c6d6`, muted `#a1a7b9`, caption `#9ba2b6`.
- **Kinds.** Claim `#b69afa`, Finding `#55dabb`, Conflict `#ff879f`, Dataset `#7cbcff`, Experiment `#ffbc70`. Contested or conflict is pink; supported is mint.
- **Type.** Segoe UI at 13 px, 1.45 line height, with weights 500 to 780. Consolas for ids and code. No web fonts.
- **Shape.** Containers are square (radius 0) and separated by hairlines. Buttons have radius 4, inputs 7, node cards 7, dialogs 9, pills 12. Shadows appear only on node cards and dialogs (`0 20px 70px #080911aa`).
- **Canvas.** The graph sits on a dot grid (`#303341`, every 18 px) with a violet radial glow. Nodes have a halo: a kind-coloured ring 1.3 px wide (2 px when selected) on `#1c1f2c`. Edges are 1.55 px; supports is mint, challenges is a dashed pink, and each label sits on a chip `#1a1c27`.

## 4. What egui 0.38 offers for each gap

| Need | egui 0.38 / egui_dock 0.23 | Note |
|---|---|---|
| Weights | `FontDefinitions`, one `FontFamily::Name("medium")`, `("semibold")`, `("bold")` per file | Text then picks a family: `FontId::new(13.0, FontFamily::Name("semibold".into()))` |
| A UI font | Segoe UI cannot be bundled (Microsoft licence); with the `system_fonts` feature eframe finds it on Windows only. **Inter** (SIL OFL 1.1) can be bundled with its weights and is closest in feel | Bundling keeps Linux CI and the snapshots identical everywhere |
| Monospace | Keep Hack (egui's default), or bundle JetBrains Mono (OFL) | Consolas, like Segoe UI, cannot be bundled |
| Letter spacing | `TextFormat::extra_letter_spacing` (epaint 0.38, `text_layout_types.rs:500`) through a `LayoutJob` | For the captions |
| Dock chrome | `egui_dock::Style`: `tab_bar.{bg_fill,height,hline_color,corner_radius}`; `tab.active/inactive/focused/hovered.{bg_fill,text_color,outline_color,corner_radius}`; `tab.hline_below_active_tab_name`; `separator.{width,color_idle,color_hovered}`; `tab.tab_body.{bg_fill,stroke,inner_margin}` | egui_dock has no 2 px top line on the active tab: we draw it with `TabViewer::tab_style_override`, or paint over the tab rectangle |
| Icons | (a) `egui-phosphor` 0.15: depends on egui 0.38, MIT or Apache-2.0, with five weights as fonts. Icons go inline in text (`format!("{} Research", icons::FLASK)`). (b) The prototype's own 27 SVG paths through `egui_extras` with the `svg` feature (resvg 0.49 is already in the registry), recoloured per state | (b) keeps the prototype's exact icons. (a) is less work and has about 1500 icons |
| Shadows | `Visuals::window_shadow`, `popup_shadow` (`Shadow { offset, blur, spread, color }`); `Frame::shadow` for any frame | Dialog and node cards |
| Backdrop blur | None. A full-window `#080913aa` rectangle under the dialog gives most of the effect | |
| Dashed lines | `Shape::dashed_line` | Challenges edges |
| Dot grid and glow | Painter: circles on a grid, and a radial glow as a mesh with vertex colours (`Mesh` with a centre vertex in colour and edge vertices transparent) | Only on the Relations canvas |
| Animation | `ctx.animate_bool` and `animate_value_with_time` | Hover fades; the prototype has almost none, so keep it minimal |

## 5. How Rerun does it (the reference egui design system)

`re_ui` keeps design tokens per theme (dark and light) in data files. It loads them into a struct once, applies fonts once, writes the tokens into each theme's `egui::Style`, and stores the style in the context. Widgets read the tokens through extension traits: `ui.tokens()`, which resolves by the ui's theme. A development flag hot-reloads the token file. Many tokens are written straight into `egui::Style`; the rest are read by custom widgets. Its colours are hue scales with named roles. (Sources: docs.rs `re_ui` `design_tokens.rs`, `lib.rs`, `hot_reload_design_tokens.rs`.)

What to take from it: **roles, not colours.** A panel asks for `tokens.surface.panel`, never for `#1b1d24`. A theme then becomes one struct, and a light theme or a palette change is a data change. We do not take its hot reload or its RON files for now: a Rust struct of `const` values is enough at our size, and it stays checked by the compiler.

## 6. Recommendation

1. **Tokens by role** in `ui/src/theme.rs`. Group them as `Surface` (app, rail, header, tabs, panel, tree, inspector, card, hover, selected), `Text` (primary, secondary, muted, caption, on-accent), `Accent`, `Status` (each a pair of fill and text), `Kind` (per record kind), `Line` (hairline and strong), `Radius`, `Space` and `Size` (row 31, header 42, status 24, rail 48). Keep today's constant names as aliases while the panels move over.
2. **Fonts.** Bundle Inter Regular, Medium and SemiBold, and add a Bold only if needed. They go in `ui/assets/fonts/` with the OFL text beside them. Keep Hack for monospace. Set `TextStyle::Body` to 13 px. Add helpers: `text::caption(..)` for the tracked uppercase, `text::title(..)` for semibold, and `text::id(..)` for monospace in the kind colour.
3. **Dock chrome.** Build one function, `theme::dock_style(&egui::Style) -> egui_dock::Style`, that sets every field above. The active tab gets a 2 px violet top line, the tabs get square corners, the separators are 1 px hairlines, and the tab bodies sit on the panel surface. Remove the lavender focus outline; show focus with the active tab's line instead.
4. **Components** in a new `ui/src/widgets.rs`: `tree_row` (full-width, 31 px, hover and selected fills, icon, count badge, status dot), `pill` (tinted), `count_badge`, `button_primary`, `button_soft`, `section_caption`, `search_field`. Panels call these instead of styling widgets inline.
5. **Icons.** Port the prototype's 27 SVG paths (option b). They are this project's own drawings, so the window and the prototype match exactly. They load through `egui_extras` with the `svg` feature and are tinted per state. If the owner prefers breadth over exactness, use `egui-phosphor` instead (option a); open question O12.
6. **A theme gallery snapshot.** A new kittest snapshot draws every component in each state: tree rows, tabs, pills, buttons, captions, a node. It is the one image to review after a change. It serves as our storybook, and it compares directly with the prototype.
7. **The Relations canvas** last: dot grid, glow, halo nodes, label chips and dashed challenges.

## 7. Plan

```mermaid
graph LR
  T1[T1 tokens by role] --> T3[T3 dock chrome]
  T2[T2 fonts and text helpers] --> T4[T4 widgets.rs components]
  T1 --> T4
  T3 --> T6[T6 panels use the components]
  T4 --> T6
  T5[T5 icons] --> T6
  T4 --> T7[T7 gallery snapshot]
  T6 --> T8[T8 Relations canvas]
  T6 --> T9[T9 density pass and review]
```

| Step | Content | Exit | Size |
|---|---|---|---|
| T1 | Tokens by role; current names kept as aliases | Builds; snapshots unchanged | small |
| T2 | Inter in three weights (OFL), 13 px body, text helpers with letter spacing | A caption in the gallery shows the tracked uppercase; licence file added | small |
| T3 | `dock_style`: square tabs, 2 px active top line, hairline separators, strip and body fills; no focus outline | The snapshots' tab strip matches the prototype's at the same size | medium |
| T4 | `widgets.rs`: tree row, pill, badge, buttons, caption, search field | Gallery snapshot reviewed | medium |
| T5 | The 27 prototype icons as SVG (or phosphor, by O12) | Rail and Explorer use them; snapshot | small |
| T6 | Explorer, Queue, Inspector, top bar and status bar move to the components; the header at 42 px, the status bar in violet `#372d57` | All snapshots reviewed beside the owner's screenshot | large |
| T7 | Gallery snapshot test | In CI with the other snapshots | small |
| T8 | Relations canvas: grid, glow, halos, edge chips, dashed challenges | Snapshot | medium |
| T9 | Density and spacing pass; real-window run on Windows | Walkthrough and attack pass; owner review | small |

**Verification.** Each step ends with the snapshots regenerated and checked by eye against the owner's screenshot, and every step keeps the existing tests green. Labels the tests click must stay as they are. T9 also ends with a real-window run.

**Order of value.** T2 and T3 change the most for the least work, because weight and tab chrome are most of the "plain" look. T1 must come first because everything else reads from it.

## 8. Open questions for the owner

- **O12 icons.** The prototype's own 27 SVG icons, which are exact and few, or Phosphor, which has about 1500 and is not the prototype's look? The recommendation is the prototype's own.
- **O13 UI font.** Bundled Inter, which looks the same on every platform and in CI, or the system Segoe UI, which is exactly the prototype's on Windows but falls back to another font elsewhere? The recommendation is Inter.
- **O14 light theme.** Plan for one now (tokens by role make it cheap later) or dark only? The recommendation is dark only, with tokens ready for a light theme.

## 9. Risks

- **R-TH1.** Font files add about 300 KB per weight to the binary. This is acceptable; take only the weights we use.
- **R-TH2.** The snapshots change at every step. Each change is checked by eye, never accepted blindly; the baseline rule in AGENTS.md is about fixtures, but the same care applies here.
- **R-TH3.** Changing the tab chrome must not change the tab titles or the accessible labels the kittest and control tests click on.

## 10. Look round 3: one token system (2026-12-17)

The owner judged the font, the icons and the colours after look round 2 as still far from good. The analysis of their 1920x1080 screenshot found no sharpness problem: Inter 4.1 and JetBrains Mono carry TrueType hints and egui 0.38 runs them (skrifa, `TextOptions::font_hinting` on by default); egui has no ClearType, so text stays softer than in native Windows apps. Three `SmoothHinting` variants (default, horizontal snapping, light) rendered pixel-identical, so the default stays. The problem was the lack of one system: 12 backgrounds within 0.8 to 2.1 % luminance, 9 text greys, 9 type sizes plus 17 literal sizes, ids in 5 styles, four hues carrying about 15 meanings, violet in 11 places, two hand-drawn icon tables with a 1.17 px stroke and one glyph for several meanings.

Owner decisions: Inter stays (O13 confirmed); record ids are neutral text and the kind colour sits only on the icon in front of them; real Lucide icons replace the prototype's hand-drawn paths (O12 revised).

**Surfaces** (OKLCH hue 280, chroma 0.012). Every docked panel is `PANEL`, the colour of its active tab, so tab and panel read as one piece.

| Token | Hex | Role |
|---|---|---|
| `CHROME` | #111218 | rail, header, tab strip, status bar, graph canvas |
| `PANEL` | #18191f | docked panels, the active tab |
| `RAISED` | #212229 | section bands, fields, cards, badges |
| `OVERLAY` | #2a2b31 | dialogs, suggestions, tooltips |
| `HOVER` | #2c2d34 | hover |
| `SELECTED` | #2b2740 | selection, with a 2 px `ACCENT_TEXT` bar |
| `LINE` / `LINE_STRONG` | #313239 / #414249 | hairlines / field borders |

**Text.** `TEXT` #e6e7f0 (titles, ids, values), `TEXT_2` #bcbdc6 (row titles, labels, running text), `TEXT_3` #93959d (captions, counts, "none", hints, idle icons), `TEXT_DISABLED` #62636a. A unit test (`theme::tests`) checks WCAG contrast of at least 4.5:1 for every text token on every surface, and for status and kind colours on `PANEL`.

**Violet is for interaction only.** `ACCENT` #6b50c2 fills the one primary action of a dialog; `ACCENT_TEXT` #bcb3fa is every link, the focus line, the selection bar and the active rail icon; `ACCENT_SOFT` #332c54 is the soft fill of secondary actions such as Show relations. The logo keeps its violet. The status bar, the project name and tab titles are neutral.

**Statuses** are always a pill with the word: open `TEXT_3`; proposed `AMBER` #e6ac3d ("needs attention", also the corrections banner); reported, accepted, done, closed `GREEN` #63d18f; withdrawn, rejected, retracted, contested `ROSE` #ff909a (also errors and "absent"). These three colours mean nothing else.

**Kinds** colour only their icon (`theme::kind_color`), at one lightness and chroma (OKLCH L 0.80, C 0.085): claims #d3aee4, questions #99c1f4, tasks #77cfcf, sources #a6ca93, decisions #deb67f, conflicts #efa8ac; iterations `TEXT_3`. Graph-only kinds take their family's colour (hypotheses as claims, findings and datasets as sources, experiments as decisions).

**Type scale** (`theme::size`): two weights only, Inter Regular and Inter Medium. `CAPTION` 11 Regular tracked capitals; `SMALL` 12 Regular for pills, badges, chips, hints; `BODY` 13 Regular for text, rows, tabs and buttons, Medium for ids; `TITLE` 16 Medium for the Inspector title and dialog titles. The graph scales these by its zoom. Monospace (JetBrains Mono, no longer scaled down) is for hashes, paths and code only. Until 2026-12-17 body text was Medium and ids, captions and titles SemiBold (Regular had read thin in egui's greyscale rendering); the owner found that too heavy, so everything moved down one weight and SemiBold is no longer bundled. Captions moved to Regular so they stay subtle and get their presence from tracking and uppercase, not weight. Wrapped labels never sit in a justified layout, which would stretch their word gaps (Evidence columns, help dialog).

**Corners.** Widgets, the search field, pills, badges and chips use 4 px (value chips 3 px); cards and the absent box 6 px; windows 6 px, the suggestion popup 5 px. No fully rounded pills.

**Ids** (`widgets::id_label`): Inter Medium 13 in `TEXT` everywhere (Explorer, queue, Inspector, Evidence, suggestions, breadcrumbs, record tab titles, graph nodes), with the kind icon in the kind colour in front.

**Icons** (`ui/src/icons.rs`): Lucide (ISC, `ui/assets/icons/LICENSE`), one icon per concept, enforced by a test. The SVG stroke follows the drawn size so the line is about 1.5 px at 16 px (tabs, rows) and at 20 px (rail). Main mapping: Queue `inbox`, History `history`, Relations `share-2`, Inspector `panel-right`, Evidence `file-search`, Explorer `folder-tree`, HEAD `git-commit-horizontal`, Open `folder-open`, help `keyboard`; questions `circle-help`, tasks `circle-dot`, decisions `scale`, claims `quote`, iterations `repeat-2`, sources `book-open`, conflicts `triangle-alert`. The full table is in `ui/assets/icons/README.md` and in the `gallery` snapshot.

**Tokens are a value, not constants.** All tokens live in `theme::Theme` (colours, the face, size and tracking of each text role in `fonts::Role`, spacing, heights, corners, shadows); its `Default` is the look described above. Code reads them through accessors under the old constant names (`TEXT()`, `space::S()`, `size::ROW()`, `radius::PILL()`), so a changed theme shows on the next frame. A face is a bundled name (`Inter-Regular`, `Inter-Medium`, `JetBrainsMono`) or a path to a `.ttf`/`.otf`; one that cannot be loaded falls back to Inter and says why.

**Layout is part of the theme** (decision D55). Four groups hold it, next to `space` and `sizes`:

| Group | What | Read by |
|---|---|---|
| `controls` | `compact`, `control`, `item`: the least height of what is clicked in bars and panels, on a page, and on a row of two lines; `target`: the least width and height of anything clicked; `button`, `link`, `segment`, `segment_head`, `list_row`, `check_row`, `pane_head`, `editor_tab`, `status`: the height of each of those parts, with the paddings `button_pad`, `link_pad`, `segment_pad` and the rims `segment_frame`, `segment_head_frame`; `choice_line`: above 0, a switch and a second button are grey and the chosen word has this line under it | the parts in `look/` (`compact` and `control` not yet) |
| `marks` | `quiet`: badges, numbers and captions are grey (violet and blue are not used on them), a state pill keeps the colour of its words but has no tinted ground, and record text in a list of problems and in the log is in ordinary small letters, not code letters. Off by default; on in `readable`. | `look/` |

A panel, a bar, a quick look, the list of what can be done and a line of a list are **dense**: `look::dense` marks the `Ui`, every `Ui` inside it has the mark, and a button, a link or a switch there stands `controls.dense` high at most (31 built in, which changes nothing; 28 readable). `controls.field` raises egui's own buttons, drop-downs and fields (36 readable, 28 in a dense place; 0 built in). `controls.status_quiet` 1 puts the status bar on `chrome` with its words in `text_2` (0 built in: on the accent). `controls.command` and `controls.panel_tab` are the command box (24, readable 28) and a tab of the bottom panel (35, readable 36). `controls.tool` and `controls.bar_tool` are the icon buttons of the heads (22, readable 28) and of the top bar (26, readable 28).

The plot of a document (`look::plot::bare`) is drawn in points of the screen with letters of 12 points at any width; the plot of the pages (`look::plot`) is as before.
| `stack` | the insets of a page (and of a wide one, from `wide_from`), a feed, the head of a list, a note, the right panel, a part that folds and the words of the bottom panel, with the gaps in the last two bodies but one (`side_gap`, `fold_gap`) | `look/stack.rs` |
| `page` | the document page: column, margin and gaps; the column `beside` the text, `beside_gap` and `beside_from` (nothing draws it yet); the type `body`, `reading`, `chapter`, `headline`, each a size and a line height | `look/document.rs` |

The built-in values are what the window drew before they moved here: `controls` 28, 35, 0 (as high as its words) and 24, buttons 31, rows 24 and 22, the document column 600. A click area is at least `target` where there is room around the drawing; rows that touch each other (checks and heads of 22, the status bar) reach it only when the theme makes them 24 or more, as `readable` does. `page` is given at the built-in text size and grows with `fonts.body.size`; `stack` does not. The weight of the document's text stays with `fonts.body` and `fonts.strong`. The profile `readable` holds the layout of the readable theme (28, 36, 44, 24; column 712; every inset and gap on 0, 4, 8, 12, 16, 24 or 32, and the gutter `beside_gap` 48), and tests compare it with `design/mockup/workbench/theme/tokens.json` where the same measure is there. It also holds the colours of the mockup (`theme/tokens.json`, field by field; `kind_tasks` takes `kind_other` and `kind_decisions` takes `kind_claim`, which the mockup has in their place) and the type sizes the roles of `fonts` share with it (caption 12 at 500 with 0.6 tracking, title 17, small and mono 12). Corners, shadows and faces are those of the built-in theme. The program starts with it; the settings page offers the built-in violet look (`Theme::default()`) as the second theme (`ui/src/themes.rs`).

**DevTool (debug builds only).** Type `devtool` in the command search (Ctrl+K): *theme editor* opens a window that edits every token live (colour pickers, a face list of the bundled faces, `ui/assets/fonts/dev/` and the system font folders, or a typed path), with a filter; *copy theme json*, *save theme* (writes `ui/theme.json`), *reload theme*, *reset theme*. The editor's JSON section takes a pasted theme; any subset of tokens is accepted, unknown names are refused. A debug build reads `ui/theme.json` at start when it exists; a release build shows none of this and uses the built-in theme. `ui/theme.json` is the owner's working file and is git-ignored: a look to share goes in a profile. Values settled in `ui/theme.json` go into the `Default` impls before a release.

*Profiles* are partial themes in `ui/themes/<name>.json` (see `ui/themes/README.md`). The Profile picker loads one, Save profile overwrites the active one, and Save as writes a new one. The editor marks each token and section that differs from the active profile (a dot, and a button that restores it). The built-in theme is the profile `default`, which has no file.

*A/B*: Pin as B keeps the live theme as B; Swap A/B (or F11) exchanges the two, and a label says which one is shown. F12 opens and closes the window.

*Contrast*: the text, kind and status colours show their lowest contrast on the six surfaces, e.g. "4.8:1"; below 4.5:1 the figure is rose.

*Fixed look*: the window draws with egui's dark visuals and a fixed 13 px font (`fonts::devtool_font`, bundled Inter Regular), so it stays readable whatever theme it edits. Under the family pickers, a line says that `y_offset` is tuned per family, in the profile.

**Where to look.** `ui/tests/snapshots/palette.png` shows every token; `gallery.png` every component and icon. No `Color32` literal remains outside `theme.rs` (`panels::lighten` computes one).
