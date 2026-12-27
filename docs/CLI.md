# `pulse` command line

**Status: current** · checked against the code 2026-12-27

See [local sample checks and handoffs](LOCAL-VERIFICATION.md) for the SQLite-backed `verify` commands. `solution neighbors FILE --map MAP --select DOCUMENT` paginates incident relationships with `--limit` and `--offset` applied per category. `solution reviews FILE --journal JOURNAL --at N [--through M]` separates the assessments available at recording sequence N from later entries through M. The review journal is supplied explicitly. Its digest and scope are part of the comparison. Impact uses explicit bases active at the historical cut.

Commands print JSON on stdout. The [solution commands](RESEARCH-SOLUTION-PL.md) read manifests, committed Git trees and ordinary folders. `solution check FILE` validates the structure offline. `solution inspect FILE --map LOCAL` reads mapped inputs. `solution capture FILE --map LOCAL --state NEW [--keep] [--select KEY] [--sample ID]` creates a receipt and optionally a sibling `.files` directory. `solution reopen RECEIPT [--map LOCAL]` checks pinned inputs. `solution compare FILE --map LOCAL --state RECEIPT` lists affected studies and files.

For the original Git commands, an absent state file is a first run. A file of the wrong shape, `{}` included, is refused as damage (D26). Revisions default
to `HEAD`. Build with `cargo build --release`; the binary is `target/release/pulse`.

Run `pulse help` for the exact synopsis. Times were measured on 2026-12-15 on one Windows machine with the repositories of the lab workspace;
"not timed" means no measurement was made.

| Command | Question it answers | Measured |
|---|---|---|
| `workspace <root> [--no-status]` | Which submodule sits where, against the commit the workspace pins (pinned, ahead, behind, diverged, not checked out)? | 47 submodules, 13 s |
| `formats <repo>` | Which record format does the repository use (ResearchGraph records, TOML registry)? | < 1 s |
| `scan <repo>` | How many records of each kind, which are malformed, which identifiers have no record? | < 1 s |
| `relations <repo>` | Declared edges between records, and prose citations as a separate kind. | < 1 s |
| `registry <repo> [--history]` | Claims of `registry/*.toml`; with `--history` the status transitions and statement edits over all commits. | 1 to 2 s on 131 commits |
| `evidence <repo> <ID>` | Which records does this one declare as support, which other records rest on the same support, and what rests on this record (transitively)? A support with no record is flagged `missing`. | not timed |
| `claim <repo> <ID>` | Status history, first tag, statement edits of one claim. | not timed |
| `edits <repo>` | All statement edits, split into draft / post-release / unreleased, and reused identifiers. | 2 s on half-life-3 |
| `inbox <repo>` | Which records are `open` or `proposed`, what each `needs`, which blockers are not settled. | not timed |
| `retro <repo> <ID> --rev THEN [--now REV]` | What did the record say at THEN, and what did later commits correct (status, statement, support, dependants)? | not timed |
| `pins <consumer> <source> --source-name N` | Do the inputs a consumer pins still match the source repository? | not timed |
| `inputs <repo>` | Declared external inputs and whether their bytes are in the repository. | not timed |
| `since <repo> <from>` | What changed between two revisions; says when `from` is not an ancestor. A summary of the window: one class per claim, and a claim deleted and added again counts as an edit; `pulse edits` lists single edits and re-use (D28). | not timed |
| `eval`, `sample` | Evaluate a synthetic fixture with its declared rule (`exp-v1`, `budget-v1`). | not timed |
| `capture`, `reopen`, `compare`, `visit` | Freeze a record at a commit, reopen it unchanged, compare it with another revision, see changes since the last visit (`visit --advance` moves the cursor). | not timed |

## What waits for a decision across the workspace

`pulse workspace <root> --inbox` adds to each project row the records that wait for a decision at its HEAD (`waiting`, `needs_author`, `ready`) and sums them for the workspace. It reads every record of every checked-out project, so it is opt-in: on this machine's lab of 47 projects it took 34 s while a build ran in parallel (not timed on a quiet machine). On 2026-12-15 it reported 438 waiting records in 20 projects; 63 of them, in 16 projects, wait for the author.

## The window

```
cargo run -p pulse-ui --release -- <path to a research repository>
```

`pulse replay <repo> <commands.json> [--state FILE]` applies the window's commands without a window, in order, and prints each step (refused ones with the reason), the final window state and the views the window would draw: queue, inspector and the correction overlay. The commands are the JSON form of `pulse::command::Command`, for example a list holding `{"command": "set_revision", "arg": {"Commit": "9444f6d^"}}` and `{"command": "select", "arg": "C-0012"}`. With `--state` it starts from the saved window state, and `capture` writes there.

The window takes a repository or a solution file (`*.solution.json`). Window options: `--map FILE` (the local locations for a solution file); `--size WIDTHxHEIGHT`; `--state FILE` (default `%APPDATA%\pulse\state.json`, else `$HOME/.config/pulse/state.json`); `--control PORT` turns on the control channel for agents (`0` picks a free port; off by default); `--control-token-file FILE` (default `%LOCALAPPDATA%\pulse\control\token`; a file elsewhere is protected only as well as its folder is); `--control-write-root DIR` allows screenshots inside that folder. The protocol and its threat model are in `docs/CONTROL-CHANNEL.md`; `tools/control_client.py` is an independent client (`state`, `command`, `screenshot`, `walkthrough`, `attack`). The default renderer is glow; `cargo build -p pulse-ui --features wgpu` adds wgpu, which runs with `PULSE_RENDERER=wgpu` (and `WGPU_ADAPTER_NAME` picks its adapter by name, for example `Microsoft Basic Render Driver` for the DX12 software adapter on a machine without a GPU). Environment variables: `PULSE_NEW_FRAME=1` draws a plain repository in the look of the lab window (in progress, off by default); `PULSE_WINDOW_OFFSCREEN=1` opens the window off screen for automated runs.

One path per start (D23). Over a plain repository the window draws `pulse::view` and changes state only through `pulse::command` (D21); the keys are in `pulse::command::CATALOG` and `docs/UI-WALKTHROUGH.md`. `cargo test` at the root still tests only the core; `cargo test -p pulse-ui` tests the window headless.

## Reading the answers

- An absent thing is stated, not replaced: `present: false`, `available_in_repo: false`,
  `unavailable`. No command falls back to newer bytes.
- Findings the reader could not interpret are listed, not dropped: `problems` (records), 
  `unparsable_files` and `malformed_claims` (registry), `commits_with_unreadable_registry` (history).
- The statement of a record is read at the commit you name. A later commit cannot change a historical
  answer; `retro` shows the difference between two commits and does not edit either.
- Prose citations (`cites`) are never mixed with declared edges. A tool that read declared fields only
  would say the withdrawal of C-0012 in half-life-3 affects nothing; the repository's prose cites it once.

## Examples

```
pulse workspace /path/to/lab --no-status
pulse inbox /path/to/half-life-3
pulse retro /path/to/half-life-3 C-0012 --rev 9444f6d^
pulse registry /path/to/time-matters --history
pulse capture /path/to/half-life-3 C-0020 --state pulse-state.json
```

For a [single document](DOCUMENT-COMPARISON.md), use `solution diff FILE --map LOCAL --state RECEIPT --select FULL_KEY [--sample ID] [--prior-map OLD_LOCAL]`. The JSON report distinguishes missing inputs from unchanged text and checks whether the two sample values use the same measurement and unit.

[Search for a path](RELATIONSHIP-PATHS.md) with `solution path FILE --map LOCAL --select FROM --to TO [--direction both] [--kind measurement,evidence] [--journal FILE --at N]`. Each hop retains the original relation and traversal direction.

[Editorial commands](EDITORIAL-CLI.md) inspect an accepted candidate, record an explicit relationship to its pinned claim, correct or withdraw the relationship and query a historical sequence. These commands use the local verification database.

Use `verify migrate DB` to upgrade an existing legacy verification database before inspecting an editorial candidate. [Experiment lineage](EXPERIMENT-LINEAGE.md) uses `solution lineage FILE --map LOCAL --experiment ID [--view VIEW [--against VIEW]]`. Use a retained receipt in place of FILE with `--replay` to recalculate without a live mapping.

[Declared experiment history](EXPERIMENT-HISTORY.md) uses `solution history FILE [--map LOCAL] [--replay] --experiment ID [--run RUN-ID]`. The example pins the synthetic history, contract and dataset independently.

[Read a study inbox](INBOX-CLI.md) with `verify inbox DB --manifest FILE --map LOCAL [--study ID] [--status decision] [--offset N] [--limit N]`. Each call reads a fresh local snapshot.

Use `verify list DB` to find the task and attempt IDs, then run `verify evidence DB --task TASK --attempt ATTEMPT --receipt FILE [--store STORE_ID]` to inspect a recorded finding without a checkout. The command uses the selected attempt's finding and frozen inputs. It never picks the latest attempt implicitly. A receipt can have been saved while another sample was selected. The receipt must contain the same solution manifest and the exact archived inputs for recomputation. [Retained evidence](RETAINED-EVIDENCE.md)

The JSON response separates the recorded observation from `retained.observation`. A missing or changed archive input keeps the recorded observation visible and sets `retained.observation` to null, with diagnostics for the two inputs. The optional `--store` checks the database identity because task and attempt IDs are local to each store. A legacy store can be read with a null `store_id`, without migration. The command opens an existing database read-only and requires no local mapping. [Verification store](LOCAL-VERIFICATION.md)

[Compare recorded challenges](CHALLENGE-CLI.md) with `verify challenges DB --lab LAB --solution SOLUTION [--since FILE]`. A saved point belongs to one store and one scoped history.

[Preview a draft claim](CLAIM-DRAFTS.md) with `solution draft FILE --input JSON [--map LOCAL] [(--select KEY | --experiment ID --view NAME) --sample ID]`. Review the target and Markdown before appending `--out NEW.md --confirm DIGEST` using the returned `preview.confirmation`. Export creates an external file only.
