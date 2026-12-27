# Wizard visual QA

**Status: current** · checked against the code 2026-12-27

The opt-in test renders the production authoring form and structure review at
440 × 760 and 1180 × 760, in English and Polish. The test uses the Pulse theme
and the actual wizard controls inside a scrollable egui harness. It excludes
outer Setup sections and native window chrome. A disposable two-study example
shares a Data binding and a Main repository. The test opens only the
in-memory draft and structure review.

Run with the existing snapshot feature and a local wgpu adapter.

```powershell
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$visualBuild = Join-Path $env:LOCALAPPDATA 'pulse/pulse-research-build-20261218'
rtk proxy cargo test --offline --target-dir $visualBuild -j 2 -p pulse-ui --features snapshots --lib render_wizard_authoring_and_review -- --ignored --nocapture --test-threads=1
```

The test prints a fresh output directory under
`$env:LOCALAPPDATA\pulse\wizard-visual-*`. It writes direct PNGs, independent
of the snapshot comparator and its update switch. The narrow view also
captures the review after keyboard focus brings the shared repository's local
path into view. The test checks the focused binding action and local-path
field against viewport bounds and verifies the PNG dimensions. It does not
exercise native scaling, screen readers outside AccessKit, or the native
window compositor.

The sections that follow are results of the runs on their days and are not run again for this status.

## Initial Windows render

The offline test passed and generated ten PNGs under
`$env:LOCALAPPDATA\pulse\wizard-visual-v6jIqC`. The four form images, four
review images and two focused narrow source images were inspected.

- At 440 px, the Polish repository action row wrapped the removal control to
  its own line. The selected study, both bindings and focused Add binding
  action stayed visible without text overlap in either language.
- The review showed portable file creation separately from local paths. Both
  studies appeared under each shared repository with their exact IDs, roles
  and roots. Keyboard focus scrolled the narrow review enough to expose the
  second repository's full path editor.
- Live preview sits below both repository forms. Its button is partially
  visible at the bottom at 1180 × 760 and below the fold at 440 × 760. The
  review captures do not establish full-window keyboard access to that footer.
- Collapsed repository and study pickers have weak visual disclosure cues
  because they look like surrounding text when unfocused. The harness itself
  leaves black space below the short form and omits the surrounding Setup
  controls.

## Responsive layout verification

The rerender passed and generated ten updated PNGs under
`$env:LOCALAPPDATA\pulse\wizard-visual-LW62xy`. At 1180 × 760, the
repository and study controls occupy aligned columns. The review displays
structure and portable file creation beside local sources. The live preview
button is fully visible in both languages on the wide review.

At 440 × 760 the same sections stack in order. The repository and study
pickers have a visible border and a plus/minus cue in both layouts with
unchanged accessible names. The focus assertions passed for the binding
action, shared repository path and live preview button in every configuration.
The narrow review still needs vertical scroll for the last repository and
live preview. This result uses a single-scale headless viewport. Native
window scaling and compositor behavior remain outside this check.

## Dashboard and experiment editor review

The expanded opt-in render generated 20 PNGs. At 1180 × 760 the first experiment editor placed fields across the full width. With the shared two-column primitive, the [Polish source fields and notes](examples/authoring/experiment-wide.png) now fit side by side with both question and protocol enabled. At 440 × 760 the [stacked editor](examples/authoring/experiment-narrow.png) requires scrolling to reach the final action. The [focused action](examples/authoring/experiment-action.png) remains fully visible. The [dashboard editor](examples/authoring/dashboard.png) shows disabled boundary moves, a hidden Tasks widget and separate apply and discard buttons. These are direct local harness renders, without native chrome. Existing snapshot expectations are unchanged.
