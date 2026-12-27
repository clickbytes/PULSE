# Exact editorial links from a research selection

**Status: current** · checked against the code 2026-12-27

From a displayed claim or selected sample, a researcher can inspect active editorial links already loaded in the local Inbox. The action returns exact editorial row keys. Each row still exposes its role, head, recording sequence and accepted finding in the existing detail. The action performs no database read or write, source reload, journal lookup, or automatic editorial action. An explicitly opened editorial desk keeps its existing revalidation behavior. [Inbox projection](../src/verification/inbox/project.rs) · [Local editorial ledger](EDITORIAL-DESIGN.md)

## Read model

`Inbox::editorial_for(&self, snapshot: &InboxSnapshot, workspace: &Workspace, selector: EditorialSelection<'_>) -> Result<Vec<InboxKey>>` works with the paired objects from one mount. Its input selector identifies either a scoped document key, exact experiment ID, or complete `FrozenSample`. Check the Inbox and snapshot store identity, lab and solution, and recorded editorial head. Reject an unknown selector explicitly. Reject a mismatched mount or a sample whose complete input cannot be reconstructed from the displayed workspace. Record the workspace session and manifest hash when projecting the Inbox so a separately loaded workspace with matching lab and solution still requires a fresh projection. Also compare unavailable repository keys, since recovery can change source availability for the very same receipt.

| Selection | Exact match |
| --- | --- |
| Document | The displayed scoped claim key and its captured repository path, source revision, hash and byte length. An identical basename or frontmatter alias in another study does not qualify. |
| Experiment | The declared experiment ID and study, bundle lab/project and claim alias/revision, and the captured contract repository, path, source revision, hash and byte length. Shared files and reused IDs under another scope remain separate. |
| Sample | The linked task's entire `FrozenSample` equals the requested frozen sample. Document sample IDs are scoped to their document and series. Experiment samples retain the exact bundle, view and sample identity. A linked accepted attempt is resolved from the record's finding reference, even if a later attempt for the same task exists. |

This initial filter returns active links with exact mounted inputs. A claim-only lookup additionally requires the linked observation inputs to remain exact, including its series or experiment sample. The general Inbox can still show recorded links whose source is missing or changed. A withdrawn link stays in editorial history. A corrected active link contributes its current exact row. A valid query with no matching active links returns an empty list. Missing editorial support in a legacy snapshot and invalid selectors have explicit errors. [Frozen verification inputs](../src/verification/experiment.rs) · [Editorial projection](../src/verification/editorial.rs)

On explicit selection, resolve the selector once and scan the ordered active links from the paired editorial projection. Compare claim identity directly, consult the existing exact row and record index, and find a candidate's task by its indexed Check key. Avoid reprojecting the Inbox, recalculating samples per link, following mentions, or scanning task attempt history. The ledger snapshot already verifies the accepted attempt and its assessment. Keep recording sequence order and retain all distinct matching link IDs, including multiple roles. Claim-only and sample-only lookup both preserve the existing record detail and provenance. [Editorial storage](../src/verification/editorial/store.rs)

## Acceptance

- Load two studies with equal-looking aliases and two experiment bundles with overlapping sample IDs. Only the exact scoped claim matches. Compare different views of the same experiment sample and keep the frozen view identity distinct.
- Accept two different samples on one claim. A claim query returns both matching active links with their exact keys, roles and sequences. An exact-sample query returns only the link for its frozen input. Adding a later attempt does not erase the active link to the earlier accepted occurrence.
- Correct one link, withdraw another, and reload the Inbox. The query returns the corrected head in sequence order and omits the withdrawn link. Change input bytes and reload the workspace and Inbox. The general Inbox retains the older recorded link and marks it changed or unavailable. The exact filter omits it.
- Supply another store, an updated same-store editorial projection, a separately mounted workspace, unknown keys, and a sample from the wrong revision. Each mismatch is explicit. Legacy editorial support unavailable remains distinct from a successful empty result.
- Verify that filtering a mounted result leaves the SQLite bytes unchanged and does not consult the configured database path. Switching workspaces or database paths drops the UI's previous filtered selection.

## Window checks

[Integration tests](../ui/src/solution/inbox/tests.rs) temporarily move the closed disposable database after loading the Inbox. The window still reaches the captured claim, sample and exact decision, with no new database at the old location. Switching SEED from fine to coarse hides the S013 action and keeps the claim action. A SYNAPSE selection with the same S013 text has zero links. [Widget tests](../ui/src/solution/inbox/context_view.rs) check 42 rows over two pages, a different recording cut and narrow Polish actions.
