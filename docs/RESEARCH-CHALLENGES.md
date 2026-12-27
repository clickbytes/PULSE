# Explain a recorded challenge

**Status: plan** · done: the review point, the challenge comparison in window and CLI, claim wording and direct citations; left: a recorded link between claim revisions, and a journal endpoint for experiment claims

The current inbox can open an explicit challenge and show its pinned claim
statement, exact verification attempt, observation, and editorial rationale.
A saved review point distinguishes activity recorded since the researcher’s
last explicit review. The window cannot establish an earlier claim scope or downstream
impact from the local link alone. The product asks for all three in the
launch workflow. [Product](PRODUCT.md) · [Research UX](UX.md) · [Domain](DOMAIN.md)

## What the researcher can establish today

| Workflow | Available evidence | Limit |
|---|---|---|
| Local verification and editorial | A frozen document sample or experiment row with immutable input hashes, observation, accepted attempt, and an explicit Supports, Challenges, Inconclusive or Outside scope link. Link, Correct and Withdraw retain their local recording sequence and reason. | Acceptance and threshold exceedance alone do not set a role. Correction changes the link interpretation and does not rewrite a claim or produce a new observation. The link pins one target revision and contains no predecessor claim or dependency assessment. [Frozen experiment](../src/verification/experiment.rs) · [Editorial model](../src/verification/editorial.rs) · [Ledger history](../src/verification/editorial/store.rs) |
| Inbox and startup | A mounted, validated local snapshot can show an active challenge as recorded context. Opening the row verifies its root, head, acceptance and source. The detail shows the captured wording, input summary, editor and reason, with exact sample navigation only when inputs match. Startup can show captured file deltas without opening a store. | The default inbox materializes active editorial heads. The challenge comparison also retains withdrawals and transient challenges. Startup cannot show new editorial activity before the store is explicitly loaded. Neither inventory change nor a claim alias is a proxy for a new challenge. [Inbox projection](../src/verification/inbox/project.rs) · [Inbox detail](../ui/src/solution/inbox/detail.rs) · [Startup inventory](SOLUTION-INVENTORY.md) |
| Imported review journal and graph | A journal cut shows explicit bases, role, reviewer, rationale, cycles and missing endpoints. An event-time query can compare exact dependent sets immediately before a later journal event and at a chosen through cut. | Its sequence is local to the imported journal. The graph is built from that overlay and the workspace, without the SQLite editorial ledger. A journal basis endpoint can identify a revision but need not identify a verification row. The current entity kinds also lack an experiment claim endpoint. [Retrospective impact](../src/solution/timeline.rs) · [Graph projection](../src/solution/evidence.rs) · [Graph wiring](../ui/src/solution/board.rs) |
| Confirmed visits and comparison | Confirmed receipts disclose manifest, bindings, captured sources, file stamp changes, and unavailable inputs. Document comparison can show exactly scoped old and new wording and sample state when both sides are available. | A confirmed visit captures no editorial or journal cut. File impact marks the work to inspect, while an evidence dependency is a separately recorded relationship. A missing historical body or measurement stays unavailable. [Visits](../ui/src/solution/visits.rs) · [Document comparison](DOCUMENT-COMPARISON.md) |
| Experiment and coverage | SEED fine S013 is the scoped row physics/seed/D-031@1#S013 at s = 0.0125, with residual +0.34% and an absolute 0.2% threshold. Coarse covers 9/17 rows, all shared with fine. Fine covers 17/17 and is the only view containing S013. | The fixture contains C-017 revision 2 with the defended interval in its statement. It does not contain a prior broader claim revision or two independently recorded runs. The nine coarse observations survive the fine challenge within their coverage. [SEED contract](../fixtures/seed/manifest.json) · [Coverage and overlap](EXPERIMENT-LINEAGE.md) |

The initial review was based on source and regression tests. The checks below track subsequent implementation.

Before this slice, an operator could request the earlier and current
editorial histories with `verify history` and an explicit `--through` value,
then compare the same chain root and exact heads manually. Those reads did
not produce a reusable comparison checkpoint.

## Review a local snapshot

Choose **Checks → Load research inbox → Review challenges**. Select
**Set review point** and confirm the displayed sequence after reviewing
the loaded snapshot. The window derives the token on a worker from those
exact events. A concurrent append will appear on the next read. Switching
the mounted inbox before the result arrives invalidates the pending save.
Only the versioned cut token is added to local preferences. Opening or
refreshing never sets it, and confirming a file visit remains independent. A future load still
requires explicit selection of a verification database. Use the existing
read-only snapshot and leave pending decisions unchanged.

The core `EditorialCut` carries a format version, persistent store ID,
lab and solution, actual `recorded_through`, and SHA-256 of the validated
ordered event prefix through that sequence. Use a domain tag and an explicitly
versioned serialization for that digest. The raw sequence number, last event
ID and store ID are insufficient to detect divergent copies of the same
database. The token can be produced from the mounted snapshot with
`EditorialCut::from_projection`. The pure comparison
`EditorialProjection::challenge_changes(&cut)` validates scope, store,
available sequence, and matching prefix before it derives row labels. It
needs no second read or schema change. An identity-less store, an older
backup, or a changed prefix gives an explicit unavailable comparison.
Persist no database path, task inputs, actors, or event bodies in the token.

Compare chain roots and active roles at the two cuts, and keep the latest
head identifier. Use the existing editorial transitions and inbox exact
record references. Classify an active challenge that was absent or had
another role at the earlier cut as **Challenge recorded after #N**. A
challenge active at both cuts with a changed head is **Updated challenge**.
One with an identical head predates the cut. A former active challenge
that was corrected away or withdrawn is history, with a route to the exact
later decision. A challenge activated and cleared entirely between cuts is
transient. Show its last activation and later effective head for review,
without counting it as active. A re-link after withdrawal starts its own
chain, even if it cites the same accepted attempt.
Labels describe recording and do not imply a new measurement. Editorial
sequence determines the comparison. The displayed occurrence time and
the independently loaded journal cut remain descriptive.

## What changed in the claim

In **Setup → History**, specify a retained snapshot file. Return to the
recorded link or expand a changed challenge. Choose **Compare claim wording**
to load the statement from that exact peer and the frozen statement behind
the decision. Explicit Scope sections require exact matching source bytes.
Without an unambiguous section, the panel describes the limitation.
A selected receipt alone establishes no ancestry. The worker keeps one
comparison for the mounted inbox, link and chosen path. A subsequent read
is explicit. The captured decision remains available if that read fails.
[Wording and limitations](CLAIM-COMPARISON.md)

For SEED the accepted observation freezes its own view coverage. The exact
bundle supplies the second view and overlap. The coarse subset cannot
establish an earlier claim revision or the validity of the entire interval.
[Experiment overlap](../src/solution/experiment/lineage.rs)

## Which assessments cite the challenged revision

Load the independent journal in Setup. A document claim can then show
[active assessments with direct citations](CHALLENGE-CONTEXT.md), including
missing joint inputs and circular citations. The disclosure names the
journal digest and graph cut. A corrected citation of a different revision
disappears from the new cut. The underlying challenged claim and local
recording stream remain unchanged. An experiment claim has no corresponding
typed journal endpoint. Dependencies require individual reassessment and
the existence of a citation establishes no causal effect.

## Acceptance gate

1. Mount a store with a supported frozen finding and an unlinked exceedance.
   Record a cut explicitly. Verify neither observation creates a newly
   recorded challenge on its own. Correct the supported link to Challenges
   and show one new active challenge tied to the same accepted attempt.
2. Record a same-role correction, withdrawal, and re-link. Verify the updated
   head, historical removal, a transient activation and its final decision,
   distinct new chain, stable observation and
   unchanged pending-decision count. To prove ordering, record an event
   with an occurrence time earlier than the cut.
3. Use a separate store with reused command IDs, a divergent copy with the
   same store ID, an older or incomplete copy, and a second solution scope.
   Verify none can reuse the token unless the exact scoped prefix matches.
   An unchanged copy with the same prefix can continue comparison.
4. Restart with the saved cut but no open database. Keep comparison unavailable
   until the store is mounted. Confirming a source visit and opening an
   imported journal cut leave the editorial token unchanged. No database
   locator returns from preferences.
5. Link SEED fine S013 as an explicit challenge. Verify the detail shows its
   frozen method and data, C-017 revision 2, the stated interval and both
   view coverages when the original bundle is available.
   Reopen after moving the live anomaly or losing an archived source. The
   stored rationale and exact identity survive, and unavailable exact
   navigation stays disabled. A same-alias SYNAPSE sample cannot stand in.

Existing focused tests cover chronology, corruption checks, exact context
navigation and journal impact independently. The gate joins those
facts through an explicit editorial comparison and preserves the remaining
scope and dependency limitations. [Editorial tests](../tests/verification_editorial.rs) ·
[Inbox tests](../ui/src/solution/inbox/tests.rs) · [Journal tests](../tests/solution_timeline.rs)

The Windows core tests passed for a zero cut, stable and corrected heads,
withdrawal and transient activation, re-linking, cross-scope comparisons,
copy divergence, and a rollback behind the comparison cut. The existing
timeline and editorial tests also passed. The core comparison makes no
database writes and introduces no schema migration.
[Challenge tests](../tests/verification_challenges.rs)

The Windows window suite confirmed that the point stays at #0 when a second writer appends a challenge between selection and confirmation. A challenge withdrawn between reviews remains inspectable after restart. The SEED case displays both view coverages and opens S013 in fine. With the source removed, the rationale remains available and the window offers neither a sample jump nor an alternative view’s coverage. Unknown preference entries survive serialization. See [the CLI guide](CHALLENGE-CLI.md) for a separate, read-only comparison from a file.
