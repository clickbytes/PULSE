# Research debugger acceptance traceability

**Status: record** of 2026-12-18 · not updated

I1 baseline for build `b807a99` and the replay test added during this iteration. [Acceptance](ACCEPTANCE.md) defines the targets. [UX](UX.md), [Domain](DOMAIN.md) and [Integrations](INTEGRATIONS.md) describe their intent. [SEED](../prototypes/PULSE_SEED.html) gives interaction examples. Its jobs, clock, evidence deliveries and extensions are simulated, and the [prototype corrections](UX.md#intentional-corrections-to-the-html) govern how to interpret them.

**Established** marks direct tests of the named contract. **Partial** marks evidence for individual steps of a broader exercise. **Open** marks a gate with no direct native evidence. The original status in Acceptance is dated December 15. The rows below distinguish its synthetic fixtures, later native slices and the complete original exercises.

| ID | Original requirement and prototype reference | Native evidence and remaining gate |
|---|---|---|
| A01 | Evaluate both bundles. SEED's residual plot presents the coarse and fine slices. | **Established at contract level.** [Rules](../src/rules.rs) and [rules tests](../tests/rules.rs) compare both bundles with the oracle. The verifier reports SEED coarse 9 with no exceedance, fine 17 with S013 exceeding, and SYNAPSE with S002 exceeding. |
| A02 | Shuffle rows, reject bad or missing data, and verify artifact integrity. | **Established at contract level.** [Rules tests](../tests/rules.rs) cover 100 shuffles, malformed or missing input and digest validation. [Solution tests](../tests/solution.rs) additionally cover damaged retained files in the native solution format. |
| A03 | Move the SEED anomaly to S003 and reopen the task at its original sample and value in another process. | **Partial.** [Rules tests](../tests/rules.rs) cover moved anomaly and original S013 within one process. [Real tests](../tests/real.rs) reopen an earlier Git record in a fresh process. [Solution replay](../tests/solution_replay.rs) captures `--sample A-02` and reopens its exact value after mutation and deletion in separate processes. The combined SEED S013 exercise with a durable verification task remains I8–I9 work. |
| A04 | Keep selected S013 explicitly absent in the coarse view. SEED can shift the selection when filtering. | **Established at contract level** in [rules tests](../tests/rules.rs). The replay test also covers an unavailable solution measurement with the receipt selection preserved. I7 still needs a native plot-to-table selection test under filtering. |
| A05 | Reuse aliases across projects, rename a checkout and reject an unknown rule. | **Established at contract level** in [rules tests](../tests/rules.rs). [Solution tests](../tests/solution.rs) cover independent study document keys and shared measurements. I10 still needs a recipient check through a durable proposal. |
| A06 | Preserve what was known at an earlier time and expose delayed evidence, corrections and withdrawal retrospectively. SEED's History compares revisions. | **Partial.** [Timeline](../src/timeline.rs) and [retrospective overlay](../src/retro.rs) support Git history and subsequent correction. [RA12](../tests/real.rs) checks retrospective withdrawal. I5 needs the full sequence with delayed evidence, tied recording times and affected dependents. |
| A07 | Reconcile an isolated project and parallel relationship types in list, graph and inspector. SEED's lab graph limits visible projects and keeps separate arrays. | **Partial.** [Relations](../src/relations.rs) and [relation UI tests](../ui/tests/relations.rs) cover neighbors, inspector navigation and limits. I6 needs the same isolated and multitype fixture reconciled across all three views with explicit hidden counts. |
| A08 | Discover rare supporting, challenging and inconclusive evidence among 50,000 neighbors without implying weighting. | **Partial.** [Evidence](../src/evidence.rs) and [view tests](../tests/view.rs) cover grouped evidence. [Relation UI tests](../ui/tests/relations.rs) check a declared truncation limit. I6 needs adversarial distributions in both directions and verified category and total counts across representations. |
| A09 | Queue, finish, propose, dismiss and retry. SEED counts completed tasks as findings. | **Open.** [Inbox](../src/inbox.rs) projects repository records. I9–I10 need a durable executor, a separate finding and review decision, dismissal feedback and an unrelated-work negative case. |
| A10 | Replay 32 accepts, crash around commit and send a conflicting answer. | **Open.** [State](../src/state.rs) persists local UI state. I9–I10 need transactional decision and task identity plus crash and duplicate-command tests. |
| A11 | Block cycles, disabled probes, withdrawn sources and out-of-scope recipients. SEED illustrates the LINKZ route. | **Open.** [Manifest tests](../tests/solution.rs) reject solution hierarchy cycles, which exercise a different data model. I10 needs proposal-route history and scope checks at delivery and open. |
| A12 | Drop and reconnect CLI sessions, reconcile stale state and prevent duplicate alerts across two clients. | **Open.** [Control tests](../ui/tests/control.rs) exercise local window command transport. The provider attempt lifecycle, status reconciliation and notification ownership described in Integrations still need direct tests. |
| A13 | Keep local research readable with optional capabilities and network disabled, and name unavailable operations. | **Partial.** [Solution tests](../tests/solution.rs) exercise ordinary folders and unavailable mappings. [Replay](../tests/solution_replay.rs) exercises retained local bytes. A native walkthrough with all listed dependencies disabled and explicit unavailable-operation checks remains open. |
| A14 | Restore backup with a missing artifact and interrupted import, with no newer bytes substituted. | **Partial.** [Solution snapshots](../src/solution/snapshot.rs) and [solution tests](../tests/solution.rs) cover retained-file corruption. [Replay](../tests/solution_replay.rs) covers exact recovery from a retained copy and explicit unavailability without it. I8 needs interrupted import and incomplete restore as a combined exercise. |
| A15 | Walk primary decisions by keyboard on Windows and Linux at the specified sizes and scaling. SEED is an interaction reference. | **Partial.** [Walkthrough](../ui/tests/walkthrough.rs), [accessibility](../ui/tests/a11y.rs) and [solution layout tests](../ui/tests/solution.rs) cover selected native paths. The specified DPI matrix, human keyboard and pointer walkthrough, timing and lost-context observations remain open. |
| A16 | Complete claim → evidence → sample → verification → assessment → proposal → recipient response → restart. SEED illustrates the sequence with simulated state. | **Partial.** [Walkthrough](../ui/tests/walkthrough.rs) and [replay](../tests/solution_replay.rs) cover inspection and frozen selection. I7–I10 need native verification and reviewed delivery with preserved identities and decision history across restart. |

## I1 validation

- Windows, `rtk cargo test --test solution_replay`, one pass. The copied measurement input SHA-256 was `8a0106f60c9eafb57295ea8786445751746cdc858b6bb5874b6b88f363dac8e5` for this checkout, including its line endings. Expected and observed results agree. The current value changed from 18.4 to 24.0 ms, the retained receipt recovered A-02 at 18.4 ms through both source changes, A-03 remained explicitly missing in the retained series, and the receipt without retained files reported the measurement source unavailable through both changes. The test exercises CLI receipts for ordinary folder sources. It leaves GUI restoration, durable task execution and interrupted import unverified.
- Windows, `rtk python -B tools/verify.py`, pass for baseline examples and local documentation links. The verifier reports seven previously changed handoff inventory entries.

For each new validation, record the build, platform, input digest, command or interaction, expected state, observed state and any limitations. Prioritize I5–I8 for corrections, graph reconciliation and exact sample recovery. I9’s durable local verification is the dependency for I10’s reviewed cross-project proposals and the complete A16 exercise. Track work in the [delivery log](RESEARCH-ITERATION.md).

## Windows integration checkpoint, 18 December 2026

The original matrix above describes the starting point. At `0611a42`, the serial workspace suite passed 430 tests with three ignored. Later changes have targeted checks below. Tests use synthetic inputs in local temporary directories.

| Gate | Additional evidence | Limits |
|---|---|---|
| A06–A07 | [Time cuts](../tests/solution_timeline.rs), [joint inputs](../tests/solution_evidence.rs), [UI overlay](../ui/src/solution/reviews/tests.rs), [graph interaction](../ui/tests/solution_graph.rs). [Walkthrough](RESEARCH-SOLUTION-PL.md) generated journal SHA-256 `1cb4e22b816e41f90d04aa9977f8cbc1f8817811c278c7c48238553e258cfae0` on this checkout. At cuts 2, 3 and 4 the example claim had 6, 6 and 5 relationships. Both subsequent changes identified the exact dependent revision in the model repository. | Explicit local journal. Changing the editorial cut does not restore source bytes. |
| A08 | [Typed categories](../tests/solution_relations.rs) and [scale report](RESEARCH-SCALE.md) cover adversarial counts and shared candidate buckets. | The 50k test exercises the index. The headless GUI uses smaller sets. |
| A09–A12 | [Crash report](VERIFICATION-RECOVERY.md), [check controls](../ui/src/solution/checks/tests.rs) and [local transfer](../ui/src/solution/exchange/tests.rs) cover SQLite replay, explicit assessment and recipient decisions. | The local operator can represent both sides. No live CLI provider or voice session was exercised. |
| A15 | [Keyboard matrix](../ui/tests/solution_access.rs) and the narrow transfer test use logical egui viewports. | Native physical scaling and Linux remain open. |

- A14. The [recovery report](SOLUTION-RECOVERY.md) includes process termination before and after the publication marker, and damaged retained inputs with a matching live folder.
- A16. [Full local journey](../ui/tests/solution_journey.rs) drives public window actions from a claim and its shared measurement to an explicit response. A fresh process navigates from the recorded handoff to both the recipient and the exact sample. [Historical attempts](../tests/verification_handoff.rs) stay distinct from retries. The local operator supplies names and a database path. No network identity or external agent execution is implied.

## Experiment and revision checkpoint, 18 December 2026

- A03–A05. [Experiment receipts](EXPERIMENT-REPLAY.md) distinguish an absent sample from a changed rule or input. [Signed checks](EXPERIMENT-CHECKS.md) exercise a magnitude rule and an upper limit. [Document comparison](DOCUMENT-COMPARISON.md) reports changes only at an exact key and separates incompatible units. These checks cover two synthetic methods.
- A07–A08. [Path discovery](RELATIONSHIP-PATHS.md) distinguishes a complete no-path result from an incomplete search. The CLI reports both traversal direction and recorded origin. Shared measurements and alias ambiguity cannot imply independent corroboration.
- A09–A12. [Experiment handoffs](EXPERIMENT-HANDOFF.md) require an accepted observation, explicit proposal, approval and delivery. A local operator opens the original view and sample through the decision trail. The synthetic window test has a logical viewport of 640 × 560.
- A13. [Offline CLI evidence](OFFLINE-RESEARCH.md) is scoped to the exercised commands and platform.

## Decision and authoring checkpoint, 18 December 2026

- A03–A05 and A14. [Receipt bookmarks](SAVED-PINS.md) keep two exact revisions and reopen a different selected sample from the original receipt’s default. [Independent pin checks](PIN-REVIEW.md) covered swapped study roots and tampered locators. [Claim drafts](CLAIM-DRAFTS.md) can cite a frozen sample and export a new document outside the sources. The [round-trip review](DRAFT-REVIEW.md) includes the 4 MiB document ceiling.
- A06 and A09–A12. [Local editorial recovery](EDITORIAL-RECOVERY.md) covers interrupted Link, Correct and Withdraw operations. The [inbox](RESEARCH-INBOX.md) groups work by required action and rechecks changed rows. [Read costs](INBOX-SCALE.md) cover one synthetic measurement with independent accepted occurrences. The imported journal, editorial sequence and visit history remain distinct.
- A15. [Navigation scale](NAVIGATION-SCALE.md) checks selection, hidden views, Back and Forward with 50,000 entries. The logical keyboard tests and memory profile do not measure human task time or physical monitor scaling.

## Startup and recovery checkpoint, 18 December 2026

- I4. [Startup review](STARTUP-REVIEW.md) checks explicitly registered locations using [inventory reads](SOLUTION-INVENTORY.md). [Redirect and restart cases](STARTUP-CHECKS.md) separate named source changes from unavailable paths and local decisions.
- A07/A08. [Graph, table and inspector](GRAPH-WINDOW-SCALE.md) cover the same multitype and isolated inputs at two logical widths. Concurrent host builds preclude a width comparison.
- A13. [Isolated window processes](OFFLINE-WINDOW.md) exercised the folder workspace, unavailable Git, a recorded assessment and retained data. Physical network isolation and the native compositor remain untested in this exercise.
- A14. [Combined recovery](COMBINED-RECOVERY.md) follows interrupted publication through backup, incomplete restore and exact recovery. These subprocess cases do not simulate abrupt physical media failure.

## Recorded challenges and responsiveness, 18 December 2026

- I5. [Review points](RESEARCH-CHALLENGES.md) and [CLI comparison](CHALLENGE-CLI.md) distinguish unchanged, new, updated, removed and transient challenges in a named recording stream. The window can show the exact SEED row and coverage, or the recorded evidence alone after source loss. Earlier scope and downstream dependency assessment remain separate gates.
- I2/I3. [Mixed workloads](WINDOW-WORKLOAD.md) exercise asynchronous search and compact editorial rows. The [retained comparison](COMPARE-COST.md) still checks all referenced bytes. The local timing ranges depend on host workload and cache state.

## Authoring and challenged scope, 18 December 2026

- I2/I3. [Structured authoring](SOLUTION-AUTHORING.md) covers a portable group with two studies and shared inputs. [The visual harness](WIZARD-VISUAL.md) checks two viewport sizes and languages. Replacing a newly created file or redirecting its directory prevents opening it with staged mappings.
- I5. [Exact wording comparison](CLAIM-COMPARISON.md) shows a retained comparison peer. An explicit prior publication relationship remains unproven. [Direct citations](CHALLENGE-CONTEXT.md) connect the two workflows through an exact document revision. A journal correction removes the citation at its own cut. No automatic editorial propagation is performed.

## From experiment design to a new claim, 18 December 2026

- I2/I3/I7. The [experiment form](EXPERIMENT-AUTHORING.md) binds both inputs to one Data root. Its [saved-file walkthrough](../ui/src/solution/wizard/tests.rs) evaluates S002 independently of the authored question.
- I5/I7/I8. [SEED history](EXPERIMENT-HISTORY.md) integrates an explicit synthetic history with rule evaluation. [Reader tests](../tests/solution_history.rs) and [separate processes](../tests/solution_history_cli.rs) distinguish source declarations, missing archives and recomputed observations.
- I3/I9. The [inbox](RESEARCH-INBOX.md) can supply an accepted sample to a [draft](CLAIM-DRAFTS.md). [File-backed origin isolation](DRAFT-ORIGINS.md) and exact frozen inputs limit accidental reuse. Editorial conclusions and local database identifiers stay outside the generated claim.

## Publication identity and visible verification, 18 December 2026

- I2/I3/I6. [Two publications in a single study](examples/peers/research.solution.json) reuse C-0013. [Rust and CLI](../tests/solution_peers.rs) verify two possible targets, no confirmed outgoing mention, an impact confined to the changed study, and replay at 18.4 ms after a local change to 23.5. Swapping Main and Records changes the draft destination and confirmation while the consulted source stays the same. [Window test](../ui/tests/solution_peers.rs) uses explicit focus, Enter and Back for both candidates. With the Records source missing the surviving mention is qualified in both languages. Missing Data alone leaves the two publication candidates intact.
- I3/I7. [Document comparison](DOCUMENT-COMPARISON.md) starts at the displayed record. [Worker tests](../ui/src/solution/comparison/tests.rs) and [keyboard tests](../ui/src/solution/board/comparison_actions/tests.rs) check location, archive selection, focus and stale failure handling. A separate disposable CLI trial at the same A-02 compared 18.4 with 24.7 ms. Moving the old measurement blob away changed comparability to unavailable.
- I7/I9. [Signed preview](examples/authoring/signed-640.png) uses a separate synthetic series, including zero, a missing slot and a −2 ms threshold. [Parity tests](../ui/src/solution/widgets/samples/tests.rs) compare classification with completed checks. [Window tests](../ui/tests/solution_samples.rs) cover keyboard selection, filtering, a long identifier and 50,000 samples. The preview has no assessment or execution side effect.
- I5/I8/I9. A fresh verification store on Windows recorded input fingerprint `585beb0133c1ebb8c2d70ebc1b9fe64342f78ee5c3dc173a1e4a3864c5aeed8d` for the [example](LOCAL-VERIFICATION.md) in this checkout. `verify evidence` reconstructed the recorded observation and then returned a null reconstruction when the archived measurement became unavailable. `verify challenges` reported one new challenge from sequence 0 to 1, one transient challenge from 0 to 2 and one removed challenge from 1 to 2 after correction. The read-only commands preserved the database SHA-256. These were scripted operator decisions in separate local processes.

The [field worksheet](RESEARCH-FIELD-PL.md) separates machine verification from unassisted discovery, elapsed human time and physical display scaling.
