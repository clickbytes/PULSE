# Startup review across local solutions

**Status: current** · checked against the code 2026-12-27

Startup review checks the files of the solutions you chose and says which changed since your last confirmed visit, before you open any of them.

## Add a solution

1. Open the solution from its manifest file, with all its sources available.
2. Choose **More → Setup**. In the **Startup review** card press **Check this solution at startup**.
3. Read the manifest hash and the folders shown, then press **Include in startup review**. **Cancel registration** leaves the list as it was.

To set the point of comparison, open the **History** card in **Setup**, give a **Snapshot file**, tick **Confirm visit on save** and press **Save new snapshot**. Until then the entry says **First visit**.

## Open the list

The list opens when the window starts with no solution or repository to open and at least one entry. Otherwise choose **More → Startup review**. **Recheck sources** runs the check again. **Return** closes the list.

## What an entry says

Entries are grouped by lab. Each shows the manifest path, the **Confirmed snapshot** if there is one, and one of these:

| Entry | Meaning |
|---|---|
| **First visit** | No confirmed visit yet. |
| **Inventory unchanged** | The file lists match the confirmed visit. |
| **Inventory changed** | Files, revisions or the manifest bindings differ. |
| **Some inputs unavailable** | Part of the sources could not be read, or reading them raised warnings. |
| **Sources unavailable** | The sources could not be read. |
| **Unavailable** with a reason | The check could not run, for example after the manifest changed or the confirmed snapshot was lost. |
| **Not checked** | No result yet. |

**Studies to inspect** and **Changed files** count the differences. **Source revisions** shows each source **At visit** and **At check**. **Inventory warnings** lists problems met while reading.

For the entry you have open and whose inbox you have loaded, the row also shows **Loaded inbox** with its counts of decisions, work and blocked items, and **Loaded challenges** since your review point. Otherwise it says **Local work not loaded**.

The buttons on an entry are **Open solution**, **Open confirmed snapshot**, **Show inbox**, **Show challenge review** and **Stop checking** (then **Confirm removal** or **Cancel**). Stopping removes the entry only, not your files.

## What is stored

The window's state file keeps, for each entry, the manifest path, the lab and solution, the manifest hash, the source folders approved at registration, and the path and digest of the confirmed snapshot. It keeps no database path and no check result.

## What it does not do

The check reads file lists only. It does not build documents or graphs, open a database, or confirm a visit. A changed manifest or a redirected folder is reported, not followed. For a Git source it needs a plain `.git` folder at the approved root; open a linked worktree normally instead.

## The first design (2026-12-18)

The text below is a record of the proposal as written then and is not updated; where it differs from the guide above, the guide describes the program.

The Product target is a Research start that shows changes since the last confirmed visit, plus pending work and unavailable inputs. The existing solution board can show a verified source comparison once a workspace is open. An across-solution startup view needs its own explicit list of known locations and provenance for each result. Start with captured source changes and link to the current workspace for local work. [Product](PRODUCT.md) · [UX](UX.md) · [I4](RESEARCH-ITERATION.md)

### What happens today

| Path | Observed behavior in source |
|---|---|
| Window startup | `PulseApp::with_state` restores solution preferences from `layout.solutions`. It opens a solution if the chosen launch path is recognized as a JSON manifest. Opening a solution does not set the classic saved repository to that manifest. With no open session, `draw` shows the classic start card. The start card can enter Research Solution, and that setup view has links to recent solution manifests. Preferences alone neither launch a solution nor check across them. [Window startup](../ui/src/lib.rs) · [Start card](../ui/src/panels.rs) · [Solution setup](../ui/src/solution/controls.rs) |
| Confirm a visit | `history_form` offers **Confirm visit on save** for a complete live view without projection problems. The worker saves a receipt, then `Visit::from_snapshot` verifies session, manifest hash, full versions and no missing repositories. The resulting visit stores an absolute receipt locator and a digest over the parsed receipt. Polling installs it under the lab/solution key. Opening, refresh and manual comparison leave the visit unchanged. [History controls](../ui/src/solution/controls.rs) · [Visit binding](../ui/src/solution/visits.rs) · [Outcome handling](../ui/src/solution/mod.rs) |
| Open or refresh a live solution | `read_workspace` uses that solution’s recorded visit and compares on a worker. It distinguishes a modified/unavailable confirmed receipt from an unconfirmed work session. In the latter, it can compare to the previously displayed compatible workspace. Historical views bypass confirmed-visit comparison. F5 authorizes source mapping against exact manifest bytes. An edited manifest can only use a mapping already saved under its own exact manifest hash. [Workspace read and reload](../ui/src/solution/mod.rs) · [Reload regression](../ui/src/solution/reload_tests.rs) · [Visit regression](../ui/src/solution/visits/tests.rs) |
| Dashboard and local work | The Changes card shows source revisions, path differences, binding and availability reasons for the mounted solution. Dashboard Queue and Timeline group imported documents. Current verification, handoffs and editorial links come from a separately loaded local inbox snapshot. The receipt contains neither a DB cursor nor a journal cut. [Dashboard](../ui/src/solution/board/dashboard.rs) · [Change attribution](../src/solution/snapshot.rs) · [Inbox contract](RESEARCH-INBOX.md) |

The visit test already restores preferences, changes an input, refreshes twice and sees the same affected study. Replacing the baseline reports it unavailable. Impact tests already verify disjoint roots, role-only changes, path prefix boundaries and repository availability. They establish the per-solution comparison, while the startup user path and its authorization remain open. [Visit test](../ui/src/solution/visits/tests.rs) · [Impact tests](../tests/solution_impact.rs)

### Risks to address at the start screen

1. **Permission expansion.** Recent paths are convenience locators. A shared solution ID, a path discovered in classic Projects, or a cached map under another manifest gives no permission to scan a new path. Mapping files can change between runs. A directory can be moved or a symlink can retarget. Confirming a source receipt also gives no permission to reopen a verification database.
2. **Ambiguous baseline.** The current visit key is lab/solution; it contains no live manifest locator or exact mapping association. Two manifest files can legitimately use the same IDs. Launching against one cannot automatically pick the baseline of the other. Existing visits and recents need explicit association rather than an inferred join.
3. **Availability presented as edits.** When a repository becomes unavailable, `Changes::files` can list all paths from the old inventory. The availability reason already represents the source transition. Counting those paths as deletions would misrepresent an unavailable mapping, inaccessible root or interrupted read. A repository revision can also advance with identical captured file stamps. Keep revision, file and availability summaries distinct.
4. **Startup workload and staleness.** The current load path constructs a whole workspace, including document previews, relationships and sample projections. Folder loading reads and checks inventories twice. Existing impact measurements show that expanding reasons creates material work even after path-range optimization. Opening many complete workspaces at launch would spend memory and CPU without improving the summary. A check may finish after a row, approval or baseline has changed. [Folder reader](../src/solution/source.rs) · [Impact scale](IMPACT-SCALE.md)

### Proposed first slice

**Register an explicit startup review location.** On a file-backed live solution, offer **Check this solution at startup** as a separate user choice. Present the opened manifest, its verified lab/solution and the mapping already allowed for those exact manifest bytes. A confirmed live visit supplies the baseline for this exact registration. A registration without a visit can be shown as **First visit**, with no delta count. Old visits remain usable from the existing board. To add one to startup, the user opens the intended live solution and confirms the association with its baseline. Memory-only solutions and historical pins have no live startup watch target.

Use the approved canonical manifest locator plus the lab and solution IDs as the local entry key. Retain the approved manifest hash, the exact approved mapping identity and the visit reference with its digest. Resolve mapping IDs through the existing per-manifest map. Record enough resolution information to verify that the directories still denote the originally approved roots; a digest of unresolved mapping strings alone cannot detect retargeted aliases. Store these settings under the existing local solution preferences. Names and aliases serve as labels. Entries sharing the same display name, lab or solution ID still have distinct locators and baselines. Removing an entry deletes only its preference.

**Show a compact Research review area at startup.** Use the no-workspace start screen and a reachable Research entry for subsequent visits. Explicit launch arguments and the existing classic start/open path keep their current role. Group opted-in entries under lab names and show the last confirmed revision, status, and a count of affected studies when established. Start with **Not checked** and a refresh action. Automatic checks at launch run only for entries approved for that purpose. Keep legacy recent links passive. A single background worker can check one entry at a time and publish summary rows incrementally. Cancel or ignore a result when its row generation, baseline or mapping approval no longer matches. Neither a check nor a row selection changes the confirmed visit.

**Verify before reading sources.** Revalidate the baseline receipt digest against the registered visit. Check that the manifest locator still resolves to its approved file, then open that canonical path and validate a bounded manifest. Verify the lab/solution and manifest hash before attaching sources. A changed manifest is visible as **Manifest changed · review mapping** without opening source paths. Existing same-manifest approval lets the worker use only the captured mapping and roots. If the mapping is missing, edited, points elsewhere or has an unrecognized provider, stop at **Mapping needs review**. Read no new paths supplied by the manifest or a mapping file. Keep normal folder link safety and Git’s existing local-only reads. For a worktree or provider with an administrative path outside the approved roots, use **Open to check** until its resolved storage is explicitly authorized. [Git process settings](../src/git.rs) · [Solution source reader](../src/solution/source.rs)

**Separate known deltas from unknown coverage.** Reuse the comparison over validated prior/current inventories and binding scopes. Factor the inventory comparison away from full Workspace projection so the worker can acquire file stamps and revisions without loading record previews, plots or graphs. Return state across both sides for each source, and report path edits only where both inventories are complete. A verified change to manifest bindings can be shown alongside an unknown source result. Use **Changes found**, **No changes in captured inputs**, **Partial comparison**, **Source unavailable**, **Baseline moved or changed**, **Manifest or mapping needs review**, **First visit** and **Not checked** with a short reason. Use **No changes** only after a successful complete comparison. An unavailable source and reasons already proven on other sources can coexist. Order stable row keys deterministically and page the detail list.

The worker interface can take one approved entry and return a source report keyed by that entry and its generation. For each repository the report carries a verified current version or an explicit unavailable reason, plus the prior version identity used for attribution. The renderer consumes this immutable result and never consults the filesystem. Preserve existing alias checks at read time. Simultaneous path mutation remains a separate validation case, especially for Git administrative paths and mapped directory aliases.

Open the exact authorized live locator from a row through the normal solution opening path. Revalidate it on entry and route to the selected study or change when it still exists. Keep an unavailable marker for a removed study and an explicit historical route to the confirmed receipt. Back restores the startup list and its last check results. To advance a baseline, the operator confirms the displayed complete live revision through the existing snapshot action or its shared equivalent. Store the new visit for that entry only after a verified save. A scan that sees a newer revision during review never confirms it implicitly.

**Current inbox counts are optional, local and manual.** Once the operator opens one exact solution, reuse the existing explicit read-only Inbox load. The startup row may show a session-only count tagged with that entry, its checked workspace/store scope and the load status. Clear or mark it stale when the source workspace or store context changes. It may show pending decisions and other work separately. After restart or without a successful load, show **Local work not loaded**. Neither check nor startup tracking records a database path. Do not combine source deltas and inbox counts as “new since visit.” No chronological claim about a challenge, handoff or provider session follows from the receipt. [Explicit inbox read](../ui/src/solution/inbox.rs) · [Inbox limits](RESEARCH-INBOX.md)

### Acceptance tests

1. Start a fresh persistent window with two explicitly registered solutions and a third recent-only manifest. Mutate one registered input. Verify one changed study, one complete unchanged solution and zero source opens for the recent-only entry. Opening a classic repository directly retains its normal behavior.
2. Give two live locators the same lab/solution/study IDs. Confirm separate receipts. Assert independent row identity, baseline, mapping and route. Restart, remove one registration and verify the corresponding manifest and receipt remain on disk. A legacy visit with no locator association prompts for explicit registration.
3. Replace an approved manifest with the same IDs and a changed binding. Replace the associated map with an unapproved path, and exercise a retargeted alias. Instrument the source reader to prove no new source opens, including when a mapping used by another solution is available.
4. Remove or replace a confirmed receipt, switch a source to unavailable, and add an actual deletion in another available source. Assert unavailable/partial states, exact captured deletion, and no fabricated removed-file count for the inaccessible source. A legitimate folder rename across approval stays unavailable pending explicit relink.
5. Start a check, supersede the registration or confirm a newer loaded revision, then release the older worker. The stale result must not alter the row or active workspace. Failed snapshot saves leave the prior confirmation in force. Repeated startup checks and open/Back each preserve the original baseline.
6. Explicitly load local work for one row, show a pending-decision count only on that scoped row, restart and verify Not loaded plus no DB path or private payload in preferences. Test keyboard focus at narrow/wide sizes and later pages. Verify visibly different first-visit, unavailable, partial and genuinely unchanged states.

D01 and D02 set the research-first local direction. D10 still governs the choice of a representative corpus, D11 the supported inventory scale and backup policy, and D12 any future provider/session signals. The first implementation needs no provider, shared clock, notifications or new storage service. [Decision register](DECISIONS.md) · [Acceptance matrix](ACCEPTANCE.md)

### Core integration

`Registration::approve(path, workspace, baseline)` validates a complete displayed workspace against an independently loaded inventory. It records the absolute original locator, its canonical target, the exact approved mapping and canonical source roots. The manifest hash is checked before source inventory work. The same manifest bytes found at a different approved file can have different mappings and a different baseline. Use `locator()` for a pure lookup in UI state and `matches(path, workspace)` in a worker to tie a displayed file origin to a registration before calling `with_baseline`. The workspace alone has no live-origin locator. The initial or replacement baseline must match the displayed session, manifest and versions. Its digest covers the exact saved receipt bytes.

`check()` reads inventories without projecting research records. It exposes the before/after revision identifiers, any unknown sources and the subset of file changes proved by both inventories. A changed or missing approval manifest and a changed or missing baseline produce errors. A missing or redirected mapped root is removed from the candidate mapping before any inventory call. `open()` independently rechecks manifest and map before full projection. The confirmed baseline does not gate opening current sources, so a missing baseline can still be recovered by revisiting the live workspace. `open_baseline()` instead verifies and replays the approved historical receipt. Retained bytes can survive a missing live root. `compare(workspace)` reads and validates the baseline and compares against the provided captured view without opening its live source files.

Automatic Git checks use self-contained local administrative storage under the approved root. Linked worktrees, bare layouts, external alternates, redirected Git administrative paths and environment storage overrides require a normal explicit open. These checks complement the repository reader’s local Git controls. They do not form a concurrent filesystem sandbox. [Startup registration](../src/solution/startup.rs) · [Scope tests](../tests/solution_startup.rs)
