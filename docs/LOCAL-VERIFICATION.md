# From a selected measurement to a local decision

**Status: current** · checked against the code 2026-12-27

The solution window and CLI share a local verification store. This is a deterministic check of a **single sample** against the declared threshold. It does not evaluate a claim about a median, replicate an experiment or ask an external provider to do work.

## Walkthrough

Run from the PULSE root in PowerShell. Use [the demo manifest](examples/solution/research.solution.json) and [mapping](examples/solution/local.json). The generated folder contains the SQLite store, snapshot and its retained inputs.

```powershell
$work = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))
$db = Join-Path $work 'checks.sqlite'
$receipt = Join-Path $work 'sample.json'
$manifest = 'docs/examples/solution/research.solution.json'
$map = 'docs/examples/solution/local.json'
$key = 'lab-01/latency/papers/claims/C-0013.md'
cargo run -p pulse -- solution capture $manifest --map $map --state $receipt --keep --select $key --sample A-02
$queued = cargo run -p pulse -- verify queue $db --id q1 --actor analyst --receipt $receipt --map $map | ConvertFrom-Json
$target = @('--task', $queued.task, '--attempt', $queued.attempt)
cargo run -p pulse -- verify run $db --id r1 @target
$proposal = cargo run -p pulse -- verify propose $db --id p1 @target --actor analyst | ConvertFrom-Json
cargo run -p pulse -- verify accept $db --id a1 @target --finding $proposal.finding.id --actor reviewer --reason 'Checked the pinned sample and unit'
cargo run -p pulse -- verify list $db
```

The observation is 18.4 ms, at or below 20 ms. Inspect the observation before making the proposal. Accept and dismiss are distinct editorial choices. To dismiss, substitute `dismiss` for `accept` with a reason. From the CLI, `accept` and `dismiss` can also record what the reviewer declares: `--reviewed` (a comma-separated list of `raw_data`, `analysis`, `interpretation`), `--meaning` (`reviewed`, `approved` or `authored`) and `--result` (`no_issues_found`, or `issues_found` together with `--issue TEXT`). The window's review page asks for the same declaration. PULSE stores it and does not verify it.

Run `verify retry $db --id t2 @target --actor analyst` to request a new attempt on the same frozen inputs after closing the previous attempt. Use the returned attempt ID for subsequent actions.

The user supplies an idempotency key with each command. Repeat a request using the same ID and exact action to recover the prior result after an interrupted reply. A conflicting payload or stale attempt is rejected. The queue operation needs the receipt and matching inputs when issued. Once queued, executing the comparison uses the frozen target stored in SQLite. A missing measurement produces an unavailable observation. No finding can be proposed from it.

## Window

Select a measurement in a document, open **Checks**, enter an SQLite path outside mapped sources and your name. Queue the sample, run the check, propose a finding and explicitly assess it with a reason. Load tasks from the same database after a restart. The UI filters tasks by lab and solution. The CLI lists all tasks in the specified local database. A mismatched input cannot navigate to a substitute sample. If a file-backed manifest changes on disk, the window asks you to reopen it before queuing a new sample or applying a handoff action. F5 reloads that manifest. A previously queued check can still run against its frozen target. A temporary manifest preview and a reopened receipt can also queue a sample from the inputs shown.

## Boundaries

Keep the database on a local disk, outside all research folders, manifests, mapping files and retained inventories. Its parent directory must already exist. When a mapping is supplied, the CLI and window reject a database or SQLite sidecar under those source roots, including paths through resolved directory aliases. They also protect the receipt and its `.files` directory when queuing from a capture. Use `--map` on `verify queue` to apply the checks to known source locations. An offline receipt without a mapping has portable pins and retained bytes but contains no local source paths. Existing frozen-task operations take the database path alone. Keep that file in its original external location.

The database contains named actors and frozen data. Treat it and its sidecars as private research material. SQLite provides local transactions, not user authentication. The location check follows existing aliases but has no knowledge of unlisted roots or other hard links to the same file. It runs before opening SQLite and assumes ordinary local filesystem use. Read-only list, receive and audit operations open the store without migrating it. SQLite is bundled so no external database service is required. The application marker and schema version guard against adopting unrelated databases. An observation, proposal and decision remain separately addressable under each attempt. The [acceptance matrix](ACCEPTANCE.md) also requires interrupted-write and multi-client testing.

## Optional local handoff

The following PowerShell 7.3+ example continues the previous walkthrough in the same shell. Both studies share a local database. No agent or external recipient is contacted. Inspect the proposal and its exact destination before running the approval and delivery steps.

~~~powershell
$scope = @('--manifest', $manifest, '--map', $map)
function Invoke-PulseStudyAction($id, $action) {
    $body = ConvertTo-Json $action -Compress -Depth 10
    cargo run -p pulse -- verify handoff $db @scope --id $id --action $body | ConvertFrom-Json
}
Invoke-PulseStudyAction enable @{kind='set_enabled'; enabled=$true; actor='owner'}
$transfer = Invoke-PulseStudyAction share @{
    kind='propose'
    task=$queued.task
    attempt=$queued.attempt
    recipient='replication'
    purpose='Check timing independently'
    author='analyst'
}
$item = $transfer.handoff
cargo run -p pulse -- verify audit $db --id $item
~~~

Approval authorizes one transfer of the specific proposal under the current policy generation. A different manifest, changed source or disabled policy prevents delivery. A user can decline to proceed at this point.

~~~powershell
$permit = Invoke-PulseStudyAction review @{kind='approve'; handoff=$item; reviewer='reviewer'}
Invoke-PulseStudyAction send @{kind='deliver'; handoff=$item; approval=$permit.approval.id; actor='owner'}
$received = cargo run -p pulse -- verify receive $db @scope --id $item --recipient replication | ConvertFrom-Json
Invoke-PulseStudyAction reply @{
    kind='respond'
    handoff=$item
    recipient=$received.recipient
    decision='request_verification'
    actor='replicator'
    reason='Need independent input'
}
cargo run -p pulse -- verify audit $db --id $item
~~~

Responses are `dismiss`, `defer` or `request_verification`. The last choice records a request. Running another check needs a separate explicit action. Disabling transfers blocks new sharing and invalidates outstanding approvals. A delivered item stays readable and answerable until withdrawal. A `withdraw` action takes `handoff`, `actor` and `reason`. The audit command shows historical records including withdrawn ones. Anyone with direct database access can inspect all local data. Actor names describe the workflow and provide no authentication.

## Follow a handoff after restart

Open the same solution, choose **Checks**, enter the database path and use **Load tasks**. Under **Local handoffs** load the history and expand **Decision trail** for the relevant transfer. Its task, attempt, assessment, route and reason belong to that transfer, including when a later retry exists. **Open recipient study** requires the recorded solution revision. **Open handoff sample** requires the exact source document, measurement and sample. Back returns to the previous study in a single step. A missing original remains visible as a diagnostic, with no link to a replacement.

The Windows [two-process test](../ui/tests/solution_journey.rs) exercises these controls against a temporary SQLite file. Run `cargo test -p pulse-ui --test solution_journey`. Its ignored helper is launched explicitly from the parent test. The parent verifies the actual agent-independent result, including one accepted observation of A-02 at 18.4 ms, the purpose, pinned recipient, response, unchanged attempt and byte-equivalent serialized task and handoff records after reopening. This is a local headless egui test. It does not measure a person's ability to discover controls or authenticate either operator.

## Local claim decisions

Schema version 3 adds the [editorial stream](EDITORIAL-DESIGN.md). A writable open migrates supported earlier stores. The first assessment that carries a review declaration raises the store to version 4, which older builds refuse. Read-only inspection leaves their schema intact. The [CLI](EDITORIAL-CLI.md) and [window](../ui/src/solution/editorial.rs) preserve the distinction between an accepted check and an editor's assessment. A retry preserves the earlier accepted occurrence. An active link can be corrected or withdrawn only against its exact head. Each head includes the identity of its store.

The window loads a complete task snapshot, indexes task and attempt IDs for selection, and renders 40 rows per page. Its presentation cache uses the immutable workspace identity and frozen input hash. Action handlers revalidate their inputs. Changing the database path clears pending notes and proposals. Reload after replacing a file in place. The earlier assessment is still inspectable when source data have changed, but navigation requires a matching sample.
