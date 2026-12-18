# Code review UI2: the window (ui/src, ui/tests), committed version

Reviewer: independent pass over the committed window, read-only with respect to `ui/` (Sonnet is still editing the working tree; nothing in `ui/` was changed).

## Scope and method

- Snapshot: HEAD `f1f7499` (after T7, `5e87762`). The first read of this pass was of an older commit (before T7); the diff against it was read too, and the findings below refer to the current HEAD only.
- Read: `ui/src/lib.rs`, `ui/src/panels.rs`, `ui/src/theme.rs`, `ui/src/main.rs`, `ui/tests/walkthrough.rs`, `ui/tests/support.rs`, `ui/tests/persist.rs` (the layout and state tests), and `docs/UI-WALKTHROUGH.md`. `egui_extras` 0.38.1 and `epaint` 0.38.1 read from the cargo registry where needed.
- Run: the committed tree exported to a scratch copy (`git archive HEAD`) and built there with its own target directory. `cargo test -p pulse-ui --test walkthrough`: 7 of 7 pass. A probe file, `ui/tests/r2_probe.rs`, was added in the scratch copy only (11 probes, R01 to R11). The probe file is `C:/Users/ppotepa/AppData/Local/Temp/claude/s/643139544036/scratchpad/ui-r2/full/ui/tests/r2_probe.rs`.
- Tags: **[run]** = reproduced by running; **[read]** = reading only.
- Severity: **bug** = wrong output, crash or a broken contract, reproduced; **risk** = divergence, a silent failure, or a latent problem; **nit** = small or cosmetic.

## Findings

| ID | Sev | Where | Trigger | Observed (expected) | Tag |
|---|---|---|---|---|---|
| W1 | bug | `ui/src/panels.rs` (queue rows, Inspector title and statement, all text), epaint `text/fonts.rs:806` | A record title with a character the bundled font lacks: an emoji (U+1F9EA), CJK (中文), Arabic, a check mark (U+2713), an arrow (U+2192), a superscript minus (U+207B), or the Celsius sign (U+2103). | The window panics while drawing: `No glyph for "🧪" (U+1F9EA) in Proportional. Installed fonts: ["Ubuntu-Light", "egui-icons"]`. The same panic fails any kittest that draws such a title. Latin accents, Greek, ±, ≈, µ, °, ², Δ, U+2212, subscript 2, combining marks, a bell and bidi overrides draw fine. A 12,800-character ASCII title draws fine. (Expected: tofu or a fallback font, never a crash.) Fix: set `MissingGlyphPolicy::Tofu` (the epaint hint names it), or bundle a fallback font with these ranges. The statement, body and field values go through the same label path; that part is [read]. [run R03, R09, R10] |
| W2 | bug | `ui/src/lib.rs:138` (set), `ui/src/panels.rs:358` (read); the flag is never cleared | Any selection change. | `scroll_to_selected` becomes true and stays true (run: still true after 10 frames, R06). Every frame, the queue table calls `scroll_to_row` for the selected row, so after the first selection the list snaps back to it: the user cannot scroll the selection out of view. (Expected: the flag clears once the table has scrolled.) The snap-back follows from `egui_extras` applying `scroll_to_row` each frame (`table.rs:434`); the pointer behaviour itself was not run. [run flag; read effect] |
| W3 | risk | `ui/src/panels.rs:504` (`if let Some((_, Ok(r)))`) | A tag on a commit that is not an ancestor of HEAD (for example a tag on a side branch), then select a record that changed there. | `retro` fails with `... is not an ancestor ...` and the error is stored (run: `retro is_err=true`). The Inspector still shows "Viewing v-side; later corrections shown in amber" but no correction line, and the error text is nowhere on screen (R07). A correction can be hidden without a word. (Expected: the error is shown in amber or rose in the Inspector.) [run R07] |
| W4 | risk | `ui/src/panels.rs:212-221` (`chip`), used at lines 188 and 193 | The "Needs author" and "Ready" filter chips, on and off. | The on and off states differ only in fill and text colour; the label text is the same ("Needs author · 2", "Ready") in both states. Colour is the only carrier of the filter state. (Expected: a word for the state, e.g. "Ready: on" / "Ready: off"; avoid a check mark, which W1 shows the font cannot draw.) [read] |
| W5 | nit | `ui/src/lib.rs:568` (`status_text`) | An error on the status bar. | An error is rose and an ordinary message is muted; the text has no "error" word. The distinction is colour only. (Expected: a prefix such as "Error:" for refusals.) [read] |
| W6 | risk | `ui/src/panels.rs:183-186`, `ui/src/lib.rs:222-226` (`short_commit`) | The queue answer is an error. | The top bar chip reads "Needs author · 0" as a real count, and the top bar shows "HEAD · " with no commit. The queue panel does show "Cannot read repository: ...", so the error is not hidden, but the count is wrong. (Expected: no count, or a dash.) [read] |
| W7 | nit | `ui/src/lib.rs:100` (`revisions().unwrap_or_default()`); `ui/src/lib.rs:153` (`refresh_head`) | `revisions()` fails; or a tag is made after the window opens and then F5 is pressed. | An error gives an empty picker with no message. The picker list is read once at open and F5 does not refresh it, so a new tag is not offered until restart. (Expected: the list refreshes with F5; the error reaches the status bar.) [read] |
| W8 | nit | `ui/src/panels.rs` (`queue`, `Some(Err)` arm); `ui/src/lib.rs` (`Model::new`) | A repository with no commits (`git init` only). | The status bar shows "cannot open ...: unknown revision HEAD" (run R04), and the queue panel says "No repository opened.", which contradicts it. (Expected: "Cannot read repository: ..." in the queue panel, as for other errors.) [run R04] |
| W9 | nit | `ui/src/panels.rs:176-181` (Enter in the filter box) | Enter with text that is not an identifier, e.g. "é-0001". | Nothing is selected and no message is shown; the filter still hides every row (run R05: selected stays None, status empty). (Expected: a short message, or the text used as a filter only.) [run R05] |
| W10 | nit | `ui/src/lib.rs:401` (layout save) | The dock cannot be serialised. | `serde_json::to_value(&self.dock).ok()` turns the failure into no saved layout, silently. (Expected: the status bar says the layout was not saved.) [read] |
| W11 | risk | `ui/src/lib.rs:10` (`pulse::state::State`), `ui/src/lib.rs:153` (`pulse::git::Git::short`) | Rule D21: panels call only `pulse::view` and `pulse::command`. | The panels (`ui/src/panels.rs:8-9`) import only those two (checked by grep). The window root, not a panel, imports `pulse::state` for the state file and calls `pulse::git::Git::short` for the F5 message. Both are outside view and command. (Expected: move the short-commit helper into `view`, and the state file behind a `command` or `view` call, or record the exception in the decisions.) [run grep, read] |
| W12 | nit | `ui/src/panels.rs` (`inspector`, `evidence`, `history`: `Err(e)` arms) | An Inspector, Evidence or History answer is an error. | The raw error text is shown in rose with no prefix ("unknown revision ..." without "Cannot read"). It is visible, but its kind is not stated. [read] |

## Walkthrough coverage (docs/UI-WALKTHROUGH.md)

The committed walkthrough test (`ui/tests/walkthrough.rs`, steps 1-17 and 19) passes 7 of 7 [run]. Persistence (step 20) is in `ui/tests/persist.rs`. Each step is judged on whether the asserted text is the text the step names, and whether the named action is performed.

| Step | Named text / action | What the test does | Status |
|---|---|---|---|
| 1 | "Queue"; four tabs | tab labels asserted (`steps_1_to_8`) | covered; the launch command is not run |
| 2 | "11 shown of 11" | asserted | covered |
| 3 | J selects Q-0001, shown in violet | `ui.selected == Q-0001` (state); violet not checked | partial: state, not the screen |
| 4 | "2 shown of 11" | asserted | covered |
| 5 | "11 shown of 11" | asserted | covered |
| 6 | "ready only" in the filter chips | asserts "Ready" (the chip text); "ready only" is not on screen [run R08] | **not covered as named**: the text differs; the filter flag is not checked |
| 7 | "1 shown of 11" | asserted, and selection checked | covered |
| 8 | "11 shown of 11" | asserted | covered |
| 9 | Inspector title "S08 Lost City methane: its carbon is radiocarbon-dead" | asserted | covered |
| 10 | Tab to Evidence; S-0007 with S-0001, S-0003, S-0006 above | four labels asserted; no Tab; order and focus not checked | partial |
| 11 | Home, then J to S-0001; "also supports: C-0006, C-0014, C-0016" | text asserted; Home and J not pressed (the text shows whatever is selected) | partial: text yes, action no |
| 12 | End; "Cited in prose (not reliance)" with I-0002 under it | heading asserted; "I-0002" anywhere on screen; End not pressed; "under" not checked | partial |
| 13 | Ctrl+R shows HEAD and the tags; Esc closes; no "v0.7.0" after Esc; Ctrl+R again | HEAD (picker item) asserted; picker closed asserted; tags and "no v0.7.0" not asserted | partial |
| 14 | "Viewing 9444f6d^; later corrections shown in amber" | asserted exactly, and revision and label checked | covered |
| 15 | Ctrl+K C-0012; "reported" in the Inspector status row | `query_all_by_label("reported")` anywhere on screen (History tab has status pills too) | weak: the status row is not checked |
| 16 | "later correction: withdrawn"; status row still "reported" | overlay text asserted; status row not checked | partial |
| 17 | "absent at 3c1912f"; no status or title from HEAD | "I-0002 is absent at 3c1912f" asserted (a superset of the step text); S-0001 absent as a proxy for "no title from HEAD" | covered text; proxy is weak |
| 18 | Ctrl+Shift+0; "Layout reset" | not in `walkthrough.rs`; `reset_layout_command_reports_in_the_status_bar` asserts lower-case "layout reset" [run R08 shows "Layout reset" absent] | **not covered as named**: the text differs |
| 19 | Tab to the Queue, Ctrl+W; "The Queue cannot be closed" | clicks the Queue tab instead of Tab; text asserted; "Queue" label check is trivially true | covered text; focus by click |
| 20 | Alt+F4, restart; "Layout restored" | `persist.rs::a_moved_tab_is_restored_from_the_state_file` asserts "Layout restored" on a reopened app; Alt+F4 not pressed | covered in `persist.rs` |

**Uncovered as named:** steps 6 and 18 (the asserted text is not the text the step names). **Covered by text only, with the named action not performed:** steps 3, 10, 11, 12, 13, 15, 16, 17, 19. Step 18 is also not in the walkthrough test file, although its wording is in the walkthrough.

## Checks that passed

- (b) Panels: `ui/src/panels.rs` imports only `pulse::command::Command` and `pulse::view` types; no `std::process`, no `Command::new`, no `git`. The rule-level exception is in the window root (W11).
- (f) Cache: `Model::refresh` runs once per frame before the panels and compares keys (`(revision, filter)`, `(revision)`, `(revision, id)`); it recomputes only when a key changes. Idle frames do no git work (`idle_frames_do_not_touch_git` passes). F5 clears all four caches and recomputes in the same frame (R01: after F5 the window shows the new commit, and the status says "HEAD is now ...").
- (e) Empty queue (a repository with nothing open): no panic, the queue shows "0 shown of 0" and J does nothing [run R04]. A 12,800-character ASCII title: no panic [run R09]. A non-ASCII identifier typed into Ctrl+K: no panic [run R05].
- `egui::Id::unique` in `theme.rs`, `lib.rs` and `panels.rs` hashes its source with fixed seeds, so the ids are the same on every frame. It is not a per-frame id problem.
- Ctrl+S: with no state file, the command is refused with "no state file is open" [run R02]. With a state file (the binary always passes one unless the platform has no APPDATA or HOME), it captures and reports "froze C-0001 at ..." [run R11]. Not a defect in the binary.
- Errors from `apply` reach the status bar (`Model::run`), and a refused command leaves the state unchanged (`a_bad_revision_goes_to_the_status_bar_and_changes_nothing` passes).
- A queue error ("Cannot read repository: ...") and an Inspector error are shown on screen, not swallowed.
- Text truncation: the queue title uses `truncate()` with a hover tooltip; the related-record titles are cut by characters (`chars()`), so there is no byte-slicing panic on non-ASCII.

## Test gaps

- No test draws a title or statement with a character outside the bundled font (W1). The walkthrough data has none, and `snapshot.rs` uses the same half-life-3 `window()` helper.
- No test checks that the scroll flag clears (W2).
- No test covers a retrospective error (W3) or an error from the revision list (W7).
- Steps 6 and 18 are asserted with different text; step 18 is outside the walkthrough file (see the table).
- No test checks the filter state as text (W4).

## Notes

- Reviewed commit: HEAD `f1f7499`. Sonnet's working-tree edits to `ui/` were not read, as instructed.
- The probe file and the exported copy are in the scratch directory only; nothing was committed, and nothing in `ui/`, `src/` or `tests/` was changed.
- The coordinator's claim "the window shows the commit it opened until F5" holds: R01 shows F5 reading the new HEAD in the window (rows and commit both change).

## Suggested order of fixes

1. W1 (crash): set `MissingGlyphPolicy::Tofu` or add a fallback font, and add a test with a title containing an emoji and a check mark. This is the only finding that can take the window down.
2. W2 (scroll): clear `scroll_to_selected` after the table is drawn, and test that the flag is false after one frame.
3. W3 and W6 (silent errors): show the retro error and the count error on screen.
4. W4 and W5 (colour-only carriers): add the words "on"/"off" to the chips and an "Error:" prefix to refusals.
5. Walkthrough: make steps 6 and 18 assert the named text (or change the text in the walkthrough), and move step 18 into `walkthrough.rs`; add the steps that name an action (Tab, Home, End, J) to the tests.
6. W11 (rule D21): move the short-commit helper into `view`, and decide on the state-file import.
7. The nits.

## Lead's status (2026-12-15, after f26b2ff)

- W1 fixed: system fonts as fallbacks (eframe `system_fonts`) and `MissingGlyphPolicy::Tofu`; kittest test with emoji, CJK, Arabic, check mark, arrow, superscript minus and Celsius sign; the release window ran 6 s on such a title (rendering not seen).
- W2 fixed: the flag is a `Cell` taken by the frame that scrolls; test.
- W3, W6, W7, W12 fixed: errors are shown as `Error: ...` in rose, a failed count is `?`, never 0; tests inject errors.
- W4, W5 fixed: chips read `(on)` / `(off)`; status-bar errors start with `Error: `.
- W11 decided: D21 covers the panels; the app shell owns the state file and may use `pulse::state` and `Git::short` (comment in `ui/src/lib.rs`).
- W8, W9, W10 fixed in polish round 2 (commit 4709f8d): tests in `ui/tests/polish2.rs` (`an_empty_repository_says_it_has_no_commits` and the two after it). Iteration 3 added `a_command_after_a_failed_open_repeats_why_it_failed`.
- Walkthrough steps 6, 18 and 19: the document now names the texts the window shows.
