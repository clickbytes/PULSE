# Review time and circular evidence

**Status: current** · checked against the code 2026-12-27

A solution review journal records exact dependency endpoints. An endpoint includes its kind, scoped key and source revision. An occurrence time describes when something happened. The recording sequence orders what the journal knew, including multiple actions with the same occurrence time. Neither time query changes repository pins or decides whether a claim is true. [Domain](DOMAIN.md)

## Two dependency questions

- `ReviewJournal::at` holds the historical cut fixed. It answers which revisions in that historical view depended on the claim affected by each later event. The existing `overlay` API also accepts a caller's own dependency map.
- `ReviewJournal::impact_at_changes` uses the journal's active dependencies immediately before each later event, then compares them with the active dependencies at the requested through cut. Added and removed sets describe changes in reachability between those two views. The returned sequences show the last actual entry applied at each point, including gaps in sequence numbers.

For example, papers claim A receives a review at sequence 1. A separate model claim B first cites A as its explicit review basis at sequence 2. At sequence 3 the review of A is withdrawn. The historical view at sequence 1 has no B dependency. The event-time view before sequence 3 identifies B's exact revision. If B's review later changes its basis, B drops out of the through view while the original impact stays inspectable. Recorded dependencies trace review provenance. They have no effect on a reviewer's decision state.

## Circular evidence

The evidence graph checks the recorded active review basis relationships for strongly connected components. Each component with a cycle is disclosed using exact endpoint revisions. A standalone self-basis has a one-endpoint component. Referring to another revision of the same claim can remain acyclic. A joint assessment with one or more circular inputs is classified separately from ordinary evidence, with the circular basis identified in its provenance. Its graph rows remain inspectable when all inputs match the mounted workspace. An unavailable source is still disclosed separately, and the graph never substitutes a newer revision.

Cycle discovery and dependent traversal use iterative walks. Repeated bases and multiple active records can contribute the same dependency without turning it into multiple dependents. Graph counts describe relationship rows. They do not measure independent confirmations or strength of evidence.

The [time-query tests](../tests/solution_timeline.rs) exercise a late dependent, its replacement at a different revision, shared active links, tied occurrence times and recording-sequence gaps. The [graph tests](../tests/solution_evidence.rs) exercise a self-loop, a joint assessment in a cross-repository cycle, withdrawal that opens the cycle, a prior revision and a 4,096-endpoint cycle. These are local journal and relationship tests. They do not establish which dependencies an imported research project should declare.
