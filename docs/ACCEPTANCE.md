# Acceptance matrix

**Status: plan** · done: A01 to A05 with tests, A06 to A14 in part as local slices; left: what needs a person, physical display scaling, a Linux desktop or a live provider (A12, A13 with everything disabled, A15, A16)

All results below are targets for the future native product. The HTML and historical tests provide examples. They do not establish native conformance.

**On 2026-12-15 (iteration 3):** A01 to A05 have Rust tests in `tests/rules.rs` (`a01_both_bundles_match_the_oracle`, `a02_shuffling_rows_100_times_changes_nothing_but_the_revision`, `a02_invalid_input_never_passes`, `a03_a_new_revision_moves_the_anomaly_and_the_original_still_resolves`, `a04_a_filtered_out_sample_is_absent_never_replaced`, `a05_equal_local_ids_in_two_projects_do_not_collide_and_paths_do_not_matter`), all passing in CI on Windows and Linux. A06 to A16 were not implemented then.

**On 2026-12-18 (merged to `main` in PR #12):**
- **Per-gate evidence:** [TRACEABILITY.md](TRACEABILITY.md) and the table "Acceptance evidence and remaining gates" in [RESEARCH-NEXT.md](RESEARCH-NEXT.md), the later of the two.
- **Local slices tested on Windows:**
  - A06 to A08: time cuts, graph and table at 50,000 pairs;
  - A09 to A11: the SQLite verification store, editorial recovery and local handoffs;
  - A13 and A14: offline CLI, an isolated window, combined recovery.
- **Still open:** every part of the original exercises that needs a person, physical display scaling, a Linux desktop or a live provider: A12, A13 in a native all-disabled run, A15 and A16 on the owner's material.

| ID | Exercise | Required result |
|---|---|---|
| A01 | Evaluate both bundles | Coarse 9 points, maximum absolute 0.16%, fine 17 points, only S013 exceeds at +0.34%. SYNAPSE S013 = −1 ms, S002 = +4 ms. |
| A02 | Shuffle 100 times, remove, duplicate or corrupt rows, introduce NaN and missing series | Shuffling in a new revision preserves sample identity. Missing or invalid input cannot pass. Original artifact hash mismatch fails. |
| A03 | Move the anomaly to S003 in a new revision, reopen original task in a new process | Original S013 still resolves to +0.34%. New revision shows S003. Latest is a separate action. |
| A04 | Filter to coarse while S013 is selected | Explicit absent state. No selection jumps or accidental verification. |
| A05 | Reuse C-017 and S013 in a second project and rename one working copy | No collisions or changed recipients. Unknown rule fails. |
| A06 | Reconstruct an earlier revision, then add delayed evidence and a withdrawal | Historical answer unchanged. Retrospective answer exposes the correction and affected dependencies. |
| A07 | Add one isolated project and two relationship types between the same endpoints | List, filtered graph and inspector reconcile. Filters and hidden edges are explicit. |
| A08 | 50,000 neighbors, one challenge, inverse case and one inconclusive item | Every present category discoverable. Full counts or explicit partial indicators. No implied weighting. |
| A09 | Queue, finish, propose, dismiss and retry | Finding count changes only for a new finding. Dismissal reaches source. Unrelated work produces no proposal. |
| A10 | Replay 32 accepts, crash before and after commit, send conflicting answer | One committed decision and local task. No conflicting overwrite or duplicate execution from stale confirmation. |
| A11 | Simulate A → B → A, disabled probe, withdrawn source, destination outside scope | No uncontrolled loop, stale approval or unintended disclosure. |
| A12 | Drop CLI connection at each phase, deliver stale status and reopen from two clients | Unknown where uncertain. No false success, stale answer or duplicated voice alert. |
| A13 | Disable Dev, Git, voice, integrations, external frameworks and network | Local research data stays readable. Explicitly describe unavailable operations. |
| A14 | Restore backup with missing artifact and interrupted import | Incomplete state reported. Never substitute newer bytes. |
| A15 | Test 1366×768 and 1920×1080 at 125–200% scaling on both systems | All decisions reachable by keyboard. No clipped primary action. Record errors, time and lost context. |
| A16 | Complete claim → evidence → sample → verification → assessment → proposal → recipient response → restart | Same source, target, purpose, decision and review history remain navigable. |

For each case record build revision, platform, input digest, exact command or interaction, expected state, actual state and limitations. Separate blocked or skipped checks from passes.
