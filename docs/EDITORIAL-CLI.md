# Record an editorial decision about a verified sample

**Status: current** · checked against the code 2026-12-27

Use a local database containing an accepted observation from the [verification workflow](LOCAL-VERIFICATION.md). Acceptance records a review of that observation. Linking it to a claim requires an explicit editor name, role and reason. The editor name is supplied by the local operator. The program does not authenticate it.

## Prepare an older verification database

`verify list` and `verify history` leave the database schema unchanged. If a v1 or v2 database lacks a persistent store ID, first run `cargo run -p pulse -- verify migrate checks.sqlite` on the intended existing verification database. This explicitly upgrades the local file. Reload tasks, history and the candidate after migration. A candidate from another independently initialized store is rejected even when the recorded commands are identical. A copied database preserves its store identity.

## Read the exact candidate

```powershell
$db = 'checks.sqlite'
$file = 'docs/examples/solution/research.solution.json'
$map = 'docs/examples/solution/local.json'
$candidate = cargo run -p pulse -- verify candidate $db --task task:q1 --attempt attempt:q1 | ConvertFrom-Json
$candidate | ConvertTo-Json -Depth 30
```

Replace the task and attempt IDs with the values from `verify list`. Check the claim, measurement or experiment, unit, threshold policy, sample, and recorded review. The example uses one latency sample and a claim about a median. A single point leaves the median unresolved.

## Link and correct

The following example uses PowerShell 7.3 or later with native argument passing. The JSON is one argument.

```powershell
$link = @{kind='link'; finding=$candidate.finding; role='inconclusive'; editor='Editor'; reason='One point cannot establish the median.'} | ConvertTo-Json -Compress -Depth 20
$first = cargo run -p pulse -- verify editorial $db --id note-1 --manifest $file --map $map --action $link | ConvertFrom-Json
$first | ConvertTo-Json -Depth 20
```

The store resolves the exact claim from the frozen check and current matching inputs. Commands cannot supply their own target statement. Roles are `supports`, `challenges`, `inconclusive` or `outside_scope`. Correct a link only when a new interpretation is warranted. For example, after checking the relevant interval, an editor could record the following.

```powershell
$fix = @{kind='correct'; head=$first.id; role='outside_scope'; editor='Editor'; reason='This sample falls outside the stated interval.'} | ConvertTo-Json -Compress
$second = cargo run -p pulse -- verify editorial $db --id note-2 --manifest $file --map $map --action $fix | ConvertFrom-Json
```

Reuse the same command ID only for a retry of the same request. The current head must match the one reviewed. After a conflict, read the current history and review the decision again. A new measurement needs its own accepted occurrence.

## Inspect or withdraw offline

```powershell
cargo run -p pulse -- verify history $db --lab lab-01 --solution sol-01 --through 1
$stop = @{kind='withdraw'; head=$second.id; editor='Editor'; reason='The interval definition needs confirmation.'} | ConvertTo-Json -Compress
cargo run -p pulse -- verify editorial $db --id note-3 --lab lab-01 --solution sol-01 --action $stop
cargo run -p pulse -- verify history $db --lab lab-01 --solution sol-01
```

A recording cut limits the history by local sequence. Omit it for all recorded events. The optional `occurred_at` field is UTC Unix time in seconds and never changes the recording order. After withdrawal the link leaves the active set. Earlier events and the original accepted observation remain inspectable. The local history is separate from the imported [review journal](REVIEW-TIME.md).

The [process test](../tests/verification_cli.rs) exercises the command sequence, idempotent retry, an injected target, a stale correction and historical reads.
