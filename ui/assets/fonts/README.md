# Fonts

Inter, static TTF files used as the window's proportional font (`ui/src/fonts.rs`).

- Files: `Inter-Medium.ttf` (body text), `Inter-SemiBold.ttf` (ids, titles, captions). Regular is not bundled: at 13 px in egui's greyscale rendering it read too thin on the dark panels.
- Source: https://github.com/rsms/inter/releases/tag/v4.1 (`Inter-4.1.zip`, folder `extras/ttf/`)
- Version: Inter 4.1 (released 2024-11-16)
- Licence: SIL Open Font License 1.1, text in `OFL.txt` (copied from the release's `LICENSE.txt`)

JetBrains Mono, the monospace font for hashes, commits and paths (`ui/src/fonts.rs`).

- File: `JetBrainsMonoNL-Regular.ttf` (the NL build: no programming ligatures, so `->` stays two characters)
- Source: https://github.com/JetBrains/JetBrainsMono/releases/tag/v2.304 (`JetBrainsMono-2.304.zip`, folder `fonts/ttf/`)
- Version: JetBrains Mono 2.304
- Licence: SIL Open Font License 1.1, text in `JetBrainsMono-OFL.txt` (copied from the release's `OFL.txt`)
