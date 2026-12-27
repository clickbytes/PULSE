# Research Workspace review

**Status: record** of 2026-12-18 · not updated

## What to check

Use the bundled `half-life-3` history on `main`. The [keyboard walkthrough](UI-WALKTHROUGH.md#current-record-document-route) describes the keys. The checks below deliberately keep a queue selection and a different document open.

| Action | Expected result |
|---|---|
| Select Q-0001. Open C-0013 from a highlighted Ctrl+K suggestion with Shift+Enter. | C-0013 opens in the center. The Inspector, Evidence and History still describe Q-0001. |
| Read C-0013 through “Against the source”. | The statement, evidence, alternative explanation, pathway discussion and final caveat are readable by scrolling. Supporting records include the title of S-0007. |
| Open the document's relations. Change between one and two hops. | The graph stays centered on C-0013. The list selection remains Q-0001. |
| Click S-0007 in the graph and return to the document. | The graph follows S-0007. Back to document restores C-0013 without silently changing the selection back. |
| Change projects, then revisions. | The saved tab identifies a record ID. Each answer comes from the current project and shared revision. An absent record is shown as absent. The previous graph return action is cleared. |

## Review decisions

- The original document offered only **Select record**. A regression test first failed because the document had no **Show relations** action. The existing preview action still follows the selection.
- A first routing change also redirected the selection Inspector. It was rejected. Graph loading and readiness now use their own target, including when there is no selection. A separate transient return ID survives a graph-node click.
- A first loading guard hid the previous preview immediately. The existing asynchronous-view test caught this. While loading a new selection at the same revision, the prior preview remains visible and disabled.
- Full-width actions left too little room for links at 800 px. Compact actions wrap, and new documents open beside Queue. Existing dock positions are retained. The focus indicator distinguishes an individual record tab from the Inspector.
- The document uses the supplied body, with the statement as fallback. Section headings are styled and inline Markdown remains readable as text, including link targets. Reading the record does not follow external links.
- The original Windows capture showed a withdrawn correction while another record was loading corrections. The preview now checks the exact displayed ID and revision for the loading notice, successful answer and error. The regression test holds a cached C-0012 correction while displaying C-0013.
- Ctrl+K keeps filtering the Queue as the user types. Escape, Shift+Enter on a suggestion and command activation restore the text filter from before Ctrl+K. An ordinary click away keeps the typed filter. A chosen suggestion is discarded when the query, result list, project or revision changes.
- A graph node can already be the list selection. In this case a successful selection still moves the graph away from the document center. The return action survives. Changing a filter with no list selection leaves the document graph in place.

## What changed on screen

| View | Review result |
|---|---|
| [Preview](../ui/tests/snapshots/window_c0013.png) | The two actions sit above the excerpt. Full record text is a click away. The excerpt remains intentionally compact. |
| [Document](../ui/tests/snapshots/window_document_c0013.png) | The title leads the center column. The focused tab and footer name C-0013. The other panels label Q-0001 and its revision. |
| [Document graph](../ui/tests/snapshots/window_document_relations_c0013.png) | The graph identifies its center and the document to which Back returns. The graph and Inspector can refer to different records. |
| [Narrow document](../ui/tests/snapshots/window_document_narrow.png) and [Queue](../ui/tests/snapshots/window_narrow.png) | At 800 × 700, the primary area now shows the statement and evidence instead of ending at the Statement heading. Ctrl+B toggles Explorer in the lower tab group. |
| [Projects](../ui/tests/snapshots/window_projects.png) | The test checks the actual asynchronous scan, including a missing pin, before replacing the temporary directory prefix in the display. This keeps random folder names out of the image. |

Reviewed changes to 13 existing references and three new document images before accepting them. The DevTool editor reference stayed unchanged. The fixed-size renders are the basis for layout comparison. The Windows control walkthrough checks the live renderer and original selection path. Its window size can vary by desktop. The additional document and graph route was exercised in egui_kittest.

## Validation environment

The shared checkout was on Windows. The running debug application locked the default executable, so validation used `--target-dir target/qa-target`. The checkout volume refused hard links. Cargo fell back to copying incremental files. The Windows script used a fresh output directory under the user's temporary folder on a volume supporting hard links, then the evidence was copied back into the project. No screenshot write safeguards were relaxed.

### Results on 17–18 December 2026

| Check | Result |
|---|---|
| `cargo test --workspace --target-dir target/qa-target --no-fail-fast` | 375 passed, 1 ignored |
| `cargo test -p pulse-ui --features snapshots --target-dir target/qa-target --no-fail-fast -- --test-threads=1` | 225 passed, 1 ignored, including 14 window, 2 gallery and 1 DevTool image checks with updates disabled |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --workspace --all-targets --target-dir target/qa-target` | Passed. Only the incremental-cache filesystem warnings described above remained. |
| `pwsh -File tools/windows_window.ps1` with a fresh `OUT` | Default glow renderer. Walkthrough 16 passed, control-channel client 20 passed, 0 failed and 3 skipped. PNG capture successful, normal exit 0. |
| `py -3 -B tools/verify.py` | Baseline examples and local documentation links passed. |

The two Rust suites overlap. Each skips the same native screenshot test because the headless harness cannot satisfy that viewport request. The Windows script exercises it in an actual window. The control client skipped the optional log-file check, the slow idle timeout and the case without a write root. The optional wgpu window renderer and other operating systems were not exercised in this iteration.

A separate locked-dependency rerun of the asynchronous view, document, tab, suggestion, graph, walkthrough, project dialog and accessibility suites passed all 86 checks.

An additional rebuild after a start-card copy edit hit Windows linker error LNK1107 on two incremental test objects. Setting `$env:CARGO_INCREMENTAL="0"` for the verification process and limiting compilation to `-j 4` avoided those cached objects. Both full suites passed again with the same totals. This setting was local to the test process and did not change the project's Cargo configuration. The temporary build cache was removed after validation.

Two additional Windows runs exited before the last PNG was saved. The second returned Windows status 0xC000013A. The cause was not established. Repeating the unchanged script in a separate PowerShell process passed the full run, including the final PNG and normal window exit.

Local run artifacts are under `target/ux-review/`. Open `PULSE-review.html` there for the self-contained comparison. The `before/` folder holds the original images. The `final/` folder includes the reviewed candidates, test logs and `window-isolated/` captures. These local artifacts can be removed by a build cleanup. The current snapshot references are in the test tree.

## Files and responsibilities

| Area | Files |
|---|---|
| Rendering and controls | `ui/src/inspector.rs`, `ui/src/inspector/document.rs`, `ui/src/explorer.rs`, `ui/src/panels.rs`, `ui/src/theme.rs`, `ui/src/widgets.rs` |
| Navigation, worker requests and keyboard handling | `ui/src/graph.rs`, `ui/src/keys.rs`, `ui/src/lib.rs`, `ui/src/model.rs`, `ui/src/shell.rs`, `ui/src/suggest.rs` |
| Regression tests | `ui/tests/document.rs`, `ui/tests/record_tab.rs`, `ui/tests/suggest.rs`, `ui/tests/snapshot.rs`, `ui/tests/snapshots/`. The project opener assertion in `ui/tests/debt.rs` now matches the exact label so it cannot select **Open in tab**. |
| Design and use | [Shell](SHELL.md), [walkthrough](UI-WALKTHROUGH.md), this review |

Development and review were separate assignments. The QA agent wrote and ran regression checks and reviewed rendered changes, the coordinator reviewed the integration and repeated the acceptance checks. No human usability or assistive technology session was performed.

## Scope and next acceptance gate

The window remains read-only against research data. The layout format is unchanged. Record tabs share one revision. Independent comparisons, full-text indexing, Project Overview and labs remain separate work.

1. Run the keyboard and pointer walkthrough on a working project, including a narrow window and a return to the previous width. Confirm that the source, document and list selection are distinguishable. Check whether the graph needs a keyboard cursor for discovering unknown sources. The current workflow uses a pointer for individual graph nodes and Ctrl+K for known IDs.
2. Before independent per-tab revisions, define the identity of each comparison side and how refresh, missing records and saved layouts behave. Exercise C-0012 before and after the withdrawal, and I-0002 at a revision where it is absent.
3. Then evaluate Project Overview and labs against the same selection, evidence and revision checks. Repeat platform-specific checks on Linux before making portability claims.
