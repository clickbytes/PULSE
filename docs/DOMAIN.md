# Identity, provenance and time

**Status: plan** · done: scoped keys, pinned revisions and samples, time cuts, challenged claims and local checks; left: HQ records, probe and delivery records, `pulse://` links

## Rules for the first implementation

1. A human alias such as C-017 is local to a project. Use stable IDs scoped by lab and project. A revision has an immutable identity. Renaming a folder, sorting rows or moving a branch must never change the target of an existing task.
2. Keep content identity separate from occurrence. Two runs may produce identical bytes without being the same run. Store the source digest and version of any transformation. Reject mismatched bytes. A missing artifact yields an explicit unavailable state.
3. Separate the time something occurred from the time the lab recorded it. Assign an ordered recording sequence for ties. A historical view cuts by recording sequence. A retrospective view of an earlier experiment may include separately labeled later corrections. Track actor, reason, source and superseded record.
4. Distinguish observation, interpretation, assessment and acceptance. A claim revision changes when words, scope, threshold or assumptions change. An assessment can change without rewriting that revision. Withdrawal preserves the original and marks dependents for review. Do not silently propagate truth.
5. Every view is a projection of shared records. A relationship has identity, type, direction, endpoints including revisions, author, explanation, basis and review state. Multiple types can join the same endpoints. Detect cycles during traversal. A shared dataset is a dependency, not an independent replication.

## Logical records

| Record | Minimum content |
|---|---|
| HQ / Lab / Project / Workspace | Stable scope, name, local location mapping, default template, local overrides and permission boundary |
| Research track / Hypothesis | Question, assumptions, competing explanations, testable consequences and exclusions |
| Claim / Revision | Stable parent, exact text, quantifier, scope, criterion, assumptions, author, prior revision |
| Assessment | Revision, supporting or challenging links, decision, reviewer, recording time, superseded assessment |
| Experiment / Run | Protocol and revision, declared coverage, code or working-copy snapshot, inputs, environment, seed if relevant, attempt, outcome |
| Artifact / Sample | Content digest, format, provenance, units, row key or range, transformations, access and availability |
| Finding | Observation, method, runs, values, units, uncertainty, limitations, independent checks |
| Evidence link | Finding to claim revision, supports / challenges / inconclusive / outside scope, reason and common sources |
| Task / Attempt / Decision | Frozen target, requested operation, executor, execution identity, confirmed state, question, answer, retry identity |
| Probe / Delivery | Rule revision, trigger, recipient, permitted payload, reason, original event, path, decisions, response |
| Figure | Source revision, filters, series, mapping, units, transformations, threshold, display parameters |

A deep link might read `pulse://physics/seed/dataset/D-031?rev=3&sample=S013`. Exact syntax is open. Resolving a link requires current access checks. Freeze the task context even when a link to the current revision is also offered.

## SEED walkthrough

C-017's domain was restricted following an earlier wider scan. The coarse observation F-042 survives F-057. A counterexample at s = 0.0125 challenges the statement over the whole interval. It does not erase the nine original values. A finite passing grid alone cannot prove the universal statement. R-031 and R-041 in the HTML label both runs and timeline milestones. Production must use different identifiers.

## History acceptance example for R06

An observation occurred on day 1 and was registered on day 3. On day 5 a reviewer corrected its interpretation. On day 8 its source was withdrawn. At the end of day 2 the lab had no record. Day 4 shows the initial interpretation. Day 6 shows its replacement. Today the result is withdrawn and dependent assessments are flagged. Querying the historical view again yields the same previous answers. Include a second recording on the same day to exercise ordering.
