# T1 stack spike: measurements (2026-12-15, Windows 10, Rust 1.99)

**Status: record** of 2026-12-15 · not updated

Stack: eframe 0.38.1 (`glow`, `default_fonts`, `accesskit`, `x11`, `wayland`; no default features),
egui_dock 0.23.0 (`serde`), dev: egui_kittest 0.38.1 (no `wgpu`, no `snapshot`).
Other resolved versions (Cargo.lock): egui 0.38.1, accesskit 0.25.2, kittest 0.5.0, winit 0.30.13,
glow 0.17.0. Feature `snapshots` = `egui_kittest/snapshot` + `egui_kittest/wgpu` (not built or run here).

| Measurement | Value |
|---|---|
| Clean `cargo build -p pulse-ui --release` (after `cargo clean --release`, deps already downloaded) | 74 s |
| Incremental release rebuild after touching `ui/src/lib.rs` | 8 s |
| Release binary `target/release/pulse-ui.exe` | 7 989 760 bytes (7.6 MiB) |
| Core `cargo test` at the root, before the UI crate had dependencies (warm build) | 19 s, 8 result lines ok |
| Core `cargo test` after (two runs, warm) | 22 s and 24 s, 8 result lines ok |
| `cargo tree -p pulse` lines matching egui or eframe | 0 |

The core timing difference is not a measurement of the workspace change: the lead edited `src/` and
`tests/view.rs` between the runs, and the test suite spawns git processes (its own times vary by
seconds). Core has no GUI dependency, so the compile graph of `cargo test` is unchanged.

`cargo test -p pulse-ui`: 1 smoke test passes (0.03-0.14 s), no GPU. `cargo clippy -p pulse-ui
--all-targets -- -D warnings` clean; `cargo fmt -p pulse-ui` applied.

Window: `target/release/pulse-ui.exe D:\Git\origins\half-life-3` stayed running for 6 s (process
present in `tasklist`, empty stdout/stderr), then was killed. Nothing was seen on screen.

## What failed and how it was fixed

- `egui` is not a direct dependency; eframe re-exports it as `eframe::egui`, which is used instead
  (avoids a version mismatch).
- egui 0.38 deprecations rejected by `-D warnings`: `Id::new` (now `Id::unique`) and
  `Panel::show_inside` (now `show`).
- kittest's accessibility check fails the frame: egui_dock 0.23 draws its two splitters without an
  accessible name ("2 widget(s) lack accessible name"). The smoke test builds the harness with
  `with_accessibility_check(false)`. Open item: later tests should re-enable it if the splitters can
  be named (a wrapper cannot reach them from outside egui_dock).
- egui_tiles was not needed.

## Notes for T4/T7

- egui_dock 0.23: `TabViewer::is_closeable(&self, &Tab)` (the old `closeable` is deprecated) is used
  to keep Queue closable-free; `DockArea::show_inside(ui, viewer)`; `DockState<Tab>` with
  `serde` feature serialises the layout.
- eframe 0.38: `App::ui(&mut self, ui, frame)` replaces `update`; tab titles are found by
  `get_by_label` through AccessKit.
- Not verified: the Queue tab being non-closable in a running window (only coded), the Linux build.
