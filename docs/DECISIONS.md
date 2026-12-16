# Decision register

These are handoff positions. Record later changes with the evidence, trade-off and superseded decision.

| ID | Position | Status |
|---|---|---|
| D01 | Research is the default perspective. Terminal and Dev support the investigation. This supersedes the earlier terminal-first startup proposal. | Product direction |
| D02 | Windows and Linux, local-first operation, GUI and a compatible terminal experience. | Product direction |
| D03 | One research template first, optional submodules and folder-based projects. | Product direction |
| D04 | Agent-independent identity, traceable evidence, no silent adoption across projects. | Product direction |
| D05 | Rust, egui trial, SQLite first, Ratatui candidate for TUI. | Rust and egui settled by D19 and the iteration-2 window (CI on Windows and Linux; Linux window run under Xvfb in iteration 3). SQLite: not needed yet, git is the store (D13). Ratatui: still a candidate, no terminal UI planned before M3. |
| D06 | One application process initially, optional session host and scoped MCP later. | One process is what is built (window plus worker thread, C2). Reconnect tests belong to the session host, which does not exist yet; the control channel (CONTROL-CHANNEL.md) is the local agent interface for now. |
| D07 | Trusted built-ins first, versioned extension interfaces after real consumers. | Recommendation |
| D08 | PULSE, LINKZ and LAMB may evolve independently. Preserve a bridge to each. | Product direction |
| D09 | Working name PULSE. No brand clearance, public license, distribution or release decision. | Open |
| D10 | Topic, repository and ownership of the next concurrent research project. | Open, intentionally unassigned |
| D11 | Stable data interchange, clock semantics, backups, large artifact policy and highest supported dataset size. | Validate with fixtures and failure cases |
| D12 | Provider versions, supported questions, authority, user consent, budget and retry rules. | Validate per adapter |
| D13 | Git is the source of truth for research records. PULSE reads objects at a commit and never needs a checkout. SQLite or files are a rebuildable cache plus PULSE's own state: cursors, selections, frozen task targets. | Accepted by the owner 2026-12-15. Refines D05 and D11. See [the real-repository plan](PLAN-REAL-REPOS.md). |
| D14 | A revision of a record is its content at a commit. A published revision is its content at a release tag. Edits before a record's first tag are draft history. Edits after it are post-release changes and are flagged. | Accepted 2026-12-15. Check against RA04. |
| D15 | The importer keeps unknown front-matter fields and records the format variant. It does not reject a repository for project-specific fields. | Accepted 2026-12-15. |
| D16 | Git access goes through one narrow interface. First adapter: the `git` CLI. gitoxide is evaluated later against the same tests. | Accepted 2026-12-15. |
| D17 | Real-repository tests use CC0 git bundles at pinned commits under `fixtures/real/` and expected answers computed by an independent Python oracle. | Accepted 2026-12-15. The bundles contain the original commit author metadata. |
| D18 | LAMB is an optional submodule at `related/LAMB`, pinned to a commit, with `update = none`. PULSE builds, tests and runs in CI without it. It is developed in parallel and on equal footing; a later pin update is a deliberate commit. LINKZ stays a separate repository, not a submodule. | Accepted by the owner 2026-12-15. Refines D08. |
| D19 | GUI stack for M2: eframe/egui 0.38, egui_dock 0.23 for dockable tabs, egui_kittest 0.38 for headless interaction tests. Snapshot images are an opt-in feature, not a CI gate. | Accepted 2026-12-15 under the owner's go-ahead for iteration 2 (docs/PLAN-IT2.md). Revisit if the spike fails. |
| D20 | Cargo workspace: the root package `pulse` stays the core and has no GUI dependency; the window is the member crate `ui/` (`pulse-ui`). `cargo test` at the root runs only the core. | Accepted 2026-12-15 (iteration 2). |
| D21 | The window draws only `pulse::view` and changes state only through `pulse::command::apply`. It never calls git. Absent records are explicit and never filled from another revision. | Accepted 2026-12-15 (iteration 2). |
| D22 | PhotoCraft (storytold/photocraft, MIT OR Apache-2.0) is inspiration for patterns only: thin UI over an engine, one command registry, layout as saved data, interaction tests. No dependency on its egui fork, no ArtCraft name or assets. Copied code would keep its licence header and get an attribution row. | Accepted 2026-12-15 (iteration 2). No code copied so far. |
| D23 | One repository per window in M2. A workspace switcher comes after the single-repository window is verified. | Accepted 2026-12-15 (iteration 2, recommended default of PLAN-IT2 section 10). |

## Risks that can block release

An incorrect agent status, silent context substitution, repeated action, leak across scopes, hidden contradicting evidence or incomplete recovery blocks the relevant operation. Fail explicitly and preserve evidence. Excessive complexity, redundant features, UI density and energy cost require measured comparison with the user's current workflow. Avoid treating the review ratings as acceptance tests.

## Decisions taken in reviews

Collected in iteration 3 (2026-12-15) from the status sections of the reviews, so each one lives in this register too. The review file keeps the evidence.

| ID | Position | Source | Status |
|---|---|---|---|
| D24 | The first tag of a record is the first tag in history order: tags are ordered by the commit time of the tagged commit, not by when the tag was created. A tag added later to an old commit can move a record's edits from "post-release" to "draft". | REVIEW-IT1 R3, REVIEW-IT2 N2, N14 | Accepted; a creation-order rule would be a format change. |
| D25 | A cursor belongs to a history, not to a checkout: clones that share a root commit share a cursor. A rewritten root is a rewritten history: `reopen` answers `unavailable` with "commit not found; history may have been rewritten" or "this selection belongs to a different repository", and never guesses. | REVIEW-IT2 N4, N5, N6 | Accepted; a per-checkout cursor needs a checkout identity (open question for the owner). |
| D26 | A state file of the wrong shape, `{}` included, is refused as damage; only an absent file is the first run. | REVIEW-IT2 N9 | Accepted. |
| D27 | The edit class `post-release` means "after the first tag in history order", not "released". Renaming it is a format change and waits for the next format version. | REVIEW-IT2 N11 | Deferred (follow-up of D14). |
| D28 | `since` summarises a window; `pulse edits` is the authority for single edits and re-use. One class per claim per window; `across first tag` means the window contains the first tag. | REVIEW-IT4 N1 to N4 | Accepted. |
| D29 | Hand-made or hostile workspaces: a bare directory used as `.git` and an empty or dangling `.git` in the workspace oracle are recorded risks, not handled cases, until folders come from user choice. A gitfile pointing at the enclosing repository and `.gitmodules` paths with `:` are handled since iteration 3 (tests `it4_n7_...`, `it4_n9_...`). | REVIEW-IT4 N7 to N9, REVIEW-IT3 S11 | Accepted for the CLI; revisit for the workspace switcher (after D23). Amended in iteration 3 after the fact check in REVIEW-CLOSE2. |
| D30 | A `Git` value keeps one reader process and one cache for its lifetime: drop it before deleting the repository; a long-running process that must see `git replace` or pruning opens a new one. | REVIEW-IT3 S8, S9 | Accepted. |
| D31 | Problems carry the file in `path`; messages do not repeat it. | REVIEW-IT5 R2 | Accepted. |
| D32 | The window shell owns the state file and may call `pulse::state` and `Git::short`; panels stay under D21. | REVIEW-UI2 W11 | Accepted. |
| D33 | The window resolves HEAD once per session and shows that commit until F5 reads HEAD again. | REVIEW-UI1 U6 | Accepted (key F5 in the walkthrough). |
| D34 | Control channel: `busy` after the 5-second wait may still be applied on the next frame; a client reads `state` before a retry. A `busy` for a connection over the limit is not applied: its input is drained for at most 200 ms and never passed to the window. This supersedes decision (a) of REVIEW-UI3 ("busy means not applied, cancelled"), which the code never implemented. | REVIEW-UI3 K3 | Accepted 2026-12-15; a request deadline that cancels is an option for later. |
| D35 | A token file outside the per-user default folder is allowed with a warning at start; PULSE does not inspect folder permissions. | REVIEW-UI3 K5 | Accepted. |
| D36 | Accessibility: kittest's check stays on for every PULSE widget (`ui/tests/a11y.rs`) and off only where egui_dock draws. egui_dock 0.23.0 (the latest release, checked 2026-12-15) gives its panel separators `WidgetInfo::new(Role::Splitter)` with no label (`separator.rs`, `allocate_rect` with an automatic id), so PULSE cannot name them without depending on egui_dock's internals. Upstream fix, ready to file if the owner agrees: "Give the separator a label, for example `WidgetInfo::labeled(Role::Splitter, true, \"Resize panels\")`, or let `Style` set it." | Accepted (iteration 3); filing upstream needs the owner's agreement, since it is a public post. |
| D37 | The window's UI thread may run git only for an explicit, single action: opening a repository (at start, from the Open dialog, or by F5 after a failed open), resolving a typed revision (`SetRevision`, one `git rev-parse`, about 25 ms in the trace), F5 (`Session::refresh`) and Capture. Loading views, queues, revisions and the HEAD-moved check run on the worker. | Accepted (iteration 3, from the frame-time trace in `ui/tests/async_view.rs`). Moving `SetRevision` to the worker would make the control channel's `command` answer asynchronous; reopen if a slow disk makes these calls visible. |
| D38 | A client that holds the token is trusted as the user: it may keep a connection for up to 200 requests at 30 s each, and eight such clients fill every slot. The limits stop accidents and unauthenticated peers, not the user's own agents. | Accepted (REVIEW-CLOSE1 CL1-2). |
| D39 | An identifier `X-0000` in a declared field or in prose is one that is not glued to a letter or digit before it, nor to a digit after it: `relations::bounded_ids` (src/relations.rs:104-117), used for declared fields (src/relations.rs:70) and for prose (src/relations.rs:101, 138). `C-00121` cites nothing; `C-0012a` cites `C-0012`. The RA09 oracle's declared-field regex (`ID_IN_TEXT` in tools/oracle_real.py) applies the same rule, written independently, since IT2-N8-ORACLE was closed; before, it rejected a letter after the identifier (`C-0012a`), a case no pinned fixture contains. | REVIEW-IT2 N8 (test `f15_f16_identifier_boundaries_and_link_titles`, tests/review.rs:430) | Recorded from the code at 48dd6b8, the one rule the lead chose (REVIEW-IT2 line 197). Open: the oracle must use the same rule (OPEN-ITEMS row IT2-N8-ORACLE). |
