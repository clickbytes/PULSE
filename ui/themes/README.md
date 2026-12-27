# Theme profiles

A profile is a partial theme: only the tokens it changes, in JSON. Missing tokens keep the built-in
theme (`Theme::default()`, which has no file). Open the DevTool with `devtool theme editor` in the
command search (debug builds), then load a profile in its Profile picker; Save profile and Save as
write one.

| Profile | What it changes |
|---|---|
| `inter-medium` | One weight heavier: body, small, pill and button at 500; id, strong, caption and title at 600. |
| `segoe` | Text family "Segoe UI" (a Windows system font, so it needs Windows); `y_offset` 0.0. |
| `plex` | Text family "IBM Plex Sans" and code family "IBM Plex Mono" (in `ui/assets/fonts/dev/`, debug builds only); `y_offset` 0.04, `mono_y_offset` 0.0. |
| `compact` | Every text size 1 px smaller (body 12, caption 10, title 15); row 25, table row 27, band 27. |
| `comfortable` | Body 14, the other text sizes 1 px larger; row 32, table row 35. |
| `readable` | The readable theme of the mockup: its grey surfaces and text (violet stays the accent and the selection), neutral record kinds but the conflict, captions 12 at 500, section heads 17, code 12, quiet marks (grey badges and numbers, states as coloured words without a tinted ground, record text in ordinary small letters), the heights of controls (28, 36, 44, least 24), the document page (column 712, beside 280) and the panel insets on the spacing scale. The program starts in it; the built-in violet theme is the second choice in Settings, "Appearance". |
| `high-contrast` | Brighter `text_2` (#d8d9e0), `text_3` (#bcbec6, at least 7:1 on every surface), `line` and `line_strong`. |

The fonts that are not bundled (Segoe UI, IBM Plex) only exist in a debug build; a release build
falls back to the bundled Inter and JetBrains Mono NL. `y_offset` is tuned per family: the values
above put the capitals where the built-in theme puts them.

Name a profile with lower-case letters, digits and hyphens: `<name>.json`. The tests check that every
profile here loads, differs from the built-in theme and survives a round trip.
