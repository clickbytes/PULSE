# THEME: the look of the window

**Status: current** · checked against the code 2026-12-27

The look of the window is a theme: one value, `theme::Theme` in [ui/src/theme.rs](../ui/src/theme.rs), that holds every colour, type role, spacing, height, corner and shadow. This document says which themes there are, how to make one, and what each field is. The end of the document keeps the research of 2026-12-16 as a record.

Where else to look: decisions D53, D55 and D56 in [DECISIONS.md](DECISIONS.md), the frame of the window in [UX.md](UX.md), the words in [PLAIN-LANGUAGE-PL.md](PLAIN-LANGUAGE-PL.md).

## The two built-in themes

[ui/src/themes.rs](../ui/src/themes.rs) lists them. A person picks one on the settings page (Setup, "Appearance"); the choice is kept in the state file.

| Theme | Name in the window | Made of |
|---|---|---|
| `readable` | Readable / Czytelny. The program starts in it, and an unknown or empty choice means it | [ui/themes/readable.json](../ui/themes/readable.json) over `Theme::default()` |
| `violet` | Violet / Fioletowy | `Theme::default()`; it has no file |

A release build has only these two. `Theme::default()` stays violet, so the older pictures of the tests keep guarding it (D56).

## Making a theme of your own

The theme editor and theme files work in debug builds only.

1. Run a debug build on a repository: `cargo run -p pulse-ui -- <repository>`. Press Ctrl+K and type `devtool`, then take **devtool theme editor**. F12 opens and closes the editor too (Ctrl+F12 where F12 means "Open selected", in the new repository frame). The window of a lab draws no editor; the theme chosen or saved applies to it as well.
2. Edit. Every token changes on the next frame: colour pickers, a face list (bundled faces, `ui/assets/fonts/dev/`, system font folders, or a typed path), numbers, and a filter. The JSON section takes pasted JSON: any subset of the tokens, unknown names are refused.
3. Keep it:
   - **Save ui/theme.json** writes `ui/theme.json`. A debug build reads this file at start and draws it **instead of the theme chosen on the settings page**; the page then says so. The file is git-ignored. **Reload** reads it again. Delete it to get the chosen theme back.
   - **Save as** writes a profile, `ui/themes/<name>.json` (lower-case letters, digits, hyphens), with only the tokens that differ from `Theme::default()`. The Profile picker loads a profile; it does not load one at start. See [ui/themes/README.md](../ui/themes/README.md).

A file or a profile that leaves a token out gets the value of `Theme::default()` (violet), not of `readable`. To start from the readable look, load the `readable` profile and then edit.

**Pin as B** keeps the live theme as B, **Swap A/B** (F11) exchanges the two. **Reset** goes to `Theme::default()`, the violet one. The editor itself is drawn in egui's dark visuals with a fixed 13 px font, so it stays readable. Text, kind and status colours show their lowest contrast on the six surfaces.

A theme that everyone should have is a change of the program: a JSON file in `ui/themes/` and an entry in `BUILT_IN` in `ui/src/themes.rs`.

## Tokens

Code reads tokens through accessors (`TEXT()`, `space::S()`, `size::ROW()`, `radius::PILL()`) or `theme::with`. The groups of the theme are `colors`, `fonts`, `space`, `sizes`, `controls`, `stack`, `page`, `radius`, `shadows` and `marks`; these are also the JSON keys. A colour is `"#rrggbb"`.

### Colours

| Token | Violet | Readable | Role |
|---|---|---|---|
| `chrome` | #17181e | #121212 | rail, header, tab strip, status bar, graph canvas |
| `panel` | #181920 | #1e1e1e | docked panels, pages, the active tab |
| `raised` | #1f212a | #282828 | section bands, fields, cards, badges |
| `overlay` | #252733 | #323232 | dialogs, suggestions, tooltips |
| `hover` | #2a2c37 | #363636 | hover |
| `selected` | #383351 | #3a3558 | selection |
| `line` | #343640 | #3a3a3a | hairlines |
| `line_strong` | #4a4d62 | #5a5a5a | field borders |
| `text` | #e4e6ef | #ececec | titles, ids, values |
| `text_2` | #c9cde0 | #cfcfcf | row titles, labels, running text |
| `text_3` | #a1a7b9 | #a8a8a8 | captions, counts, hints, idle icons |
| `text_disabled` | #8c91a6 | #929292 | switched off, absent |
| `accent` | #6d4fd2 | #6d4fd2 | the primary action |
| `accent_text` | #b9a7ff | #b9a7ff | links, focus line, selection bar, active rail icon |
| `accent_soft` | #383151 | #3a3558 | secondary actions |
| `green` | #57deba | #57deba | status |
| `rose` | #ff8299 | #ff8299 | status, errors, absent |
| `amber` | #ffc476 | #ffc476 | status "needs attention" |
| `blue` | #79baff | #79baff | calculated by PULSE, changed, a hint |
| `kind_claims` | #b69afa | #cfcfcf | icon of a record kind |
| `kind_questions` | #c798ff | #cfcfcf | |
| `kind_tasks` | #77cfcf | #cfcfcf | |
| `kind_sources` | #ffbd75 | #cfcfcf | |
| `kind_decisions` | #deb67f | #cfcfcf | |
| `kind_conflicts` | #ff879f | #ff879f | |
| `kind_experiment` | #ffbc70 | #cfcfcf | |
| `kind_run` | #ffb96a | #cfcfcf | |
| `kind_data` | #7cbcff | #cfcfcf | |
| `kind_result` | #55dabb | #cfcfcf | |
| `kind_project` | #9dacf9 | #cfcfcf | |

Rules:

- Violet is for interaction only: the primary button, links, focus, selection.
- A status is a word with its colour (`theme::status_color`): open `text_3`; proposed `amber`; reported, accepted, done, closed `green`; withdrawn, rejected, retracted, contested `rose`.
- A kind colours only its icon (`theme::kind_color`). Findings and datasets take the colour of sources, experiments of decisions, hypotheses of claims; iterations use `text_3`.
- Contrast is tested. For the violet theme: `text`, `text_2`, `text_3` at least 4.5:1 on all six surfaces, status and kind colours on `panel`. For `readable`: `text` at least 7:1, `text_2`, `text_3`, `accent_text` and the status colours at least 4.5:1 on every surface, `text_disabled` at least 3:1 on `panel`.
- The colours of `readable` are those of the mockup (`design/mockup/workbench/theme/tokens.json`); a test compares them.

### Type (`fonts`)

`family` is "Inter", `mono_family` is "JetBrains Mono NL". Only Inter Regular and Medium are bundled. `y_offset` 0.06 and `mono_y_offset` 0.04 move the glyphs down, `leading` 1.5 is the line height of running text. A role has `weight`, `size`, `letter_spacing` and an optional `face` (a bundled name or a path to a `.ttf`/`.otf`); a face that cannot be loaded falls back to Inter and says why.

| Role | Violet: weight, size | Readable | Used for |
|---|---|---|---|
| `body` | 400, 13 | | rows, labels, running text |
| `small` | 400, 12 | | hints, detail |
| `pill` | 400, 12 | | pills, badges, chips |
| `button` | 400, 13 | | buttons, tabs |
| `strong` | 500, 13 | | the primary button, emphasis |
| `id` | 500, 13 | | record ids |
| `caption` | 400, 11, tracking 0.5 | 500, 12, tracking 0.6 | tracked captions |
| `title` | 500, 16 | 500, 17 | titles of Details and dialogs |
| `logo` | 500, 16, tracking 2 | | the PULSE word |
| `mono` | 400, 13 | 400, 12 | hashes, paths, code |

An empty cell means the same as violet. Record ids are neutral text with the kind icon in front.

### Spacing, sizes, corners, shadows

| Group | Fields and values (both themes) |
|---|---|
| `space` | `xs` 4, `s` 8, `m` 12, `l` 16, `xl` 24 |
| `sizes` | `row` 28, `table_row` 31, `band` 31, `band_gap` 8, `panel_pad` 12, `tab_bar` 34, `pill_height` 18, `badge_height` 18, `button_height` 35, `interact_height` 24, `field_height` 28 |
| `radius` | `widget` 4, `pill` 4, `badge` 4, `chip` 3, `card` 6, `popup` 5, `window` 6 |
| `shadows` | `window`: `y` 16, `blur` 48, `spread` 0, `alpha` 150; `popup`: 6, 18, 0, 110 |

### Controls and marks

Heights and paddings of what is clicked (D55), in points.

| Field | Violet | Readable | What |
|---|---|---|---|
| `compact`, `control` | 28, 35 | 28, 36 | the two heights of a control in bars and on a page; the layout check reads them, the drawing does not yet |
| `item` | 0 | 44 | a row of two lines; 0: as high as its words |
| `target` | 24 | 24 | least width and height of anything clicked, where there is room around the drawing |
| `button`, `button_pad` | 31, 7 | 36, 4 | a button with a ground |
| `link`, `link_pad` | 27, 5 | 28, 4 | a button that reads as a link |
| `segment`, `segment_head`, `segment_pad` | 25, 21, 4 | 36, 28, 4 | a switch, and the smaller one in a panel head |
| `segment_frame`, `segment_head_frame` | 3, 2 | 0, 0 | the rim around the parts of a switch |
| `list_row`, `check_row` | 24, 22 | 28, 28 | a row of a tree or list; a row of the checks |
| `pane_head`, `editor_tab`, `status` | 22, 35, 22 | 28, 36, 24 | the head of a folding part, a page tab, the line at the foot |
| `choice_line` | 0 | 2 | above 0 a switch and a second button are grey and the chosen word is underlined |
| `dense` | 31 | 28 | the most a control stands high in a panel, bar, quick look or list line (`look::dense`) |
| `field` | 0 | 36 | raises egui's own buttons, drop-downs and fields; 0: no more than `sizes.interact_height` |
| `tool`, `bar_tool` | 22, 26 | 28, 28 | icon buttons in panel heads and in the top bar |
| `command`, `panel_tab` | 24, 35 | 28, 36 | the command box; a tab of the bottom panel |
| `status_quiet` | 0 | 1 | 0: the status bar is on the accent; 1: on `chrome` with `text_2` |
| `activity` | 64 | 80 | width of the column of icons with words at the left |

`marks.quiet` (off in violet, on in `readable`): badges, numbers and captions are grey, a state pill keeps the colour of its words without a tinted ground, and record text in the list of problems and in the log is in ordinary small letters.

### Layout of pages and panels (`stack`, `page`)

`stack` (read by `look/stack.rs`) holds the insets of panels and pages. Violet: `page` 18, `wide_page` 23 from `wide_from` 1450, `feed`, `head`, `note`, `side`, `fold`, `words` insets, `side_gap` 6, `fold_gap` 3. `readable` puts every one of them on 0, 4, 8, 12, 16, 24 or 32 (`page` 16, `wide_page` 24); a test checks it. The values are in the two sources.

`page` (read by `look/document.rs`) holds the document page.

| Field | Violet | Readable |
|---|---|---|
| `column` (running text) | 600 | 712 |
| `margin`, `gap` | 32, 32 | the same |
| `beside`, `beside_gap`, `beside_from`: the column of references and notes beside the text, the room between, the page width it needs | 280, 48, 1200 | the same |
| `body`, `reading`, `chapter`, `headline` (size / line) | 13/20, 17/26, 20/28, 24/32 | the same |

The other fields of `page` are the gaps of a document (`block_gap`, `head_gap`, `small_gap`, `number_gap`, `formula_pad`, `figure_margin`, `notes_top`, `notes_gap`), its rows and cells (`row`, `cell_pad_x`, `cell_pad_y`), and `sign`, `mark_column`, `code_column`. `page` is given at a 13 px body and grows with `fonts.body.size`; `stack` does not.

## Layout rules

[ui/src/solution/look/layout_rules.rs](../ui/src/solution/look/layout_rules.rs) checks D55 on drawn pages in the normal tests: targets at least `controls.target`; a button or drop-down as high as `compact`, `control` or `item`; at most one filled button; one left edge in a document and nothing leaving its column; no overlap; every click target named; keyboard order follows reading. The whole window and the claim page have a written limit of violations. Type sizes, broken words and colours are not checked.

## Icons

[ui/src/icons.rs](../ui/src/icons.rs): Lucide icons (ISC, `ui/assets/icons/LICENSE`), one icon per concept. The table is in [ui/assets/icons/README.md](../ui/assets/icons/README.md).

## Where to look

`ui/tests/snapshots/palette.png` shows the colour tokens, `gallery.png` every component and icon, `readable_*.png` and `claim_page_readable_*.png` the readable theme in the window. A colour is written only in `theme.rs` and the theme files.

## Record: the research of 2026-12-16

What follows was written before the theme existed, on the owner's request. It is not updated and does not describe the window of today. Built from it at that time: role tokens (T1), Inter (T2), `theme::dock_style` (T3), parts of T4 and T6, the Relations canvas (T8). Code comments cite these step names and section 3.

### 1. Method

1. **Prototype tokens.** A worker read the prototype's CSS and extracted its design system: colours, type, spacing, shape, components and icons, with line numbers. The extract is summarised in section 3.
2. **egui baseline.** The defaults were read from the local egui 0.38.1 source: `Visuals::dark()` and the widget visuals.
3. **What egui 0.38 and egui_dock 0.23 can do.** Read from their source in the cargo registry.
4. **How others do it.** Rerun's `re_ui` is the most worked-out egui design system. Icon and font crates were checked on crates.io for egui 0.38 compatibility and licence.
5. **The window as it is.** Compared with the snapshots in `ui/tests/snapshots/` and the owner's screenshot of the prototype.

### 2. Why the window looks plain today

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

### 3. The prototype's design system, in short

The full extract is kept in the session's scratchpad. It is reproduced here only where the plan needs it.

- **Accent.** Violet: primary `#7153d6` (hover `#8365ee`), active tab line `#ac95ff`, lavender `#b2a1ff`, soft fill `#383151` with text `#d5c8ff`.
- **Text.** Primary `#eee` or `#dfe3ef`, secondary `#c1c6d6`, muted `#a1a7b9`, caption `#9ba2b6`.
- **Kinds.** Claim `#b69afa`, Finding `#55dabb`, Conflict `#ff879f`, Dataset `#7cbcff`, Experiment `#ffbc70`. Contested or conflict is pink; supported is mint.
- **Type.** Segoe UI at 13 px, 1.45 line height, with weights 500 to 780. Consolas for ids and code. No web fonts.
- **Shape.** Containers are square (radius 0) and separated by hairlines. Buttons have radius 4, inputs 7, node cards 7, dialogs 9, pills 12. Shadows appear only on node cards and dialogs (`0 20px 70px #080911aa`).
- **Canvas.** The graph sits on a dot grid (`#303341`, every 18 px) with a violet radial glow. Nodes have a halo: a kind-coloured ring 1.3 px wide (2 px when selected) on `#1c1f2c`. Edges are 1.55 px; supports is mint, challenges is a dashed pink, and each label sits on a chip `#1a1c27`.

### 4. What egui 0.38 offers for each gap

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

### 5. How Rerun does it (the reference egui design system)

`re_ui` keeps design tokens per theme (dark and light) in data files. It loads them into a struct once, applies fonts once, writes the tokens into each theme's `egui::Style`, and stores the style in the context. Widgets read the tokens through extension traits: `ui.tokens()`, which resolves by the ui's theme. A development flag hot-reloads the token file. Many tokens are written straight into `egui::Style`; the rest are read by custom widgets. Its colours are hue scales with named roles. (Sources: docs.rs `re_ui` `design_tokens.rs`, `lib.rs`, `hot_reload_design_tokens.rs`.)

What to take from it: **roles, not colours.** A panel asks for `tokens.surface.panel`, never for `#1b1d24`. A theme then becomes one struct, and a light theme or a palette change is a data change. We do not take its hot reload or its RON files for now: a Rust struct of `const` values is enough at our size, and it stays checked by the compiler.

### 6. Recommendation

1. **Tokens by role** in `ui/src/theme.rs`. Group them as `Surface` (app, rail, header, tabs, panel, tree, inspector, card, hover, selected), `Text` (primary, secondary, muted, caption, on-accent), `Accent`, `Status` (each a pair of fill and text), `Kind` (per record kind), `Line` (hairline and strong), `Radius`, `Space` and `Size` (row 31, header 42, status 24, rail 48). Keep today's constant names as aliases while the panels move over.
2. **Fonts.** Bundle Inter Regular, Medium and SemiBold, and add a Bold only if needed. They go in `ui/assets/fonts/` with the OFL text beside them. Keep Hack for monospace. Set `TextStyle::Body` to 13 px. Add helpers: `text::caption(..)` for the tracked uppercase, `text::title(..)` for semibold, and `text::id(..)` for monospace in the kind colour.
3. **Dock chrome.** Build one function, `theme::dock_style(&egui::Style) -> egui_dock::Style`, that sets every field above. The active tab gets a 2 px violet top line, the tabs get square corners, the separators are 1 px hairlines, and the tab bodies sit on the panel surface. Remove the lavender focus outline; show focus with the active tab's line instead.
4. **Components** in a new `ui/src/widgets.rs`: `tree_row` (full-width, 31 px, hover and selected fills, icon, count badge, status dot), `pill` (tinted), `count_badge`, `button_primary`, `button_soft`, `section_caption`, `search_field`. Panels call these instead of styling widgets inline.
5. **Icons.** Port the prototype's 27 SVG paths (option b). They are this project's own drawings, so the window and the prototype match exactly. They load through `egui_extras` with the `svg` feature and are tinted per state. If the owner prefers breadth over exactness, use `egui-phosphor` instead (option a); open question O12.
6. **A theme gallery snapshot.** A new kittest snapshot draws every component in each state: tree rows, tabs, pills, buttons, captions, a node. It is the one image to review after a change. It serves as our storybook, and it compares directly with the prototype.
7. **The Relations canvas** last: dot grid, glow, halo nodes, label chips and dashed challenges.

### 7. Plan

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

### 8. Open questions for the owner

- **O12 icons.** The prototype's own 27 SVG icons, which are exact and few, or Phosphor, which has about 1500 and is not the prototype's look? The recommendation is the prototype's own.
- **O13 UI font.** Bundled Inter, which looks the same on every platform and in CI, or the system Segoe UI, which is exactly the prototype's on Windows but falls back to another font elsewhere? The recommendation is Inter.
- **O14 light theme.** Plan for one now (tokens by role make it cheap later) or dark only? The recommendation is dark only, with tokens ready for a light theme.

### 9. Risks

- **R-TH1.** Font files add about 300 KB per weight to the binary. This is acceptable; take only the weights we use.
- **R-TH2.** The snapshots change at every step. Each change is checked by eye, never accepted blindly; the baseline rule in AGENTS.md is about fixtures, but the same care applies here.
- **R-TH3.** Changing the tab chrome must not change the tab titles or the accessible labels the kittest and control tests click on.
