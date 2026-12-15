# Code review UI1: the view layer and the commands (src/view.rs, src/command.rs)

## Lead's status

U1, U2, U3, U4, U5 and U7 are fixed with tests in tests/view.rs (review_ui1_duplicates_case_and_problems and the updated command test). U6: the window shows the commit it opened until F5 (refresh in CATALOG). U8: Session now caches each commit's analysis. On fate-of-carbon the first inspect takes about 0.57 s and later ones 60 to 140 ms (examples/view_timing.rs). New finding of the lead: status history was always empty for non-claims (timeline::id_of); it is fixed. The list does not cover U9 to U16, which remain as written below.

Reviewer: independent pass over `src/view.rs` and `src/command.rs`, read-only with respect to `src/` and `tests/`. Branch `iter/it2-m2-ui`, HEAD `cb5f3eb` (working tree clean apart from the untracked `.claude/`).

## Scope and method

- Read: `src/view.rs` (457 lines), `src/command.rs` (186 lines), and the core they call: `src/inbox.rs`, `src/state.rs`, `src/git.rs` (`commit`, `tags`, `open`), `src/record.rs` (`load`, `is_id`), `src/evidence.rs` (`evidence`), `src/timeline.rs`, `src/registry.rs`, `src/retro.rs`, `ui/src/lib.rs` (how the window uses `Session`), and `tools/oracle_view.py` (for the needs rule).
- Run: `cargo test --offline --test view` at HEAD: 13 of 13 pass (3.6 s).
- Attack: a copy of the crate at HEAD (`git archive`) in the scratch directory, with a throwaway test file `tests/attack.rs` (16 probes, P01 to P16). Scratch repositories were created under the scratch directory, never inside `D:\Git`. The research repositories were only read (`rev-parse`, `cat-file`, `for-each-ref`, `ls-tree`, `grep`). The probe file is `C:/Users/ppotepa/AppData/Local/Temp/claude/s/643139544036/scratchpad/ui-attack/tests/attack.rs`.
- Tags: **[run]** = reproduced by running; **[read]** = reading only.
- Severity: **bug** = wrong output, a trap, or a broken contract, reproduced; **risk** = divergence, a silent failure, or a latent problem that needs a decision; **nit** = small or cosmetic.
- Timings are from a release build on this machine (Windows 10, Git for Windows); they are not a portable benchmark.

## Findings

| ID | Sev | Where | Trigger | Observed (expected) | Tag |
|---|---|---|---|---|---|
| U1 | bug | `src/view.rs:439-446` (`next_row`), `src/view.rs:450-457` (`prev_row`) | Two records share one id in two folders: `questions/Q-0001.md` (open), `tasks/Q-0001.md` (open), `tasks/T-0002.md` (open). Rows: `Q-0001 questions`, `Q-0001 tasks`, `T-0002`. | The selection is looked up by id with `position`, which always finds the first copy. J from the first copy moves to the second copy, which has the same id, so the selection stays on `Q-0001`. Five J presses all stay on `Q-0001`; four K presses from `T-0002` all stay on `Q-0001`. `T-0002` cannot be reached by J. (Expected: each press moves one row.) Fix: key the selection by row index, or by (id, folder). [run P02] |
| U2 | risk | `src/view.rs:321` (`find`) | Same duplicate as U1. | `inspect` returns only the first copy (in `KINDS` order, `questions` before `tasks`) and says nothing about the other. The Inspector shows `kind=questions`, `title="question copy"`; the `tasks` copy is not shown. (Expected: the copies are listed, or the Inspector says there are two.) [run P02] |
| U3 | risk | `src/view.rs:321`, `src/view.rs:346`; `src/record.rs:193` | An id typed in lower case, `c-0013`, for the record `C-0013`. `Command::Select` accepts it (`src/command.rs:126-133` checks only for whitespace). | `inspect("c-0013")` gives `Presence::Absent { at }` with `kind`, `status` and `title` all `None`. The record exists, so "absent" is wrong, and the window cannot tell the user why. The text filter is case-insensitive but the selection is not. (Expected: match case-insensitively, or report "no record c-0013; did you mean C-0013?") [run P01] |
| U4 | risk | `src/view.rs:67-73` (`QueueView`), `src/inbox.rs:33`, `src/record.rs:46` (`problems`), `src/record.rs:193-205` | A malformed record (`questions/Q-0007.md` with no front matter); a file `claims/c-0013.md` with lower-case name; a file `questions/Q-0002.md` whose front matter says `id: q-0002`. | All three are dropped without a message. The queue shows only the good records (`total=1` where three files exist), and `inspect("Q-0007")` reports `Absent` although the file is in the tree. `QueueView` has no field for record problems; `snap.problems` is computed by `record::load` and ignored by the inbox. (Expected: a `problems` list on `QueueView`, and the Inspector says "present but unreadable".) [run P01b, P13] |
| U5 | risk | `src/view.rs:211`, `src/view.rs:301`; `src/inbox.rs:80-89`, `src/inbox.rs:141` | A record with `needs: [Author]` (capital A), or with `status: Open`. | The Rust side compares `needs` case-sensitively, so `Author` does not count for `only_author`, `needs_author` or the order rule. `tools/oracle_view.py:97-104` casefolds `needs`, so the oracle would count it. The plan (`docs/PLAN-IT2.md` P0) says the oracle and the code implement the order rule identically; on case they do not. Latent: the three pinned repositories use only lower-case `needs` values (checked by `git grep` at HEAD: half-life-3, fate-of-carbon, recurrent-abiogenesis). Decide: casefold in `inbox.rs`, and add a test for it. [run P06, P12] |
| U6 | risk | `src/view.rs:223`, `src/view.rs:232-233`, `src/view.rs:252`; `ui/src/lib.rs:104`; `src/command.rs:119`, `src/command.rs:173` | The repository moves on during a session (a commit is added after the window opens). | `Session` resolves HEAD once. `RevSpec::Head` (queue, inspect, capture, `revisions()[0]`) keeps the launch commit, while `RevSpec::Commit("HEAD")` resolves live. In one session: `queue(Head)` gives the old commit, `queue(Commit("HEAD"))` gives the new one. `Capture` at HEAD after the move froze the old commit. The window (`ui/src/lib.rs:104`) never calls `refresh()` (grep finds no caller), and its status bar shows the commit without saying it may be stale. The doc comments (`src/view.rs:12-13`, `:231`) say it, but the window does not. (Expected: the window refreshes before each command, or shows "HEAD moved since this window opened".) [run P10] |
| U7 | risk | `src/command.rs:118-125` (`SetRevision`), `src/view.rs:39` (`RevSpec::Commit`) | `SetRevision(Commit("main"))` or `SetRevision(Commit("HEAD"))`. | The typed name is stored, not the commit. `UiState.revision` and the saved state keep `Commit("main")`, which resolves to whatever `main` is when the state is read again. A reopened window can show a different commit with no notice. `RevSpec::Commit` is documented as a commit id but accepts any revspec. (Expected: store the resolved commit, or keep the label and the commit together.) [run P08] |
| U8 | risk | `src/view.rs:320` and `src/view.rs:358` (`evidence.rs:11`) | `inspect` on fate-of-carbon (`D:\Git\origins\fate-of-carbon`, 34 records, release build). | `inspect` takes 0.68 to 1.13 s per call (C-0001, C-0013, C-0040, C-0070, D-0001). `record::load` alone takes about 275 ms, and `inspect` calls it twice: directly at `view.rs:320` and again inside `evidence::evidence` (`evidence.rs:11`). `status_history` adds about 65 ms, and `registry::load` about 63 ms when the id is not a record. `queue` takes 430 ms and `retro` about 1.5 s. The window calls `inspect` on every selection change, so each change blocks for about a second. (Expected: well under 100 ms; one snapshot per commit, shared by the calls.) [run P14, P15] |
| U9 | nit | `src/view.rs:223` (via `git.commit`, `src/git.rs:128`) | A repository with no commits (`git init` only). | `Session::open` fails with `unknown revision HEAD`. `state.rs` already has the message "repository has no commits" for the same case. (Expected: that message.) Commits with no records give `total=0` and no reason, see U4. [run P03] |
| U10 | nit | `src/view.rs:128` (`#[serde(default)]` on `UiState`), `src/view.rs:155-170` | Saved state `{}` or `{"revision":{"Commit":"zzz"}}`. | A missing `version` is accepted as the current version, because the serde default uses `UiState::default()`, which sets version 1. The doc comment at `:155-156` says another version is an error. The bad commit is accepted and fails only when used. Newer versions, wrong types, `"Bogus"` revisions, and a non-object are all rejected with clear messages. [run P07] |
| U11 | nit | `src/command.rs:126-133` | `Select` with `Q-0001/../../x`, `Q-9999`, or `Q-0001` followed by a zero-width space. | Accepted and stored; `Q-0001` followed by a non-breaking space is trimmed and accepted. Harmless: `Capture` refuses odd ids safely (`questions/Q-0001/../../x.md is absent`, and `ARC-040 is not a record identifier`, checked by P16), and `inspect` matches exactly. The Inspector shows "absent" for the zero-width case. [run P08, P16] |
| U12 | nit | `src/view.rs:299-307` | Filter text `" Q-0001"` (leading space); kinds `["question"]` (singular) or `["Questions"]` (capital). | Each matches nothing: `rows` is empty and `hidden_by_filter` equals `total`, with no reason given. The text is not trimmed, and the kind names are case-sensitive. (Expected: trim the text, and fold case for kinds.) [run P06] |
| U13 | nit | `src/view.rs:99-101` and `src/view.rs:109` (`Inspector.status`); `src/inbox.rs` (queue `status` is lower-cased) | A record with `status: Open`. | `QueueRow.status` is `open` (lower-cased by the inbox); `Inspector.status` is `Open` (raw). The same record has two spellings across the two views. [run P12] |
| U14 | nit | `src/command.rs:134-150` | The selected row is hidden by the filter; J or K. | The selection jumps to the first visible row (J) or the last (K), not to the neighbour of the hidden row. Sensible, but it is a design choice; state it in the walkthrough. [run P09] |
| U15 | nit | `src/command.rs:173-174`; `src/state.rs:124` | `Capture` at a tag `v1`. | `requested_rev` is the full commit id, not the label the user chose. The frozen selection is correct (it names `cf52fdf`). [run P10] |
| U16 | nit | `src/view.rs:331` | A registry claim, e.g. `ARC-040`. | `Inspector.title` is `None`, while the queue row shows a title (the first line of the statement). [read] |

### Status of U10 to U16

- U10: fixed. A saved state without `version` is an error. Test: `review_ui1_nits::u10_a_saved_state_without_version_is_refused` in tests/view.rs.
- U11: fixed. `Select` refuses U+200B to U+200D, U+2060 and U+FEFF. Test: `review_ui1_nits::u11_format_characters_in_a_typed_id_are_refused`.
- U12: fixed. Filter text is trimmed and kind names are trimmed and case-folded. Test: `review_ui1_nits::u12_filter_text_is_trimmed_and_kind_names_fold_case`.
- U13: fixed. The Inspector shows the status in lower case, as the queue does. Test: `review_ui1_nits::u13_u16_status_and_title_agree_between_queue_and_inspector`.
- U14: kept and documented in docs/UI-WALKTHROUGH.md (keys). Test: `review_ui1_nits::u14_next_and_prev_jump_to_the_ends_when_the_filter_hides_the_selection`.
- U15: fixed. `Capture` keeps the typed revision as the optional `requested_label` next to the commit; older state files read as before. Test: `review_ui1_nits::u15_capture_at_a_tag_keeps_the_typed_label`.
- U16: fixed. The Inspector of a registry claim shows the first line of the statement as its title. Test: `review_ui1_nits::u13_u16_status_and_title_agree_between_queue_and_inspector`.

## Checks that passed

- `queue` on `D:\Git\physics\time-matters` (read-only): 48 rows, all `kind = "registry claim"` and `source = "registry"`, no unreadable files; `only_author` hides all 48 (none needs an author). [run P04]
- `inspect` of a registry claim: `kind = "registry claim"`, `status`, `statement`, `file`, and `kind` fields present. [run P04]
- Tags: a lightweight tag and an annotated tag on a merge both resolve to the merge commit; a tag of a tag (nested annotated) is listed and resolves too. `revisions()` orders tags with equal times by name. [run P05]
- A filter that hides everything: `hidden_by_filter` equals `total`, no panic, and `SelectNext` leaves the selection unchanged (`changed=false`). [run P06]
- `UiState`: a newer version (`2`), a wrong type (`selected: 5`, `only_author: "yes"`), an unknown revision variant, and a non-object are all rejected with a clear message; an unknown extra key is ignored. [run P07]
- `SetRevision(Commit("--all"))` and an unknown commit are refused, and the state is unchanged (the refusal is atomic, as the doc says). [run P08]
- `SelectNext` and `SelectPrev` at the ends of the list stay in place; an empty list keeps the selection. [run P08, P09]
- `Capture` at a tag freezes the right commit, and `reopen` returns `ok` after the repository moves on. [run P10]
- `retro` with the arguments in reverse order is refused with a clear message ("looks forward in history"). [run P11]
- `Capture` on an odd id, a registry claim, or a lower-case id is refused; no path escape. [run P16]
- The 11-record queue of half-life-3 and the 13 view tests pass at HEAD. [run]

## Test gaps

None of the 13 tests in `tests/view.rs` exercises: duplicate ids (U1, U2); lower-case or malformed records (U3, U4); `needs` case (U5); a commit added after the session opens (U6); a typed revision name (U7); the cost of `inspect` on a real repository (U8); an empty repository (U9); a missing `version` (U10); a tag on a merge (checked here, but not in the suite).

## Notes

- The window (`ui/src/lib.rs:104`) only calls `Session::open` and `queue`; `inspect`, `retro` and `apply` are not yet called from it, so U6 and U8 become visible when the window wires them in.
- Commands are atomic: a refused command leaves `UiState` unchanged (checked by P08 and by `tests/view.rs`).
- Nothing was committed; the scratch copy and probe file are outside the repository.

## Suggested order of fixes

1. U1 (navigation trap on duplicate ids): switch the selection to a row index or a (id, folder) key before the window relies on `next_row`.
2. U8 (cost of `inspect`): one snapshot per call, and one `record::load` per commit, before the window calls `inspect` on every selection change.
3. U6 and U7 (HEAD staleness and typed revisions): refresh before each command, and store the resolved commit.
4. U3 and U4 (silent misses): case-insensitive lookup with a hint, and a `problems` list on `QueueView`.
5. U5 (`needs` case): casefold in `inbox.rs` to match the oracle, with a test.
6. The nits, when touched.
- U9 (lead, iteration 3): `Session::open` on a repository with no commit now says "repository has no commits" (test `u9_an_empty_repository_says_it_has_no_commits`); the window says "This repository has no commits yet".
