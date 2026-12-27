# THEME-COMPARE: the prototype against the window, region by region

**Status: record** of 2026-12-16 · not updated · today: [THEME.md](THEME.md)

Written from two screenshots the owner sent:
- the prototype, [PULSE_SEED.html](../prototypes/PULSE_SEED.html), at 1915×934;
- the window at 330fd3f, at 1920×1080 on Windows, with Q-0009 selected.

**Built (2026-12-16, the lead and three Sonnet workers):**
- D1, region surfaces. The lead, in lib.rs.
- D2 and D3, the Explorer: section bands and 31 px rows with kind icons. Sonnet A, in explorer.rs.
- D3, the side tree width. The lead, in lib.rs: kept between 200 and 320 px whatever the saved layout says, tested by `ui/tests/sidebar_width.rs`. Without the clamp the test sees 769 px.
- D4 and D8, the header and the status bar: a centred filter with a search icon and a Ctrl K hint, ghost buttons with icons, and "project / revision" in the status bar. Sonnet C, in panels.rs.
- Queue: group bands, hairlines and 31 px rows. Sonnet C, in panels.rs.
- D6, the Inspector card: an id chip, the kind, a 17 px title, a full-width "Show relations" button, and DIRECT RELATIONS from the Relations answer. Sonnet B, in inspector.rs, tested in `ui/tests/relations.rs`.
- D7, the timeline card. Sonnet B, in inspector.rs.
- Shared pieces in `ui/src/widgets.rs`: the 27 prototype icons, `section_band` and `tree_row`.

- Polish pass (2026-12-16, the lead): JetBrains Mono, one spacing and type scale, queue cells centred, 28 px rows, record ids bright with the kind colour on the icon, no card inside the Inspector or History panels, kind icons in graph nodes, a filter that no longer covers the header buttons in a narrow window, and a taller Inspector in the default layout (0.66).

**Built after that (2026-12-17, the plan "polish after the prototype", Sonnet workers at low effort, the lead reviewing):** tokens and kind colours (c3bc394), D5 tab icons and a queue count (03d1d97), rail and header (8145a71), Explorer and queue bands (1290bc2), Inspector with side columns at full height and the timeline under the centre (3ec5bd4), graph zoom and Fit (d17c5f2), search suggestions (8ba6485), fixes from a visual review (cda54fa).

**Open:**
- The chips keep "(on)" and "(off)" because tests and UI-WALKTHROUGH.md quote them.

**Closed on 2026-12-18 (wave 1, fixed after review):**
- The Queue tab's accessible name reads "Queue, 11 records", and the active tab of each region is marked selected.
- Zooming the Relations graph keeps the centre node where it was on the screen. A changed depth or centre record starts with the centre node in the middle of the canvas.
- An edge goes round the disc, id and title of every node that is not one of its ends (a margin of 6 px at zoom 1, scaled with the zoom). It bends at one corner of the rectangle, or at two corners of one side (top, bottom, left or right); a rectangle it cannot pass is left alone and the others are still avoided. The field name of a link to the centre sits on a stretch of the edge that no node covers, and is left out (it stays in the node's hover text) when none is clear.

The owner's verdict: "our application lacks depth". This file compares the two by region and names the causes. It ends with an ordering plan. The tokens it cites are in [THEME.md](THEME.md) section 3, and the extract it rests on is the prototype's CSS.

## 1. The finding in one paragraph

The prototype gets its depth from **layers, bands and hierarchy**, not from shadows. Each region has its own surface tone. Each section opens with a filled header band. Each row has an icon, a medium-weight name and a muted second part. There are four levels of navigation: header, perspectives, breadcrumb and documents. The accent appears only at a few points: the active tab, the primary button and links. The window has the right colours since 0dcda99, but it puts them on **one plane**. Explorer, Queue, Inspector and History share one tone. Sections are lines of text. Rows are an id followed by a long grey sentence. There are two navigation levels, and the lower third of the screen is empty. The window looks flat because its structure is flat, not because a colour is wrong.

## 2. Region by region

| # | Region | Prototype | Window today | Effect on depth |
|---|---|---|---|---|
| 1 | Surfaces | Rail `#17181e`, the darkest. Sidebar `#1e2028`, lighter. Content canvas `#14161e` with a dot grid. Inspector `#1f212a` with its own head `#1c1e26`. The tone changes at every region border | Every tab body is `PANEL` `#1b1d24`. The rail and the strip differ only slightly | **High**: no figure and ground |
| 2 | Section headers | Full-width bands in `#252730` with a chevron, 10 px semibold, for "Projects · 5", "SEED · Research", "Knowledge" and "Workspace". The bands split the sidebar into blocks | Captions are lines of text on the panel ("PROJECTS · 0", "HALF-LIFE-3 · RECORDS · 98") | **High**: the sidebar reads as one list |
| 3 | Tree rows | 31 px. A 16 px icon in the kind colour or muted. A **short** label in medium weight and bright text ("C-017 · Claim", "Relation graph"). A status dot or count badge on the right. Hover and selection fill the full width | An id in monospace sky, then "· " and the whole title in muted grey, cut at the edge. No icons. Every row is equally loud | **High**: a wall of text |
| 4 | Sidebar width | `clamp(207px, 16vw, 280px)` | Took a third of the screen (610 px) in the owner's run: the saved layout keeps whatever width the user dragged, and nothing caps it | Medium: the centre is squeezed |
| 5 | Navigation levels | Four, each with its own look. (a) Header: logo, lab switcher, a centred search with an icon and "Ctrl K", and the DEMO, Voice and ? items on the right. (b) Perspective tabs with icons and counts (Research, Queue 3, LINKZ 2, Dev, SEED); the active one has a 2 px violet top line on `#22242d`. (c) Breadcrumb, with actions on the right ("Synthetic data", "Hide inspector"). (d) Document tabs with icons and ×, plus a segmented sub-switch (Evidence, Projects, Knowledge, Impact) and a "1 hop" control | Two. The header is a left cluster of egui buttons ("Open…", "HEAD · dfb5cec", the filter, "Needs author · 2 (off)", "Ready (off)"). Then the breadcrumb, then dock tabs without icons | **High**: no rhythm from top to bottom |
| 6 | Header controls | Ghost buttons with icons; the search is the centre of the bar | Boxed buttons with an outline; the "(off)" suffixes read as debug text | Medium |
| 7 | Tabs | Icons; active means a top accent line, a lighter fill and bright text; each tab has a 1 px right divider | Text only; active is a lighter fill (the focused tab has violet text); no dividers | Medium |
| 8 | Inspector | A structured card, top to bottom. A row with the id chip (`C-017` on a dark chip) and "Claim" in the accent on the right. A 17 px semibold title, then the statement. A status pill with "8 revisions ↗". A full-width primary **Open C-017** button and a secondary **Queue verification** button. A "DIRECT RELATIONS" caption, then rows with hairline separators: the field on the left ("← supports"), the id on the right in its kind colour | A large id, two pills and a small "Show relations". A 16 px title, a body card, key-value lines ("introduced 0.5.0", "needs [data]"). No actions, separators or relations list | **High**: the Inspector is where the eye lands |
| 9 | Bottom region | A "Research timeline" card: a title row with "Full history ↗" on the right, rows with mono id chips, the status in bright text, the reason right-aligned in lavender, and hairlines between rows. About 160 px tall | History with two dot-and-pill rows, then about 230 px empty | **High**: the empty lower third reads as unfinished |
| 10 | Status bar | An icon, then "Physics / Theory of Objectivity · Offline simulation"; actions on the right (Reset, Widgets) | The full path "<checkout>", the commit, and "Layout restored" | Low, but it reads as a log |
| 11 | Weights | Rows and buttons in 500; tab labels 600; captions 700; node names 720 | Rows in 400; only headings are semibold | Medium: no texture |
| 12 | Accent use | Rare and deliberate: the active tab line, the primary button, links | Lavender on the selected row text in both the Queue and the Explorer, on the focused tab, on chips | Low |
| 13 | Spacing | One grid: 12 to 16 px left padding everywhere; rows 31 px; card headers 40 px | Paddings differ by panel (8, 10 and 12 px); the Queue table, the Explorer and the Inspector start at different insets | Medium: "not orderly" |
| 14 | Window frame | A browser page, with no OS title bar | The Windows title bar "PULSE" above the header | Low; optional |

## 3. What "orderly" means here: one layout grid

| Measure | Value (prototype) | Use |
|---|---|---|
| Rail | 48 px | Fixed |
| Sidebar | 260 px default, 207 to 320 allowed | The first dock split, by fraction of the window width |
| Inspector | 340 px default, 270 to 380 | The right split |
| Header | 42 px | Fixed |
| Tab strip | 36 px | `dock_style` |
| Breadcrumb | 34 px | Fixed |
| Row | 31 px | Tree, Queue and relations rows |
| Card header | 40 px | Inspector head, timeline head |
| Status bar | 24 px | Fixed |
| Spacing | 4, 8, 12, 16, 24 | Margins and gaps; 12 inside panels, 16 for card padding |
| Type | caption 10.5 semibold tracked; small 11.5; body 13; row 13 medium; title 17 semibold; h1 19 | `theme` helpers |

## 4. Plan: depth first, then order

Ordered by depth gained per hour.

```mermaid
graph LR
  D1[D1 surfaces per region] --> D3[D3 tree rows]
  D2[D2 section bands] --> D3
  D1 --> D6[D6 Inspector card]
  D3 --> D9[D9 grid pass]
  D4[D4 header and search] --> D5[D5 tab icons and counts]
  D6 --> D7[D7 timeline card]
  D7 --> D9
  D5 --> D9
  D8[D8 status bar] --> D9
```

| Step | Content | Exit |
|---|---|---|
| D1 | Each tab body takes its region's surface: Explorer `TREE`, Queue and Relations the canvas `#14161e` (the Relations canvas already has it), Inspector and Evidence `#1f212a`, History the panel tone. Region borders stay as 1 px hairlines | The snapshot shows three distinct planes |
| D2 | `widgets::section_band`: a full-width `#252730` band, 28 px, with a drawn chevron and a tracked caption. Used by the Explorer sections and the Queue groups ("Needs you", "Waiting") | Snapshot |
| D3 | `widgets::tree_row`: 31 px; a kind icon (SVG from the prototype: target for claims, alert for conflicts, file for sources, and so on); the id in medium weight and bright text; the title as a muted second part in a shorter cut; a right slot for a dot or a count. The sidebar defaults to 260 px, and the saved width is clamped to at most 320 | Snapshot; the Explorer tests still click by id |
| D4 | Header: the logo, the project as a lab-style switcher, and the filter centred, wider, with a search icon and a "Ctrl K" hint on the right. "Open…" and the revision become ghost buttons with icons. The chips drop "(off)" and show their state by fill | Snapshot; the labels the tests use are kept or the tests updated |
| D5 | Tab titles carry an icon and, for the Queue, a count (drawn as "Queue 11", named "Queue, 11 records" for assistive technology); a 1 px divider after each tab | Snapshot |
| D6 | Inspector as a card. Head row: id chip with the kind on the right. Then the title, the statement, and status with a revisions count from the History. A full-width primary "Show relations" button. "DIRECT RELATIONS" lists the declared links of 1 hop from `Session::graph`, one row each with separators | Snapshot; a test for the relations rows |
| D7 | History as a "Timeline" card: a head row, rows with id chips and separators, and its height fitted to the content (the bottom split shrinks to it) | Snapshot |
| D8 | Status bar: a project icon and "project / revision" on the left, the full path on hover, actions on the right | Snapshot |
| D9 | Grid pass: one inner margin (12 px) and one row height (31 px) everywhere; the real-window run | Walkthrough and attack pass; the owner compares |

## 5. What stays different on purpose

- **No simulated content.** The prototype shows agents, DEMO, Voice and a "Queue verification" action. The window shows only what `pulse::view` holds (D21). Places with no data stay out, or are disabled with the reason.
- **Graph content.** The prototype's graph mixes experiments, runs and datasets. The window's Relations graph shows the record kinds the repository has.
- **OS title bar.** It stays until the owner asks for a frameless window. A frameless window needs its own drag and resize handling.

## 6. Look round 2: the 27 points from the 1920x1080 screenshot (2026-12-17)

State after waves 1 and 2 (a7c218d). "Partial" says what is left.

| # | Point | State |
|---|---|---|
| 1, 2 | Open tasks drew a check mark; questions a magnifier like the search field | Done: task is a circle with a dot, question a "?" in a circle |
| 3 | Kind "question" and status "open" in the same blue | Done: `theme::status_color` is apart from the kind colours (open is a neutral grey-blue) |
| 4 | "author" pill and NEEDS column said the same as the NEEDS YOU group | Done: no NEEDS column; other needs as a chip after the status |
| 5 | Inspector titles of 6 lines | Done: at most 3 lines, the full title on hover |
| 6, 7 | `[data]` as raw TOML; "body (no Statement section)" | Done: list values as chips, ids as id labels; the label is gone |
| 8 | Bare ids and a bright "none" in Evidence | Done: rows with icon, id, title and status pill; "none" muted |
| 9 | Four id styles | Done: one style everywhere (mono, `theme::size::ID`, kind colour), Explorer and Evidence rows included (e9f5ad6) |
| 10 | Three caption styles | Done: `section_caption` everywhere |
| 11 | Flat Explorer hierarchy | Done: kind groups as `sub_band` under RECORDS |
| 12 | A focus line on every active tab | Done: only on the focused tab |
| 13, 20 | Heavy queue header; a separate "11 shown of 11" row | Done: bare header with a hairline, the count at its right end |
| 14 | Relations twice, in Inspector and Evidence | Decided: both stay, so each panel reads on its own (Inspector: what the record declares; Evidence: reliance, with titles). Direct relations take one row of id labels in the fields' value column, so the repeat costs one line |
| 15, 25 | Project and revision three times; low-contrast status bar | Done: breadcrumbs show kind and id only; "viewing" dropped at HEAD; pale status text |
| 16, 27 | Region toggles in the breadcrumb; a dim disabled rail icon | Done: toggles at the bottom of the rail; disabled items brighter, with the reason on hover |
| 17, 18 | "RESEARCH EXPLORER" caption; the open project missing from Projects | Done |
| 19 | Wasted width in Evidence | Done above 700 px (three columns); no snapshot is that wide yet |
| 21 | No visible scrollbar | Done (always shown, thin); not checked by eye |
| 22, 24 | The filter hint; "(off)" on chips | Done |
| 23 | Empty header space; labs | Out of scope (S5) |
| 26 | Default window icon | Done: the pulse logo drawn in code |

New after wave 2, fixed in wave 4 (e9f5ad6): the rose "absent" box filled Inspector, Evidence and History at once (now only the Inspector; a muted line elsewhere); the projects and start cards were centred (now left-aligned); the RECORDS band caption was cut at 1280 px; the help rows had ragged stripes; every command suggestion carried the same glyph.


## 7. Look round 3: font, icons and colours (2026-12-17)

The owner judged the font, the icons and the colours still far from good after round 2. The findings and the resulting token system are in docs/THEME.md section 10; the independent review and its outcome are in docs/REVIEW-LOOK3.md.

| Area | Before (screenshot of round 2) | After (f1c307a) |
|---|---|---|
| Sharpness | soft text suspected | not the cause: both fonts carry TrueType hints and egui runs them; no ClearType in egui; hinting variants pixel-identical, default kept |
| Type sizes | 9 sizes plus 17 literal ones; captions 10 px; mono shrunk to 0.94 | 4 sizes (11/12/13/16), no literal size outside `theme.rs`, captions 11 px, mono unscaled and only for hashes and paths |
| Ids | 5 styles (mono green, mono violet, chip, regular, semibold) | one: Inter SemiBold 13 in `TEXT`, kind colour only on the icon in front |
| Icons | hand-drawn paths in two tables, 1.17 px stroke, clock/branch/file with several meanings | Lucide, one table, about 1.5 px at every size, one icon per concept (test) |
| Surfaces | 12 near-equal backgrounds | 4 layers plus hover and selected; every docked panel matches its active tab |
| Text greys | 9 | 3 plus disabled, contrast tested |
| Violet | 11 places, a violet status bar, a solid Show relations | interaction only: selection, focus, links (one colour), the dialog's primary action; Show relations soft; status bar neutral |
| Status and kind colours | mint, sky and violet each meant a kind, a status and more | statuses green/amber/rose only; kinds six hues at one lightness, on icons only |
| Side defects | "PROJECTS 0" over a listed project; an orphan "Two choices, both the author's:" line | count includes the open project; the paragraph keeps its list, as plain text capped at 4 lines |

Real window on Windows at f1c307a: walkthrough 16/16, attack 20/20, exit code 0.
