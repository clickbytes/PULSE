# Research inbox

**Status: current** · checked against the code 2026-12-27

The inbox is one read-only list of what waits in a local verification database for the open solution: checks, handoffs and editorial links. It shows where each item stands and leads to the place where the work is done.

## Open it

1. Open a solution. In the top bar choose **More → Checks**.
2. Enter the path in **Local SQLite file** and press **Load research inbox**. The button is absent in a historical snapshot.
3. Later, **More → Inbox** returns to the loaded list. **Reload inbox** reads the database again, for example to see what another person changed.

The command line reads the same list: [INBOX-CLI](INBOX-CLI.md).

## What the list shows

The list covers the study or group you are in. **Whole solution inbox** widens it to the solution. Rows are grouped by study; **Study unavailable** holds rows whose study cannot be resolved. **All statuses** and the four status names filter the list. Long sections are paged.

| Status | Row | Meaning |
|---|---|---|
| **Decisions** | **Review finding** | A proposed finding waits for accept or dismiss. |
| | **Review handoff proposal** | A proposed handoff waits for approval. |
| | **Review handoff delivery** | An approved handoff waits for delivery. |
| | **Respond to handoff** | A delivered handoff waits for the recipient. |
| **Pending work** | **Queued check** | The frozen check has not been run. |
| | **Observation available** | No finding has been proposed yet. |
| **Blocked** | **Observation unavailable** | The sample had no value. |
| | one of the three handoff rows | The handoff cannot proceed; the row gives the reason. |
| **Recorded context** | **Accepted finding**, **Dismissed finding** | The check has been assessed. |
| | **Handoff response recorded**, **Handoff withdrawn** | The handoff is closed. |
| | **Recorded challenge**, **Recorded support**, **Recorded inconclusive link**, **Recorded outside scope** | An active editorial link from a finding to a claim. |

A check shows one row, for its latest attempt. A delivered handoff belongs to the recipient's study, an undelivered one to the sender's. A row can also say **Original inputs unavailable** or **Inputs differ from the frozen source**: the record stays, but the open sources no longer match it.

## Open a row

Selecting a row shows its record. **Back to inbox** returns.

- **Open in checks** reads the database again and opens the record where you can act on it. If the row has changed in the meantime, reload the inbox first.
- **Open inbox sample** goes to the exact sample. **Exact source unavailable in this view** means there is no match.
- **Use sample in claim draft**, on an accepted finding with matching inputs, attaches the sample to a [claim draft](CLAIM-DRAFTS.md). You write the claim and its scope.
- **Compare claim wording**, **Inspect retained inputs** and **Choose archive** read an archived snapshot: [RETAINED-EVIDENCE](RETAINED-EVIDENCE.md), [CLAIM-COMPARISON](CLAIM-COMPARISON.md).

A database made before stores had an identity can be read here, but not acted on until you run `pulse verify migrate`.

**Review challenges** above the list compares the challenges with your review point. **Set review point**, then **Confirm review point**, moves it. A document or sample with links in the loaded inbox offers **Inbox links for claim** and **Inbox links for sample**.

## What is stored

The records are in the SQLite file you name. The inbox reads it and writes nothing to it. The window does not save the database path. A review point is saved in the window's state file: the store identity, the solution, the sequence number and a digest of the events up to it.

## What it does not do

It creates no task, review or transfer. It does not refresh by itself. It does not list imported journal challenges or file changes since a visit. A recorded row does not count as a pending decision.

## The first design (2026-12-18)

The text below is a record of the proposal as written then and is not updated; where it differs from the guide above, the guide describes the program.

The solution overview should answer “What needs my decision?” for the mounted studies. Start with one read-only list on the Research board. Each row says what happened, whether a choice is pending, which exact record establishes it and where to inspect it. Checks, Handoffs, Editorial decisions and Review overlays remain the places that perform work. The inbox opens those surfaces without creating tasks, reviews or transfers. [Product](PRODUCT.md) · [Workspace UX](UX.md) · [Research gap 4](RESEARCH-GAPS.md)

### First slice

Group rows by the mounted research study. Use the existing node scope for study, group and whole-solution views. The receiver of a delivered handoff owns the response row, and its sender remains part of its provenance. Use an explicit **Study unavailable** group on the solution overview when exact scope is verified but the study cannot be resolved. Keep these records out of arbitrary study counts. A historical receipt can still show captured changes and an explicitly loaded journal cut. Local writes stay out of the historical inbox.

Show current local work after the operator explicitly loads a verification database. Use the existing path guard and a read-only SQLite connection. Keep the entered path and read results in the current solution session. Expire the results when the entered path, active solution or protected source mapping changes. Where the database is unavailable, indicate whether it is unloaded, missing, unreadable or has invalid records. The empty inbox can only say “No pending decisions” after a successful scoped read. Imported evidence participates after an explicit journal load, through the selected and visibly labeled cut. Neither read migrates the database, writes outbox messages, or restores a private path on restart.

Use **Action available**, **Blocked or uncertain**, and **Recorded context** within each study. A pending action opens the exact record in its owning surface. A blocked row retains the exact pin and explains the failed prerequisite. Context shows established facts such as a challenge, completed response or withdrawn link. Only rows with an actual pending decision contribute to the pending-decision count. Show status text, paged lists and keyboard focus at wide and narrow widths. A material change in source state clears pending previews; the owning operation still rechecks its gates when invoked.

### Row rules

| Source | Current row | Exact destination and qualification |
|---|---|---|
| Verification attempt queued | **Run frozen check**, pending work | Open the existing task with its latest attempt and frozen target. Count pending execution separately from pending editorial decisions. |
| Observation recorded, no finding proposed | **Review observation**, pending work when the observation is available | Open the exact recorded attempt and sample. The potential next operation is Propose. An unavailable observation instead explains the missing input. |
| Proposed finding without assessment | **Review finding**, one pending decision | Open the task at its exact attempt and finding. The existing form requires an actor and reason. Accept and Dismiss are alternatives on one card. |
| Assessed verification attempt | Recorded acceptance or dismissal in context/history | Keep prior accepted ancestors navigable after retry. An accepted observation leaves the claim unchanged. Offer its recorded editorial role when an explicit link exists. An unlinked acceptance creates no editorial requirement. |
| Handoff proposed or approved and undelivered | One **Review proposal** or **Review delivery** row in the sender study | Use exact proposal and approval ID when present. Check policy generation, route, recipient revision and latest accepted source as required by the existing operation. Approval and delivery stay separate. A failed gate explains the block and leaves an audit route. |
| Delivered, unwithdrawn handoff with no response | **Respond to handoff**, one pending decision in the recipient study | Require the current exact recipient endpoint, intact historical source and valid route. A later retry leaves the historical source usable for response. A policy change can block approval/delivery while allowing a response to an already delivered record. Apply the existing access rules. |
| Handoff responded or withdrawn | Recorded response or withdrawal | Current outcome replaces the previous pending card. A request for verification is a recorded preference. Only an explicit Queue action creates a new task. |
| Active editorial role of Challenges | **Recorded challenge**, in the claim’s study | Show the qualified claim, exact accepted observation, method and sampled coverage, editor, reason, active link head and cut. The role supplies context without prescribing a reply, claim-state change or check. Correction updates the same chain’s active head. Withdrawal removes the active challenge and preserves historical context. |
| Active imported challenge through an explicitly loaded journal cut | **Imported challenge**, in the exact claim’s study | Keep the event, basis endpoints, author/reviewer, role and selected journal cut. Label historical cuts. Later events remain in the journal overlay. An unavailable basis or claim gets a recorded-only row with the precise limit. |
| Captured change or unavailable input | **Inspect change** or **Inputs unavailable**, with the recorded reason | Surface captured revision and path/binding/availability reasons. Exact sample navigation requires a matching mounted target. Offer recorded-only inspection otherwise. A valid frozen check can still execute from persisted inputs when its sample cannot be reopened in the current workspace. State that distinction. |

Threshold exceedance is an observation property. Its signed value, unit, threshold policy, view and coverage belong in the detail. The editor supplies the role. A challenge addresses the pinned revision and its stated domain, even if a current claim reuses its alias. [Local verification](LOCAL-VERIFICATION.md) · [Editorial design](EDITORIAL-DESIGN.md) · [Review time](REVIEW-TIME.md)

### Identity, precedence and deduplication

Build rows once per loaded source snapshot. Derive latest verification status and active editorial heads with existing reducers. Keep an immutable row key apart from its current status and exact destination. IDs from different sources remain distinct even when displayed text, aliases or values match.

| Source | One card per | Exact provenance and revision checks |
|---|---|---|
| Local verification | Store, solution scope and task ID, with one current attempt card | Attempt, optional finding/assessment IDs, frozen digest and accepted-record hash where available. Prior attempts are linked history. Resolve study from the exact declared experiment or stable document key and pinned source. |
| Local handoff | Store, solution scope and handoff ID | Current phase, route, policy generation, exact sender/recipient endpoint, original task and attempt, assessment and input hash, payload and phase-specific IDs. A forwarded handoff has its own ID and a parent link. Sender and receiver references may point to the same card with one owning scope. |
| Local editorial | Store, solution scope and original Link ID | Active head and sequence, accepted-record hash, exact claim pin, recorded role and source. Correct replaces the active head. A re-link after withdrawal is a distinct chain. |
| Imported journal | Loaded journal snapshot digest and chain root event ID | Active event ID, event sequence, explicit cut and exact claim/basis endpoints. A different digest is a different snapshot unless its continuity is independently verified. |
| Visit change | Confirmed receipt digest, mounted receipt session, study ID and existing impact reason key | Captured repository, revision and file stamps or binding/availability fact. One shared artifact may yield several study-specific reasons that reference a common source. |

Use the persistent store ID when present. Legacy read-only stores have no persistent ID. Give each legacy load an ephemeral identity and discard it on reset or reload. The file path is only a locator. Use exact store, scope, record and phase when restoring a selected destination. Disable navigation if the row has become stale. A challenge and its source check can cross-reference each other while the pending count remains one per actionable occurrence. Distinct actions on the same measurement stay independent. The same alias, series, sample value, route or actor implies no equivalence across sources. Keep journal and editorial cuts independent, with ordering local to each stream.

### Local API and follow-up

The first core slice reads tasks, exchange and the latest local editorial projection through `VerificationStore::inbox_snapshot(workspace)` under one SQLite read transaction. The mounted workspace establishes solution scope. A validation failure identifies the affected source. Legacy snapshots explicitly distinguish unsupported handoff or editorial history from those sources being present and empty.

`Inbox::project(workspace, &local_snapshot)` is pure. It exposes sliceable study groups, exact row keys and source pins, and counts for work, decisions, blocked and recorded rows. Source navigation availability remains separate from the record’s actionable status. `Inbox::record(&local_snapshot, &key)` indexes the selected record, checks the store and scope, and validates its recorded fingerprint. Use the snapshot from the same explicit read, including for legacy stores whose identity exists only in the viewing session. [Projection](../src/verification/inbox/project.rs) · [Snapshot read](../src/verification/inbox.rs) · [Projection tests](../tests/verification_inbox_project.rs)

The board can add captured differences and imported journal rows separately. Use `Navigate::DocumentSample` and `Navigate::Experiment` for exact sources and a record-focused desk for audit detail. An inbox destination performs no write. Back should restore the session’s inbox, filter and page. Existing raw queue documents and dashboard widgets keep their current behavior. This slice needs no public manifest option or notification persistence. [Board](../ui/src/solution/board.rs) · [Pins](../ui/src/solution/pins.rs)

### What “since visit” can mean

The confirmed visit currently stores an immutable receipt reference and digest. It establishes repository, file, binding and source-availability differences against that receipt. It stores no SQLite state or journal cut. Verification and handoff records expose no comparable recording sequence across phases. Editorial and journal sequences belong to different sources and neither cut is recorded in the existing visit. Show **Since confirmed visit** only on captured differences, and **Current local work** or the exact journal/editorial cut on the other sections. Confirmation leaves any pending item actionable. A recorded response can appear in context without a claim that it is recent.

A future opt-in extension could capture an editorial sequence only when confirmation includes the exact mounted store ID and scope. On a matching store it could show events after the confirmed sequence alongside current activity. It would need a validated head or prefix fingerprint to flag divergent backups sharing one ID. An imported journal needs its own validated prefix identity and cut. A digest over currently loaded work can show that the view differs, but supplies no event time or intervening activity. Leave that persistence out of the first slice. Keep DB paths, actor text, reasons and payloads out of preferences. Confirming a visit never accepts, suppresses or acknowledges an inbox item. [Visit implementation](../ui/src/solution/visits.rs) · [Review journal reducer](../src/solution/timeline.rs)

### Acceptance tests

1. Reopen two studies with a challenge, a reviewed observation, an unavailable source and one unanswered delivery. Show challenge and review in context, the unavailable input with an exact reason and one pending decision under the recipient. Snapshot comparison alone appears before loading local work.
2. Walk a check through queue, observation, proposed finding and acceptance, then retry. Verify one live task card, explicit decision count, and a route to the earlier accepted occurrence through its recorded relationship/history. Prove a signed threshold exceedance without an editorial link never appears as a challenge.
3. Exercise approval separate from delivery, disabled transfer generation, same recipient name at a different revision, ancestor withdrawal, a delivered response after source retry and a completed response. Assert displayed eligibility uses the owning commands’ gates.
4. Load two databases with reused command IDs, then change path while loading. Verify no draft, detail, cached decision count or late result from the prior DB crosses scope. Open a v1/v2 database read-only and show the available checks with editorial state explicitly unavailable. Verify no writes to the schema, tasks, events, policy, preferences or notifications.
5. Link a Challenge, correct its role and withdraw it across separate cuts. Verify exact source identity, a same-alias claim in another study and an independent imported journal cut. Stale revision and missing retained inputs disable the exact reopen action while preserving provenance.
6. Confirm a snapshot, refresh and restart. Without reopening the DB, show only proven captured changes. After explicit DB reload, reconstruct the same pending decisions. Test keyboard and Back on wide and narrow layouts, including a card beyond the first page. Count one decision per exact occurrence even when the evidence appears elsewhere on the board.

The first implementation should show an accurate count, an exact route back to the original evidence and a stable prior-visit comparison in this fixture. A later usability run can measure how many actions it takes to reach the next decision and whether the source cut or stale data is misread. The existing open items supply precedents for status consistency and explicit refresh. [Open items](OPEN-ITEMS.md)

### Start a claim from an accepted finding

Select a recorded check with an accepted finding whose source still matches the loaded workspace. **Use sample in claim draft** reads the store again and checks the exact row, status, store and source before attaching the sample. Leaving the detail cancels the destination. An existing attachment to another sample or a populated draft for another study stays intact. The action carries no editorial role, finding verdict or new wording. Export remains a separate reviewed action. [Draft workflow](CLAIM-DRAFTS.md) · [Window tests](../ui/src/solution/inbox/tests.rs)
