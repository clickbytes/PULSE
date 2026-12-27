# Local experiment handoffs

**Status: current** · checked against the code 2026-12-27

A verified experiment sample can be proposed to another study in the same solution after a reviewer explicitly accepts its finding. An experiment uses the `propose_experiment` action. It requires the exact recipient endpoint, including its study key and solution manifest revision. The existing `propose` action continues to address document measurements.

The delivered payload contains the signed value, unit, threshold, comparison policy, view coverage counts, scoped sample identity, claim and dataset revisions, input and artifact digests, and finding and assessment IDs. The handoff records the exact task and attempt. The experiment payload omits raw CSV cells, local file paths, claim text, and assessment reasoning. It remains linked to the recorded attempt when a newer verification attempt is added.

## Local workflow

1. Complete [an experiment check](EXPERIMENT-CHECKS.md), propose a finding, and record its acceptance in the local verification database.
2. Enable local transfers. `--action` takes the JSON text itself, not a file path. Here `$database` is the database of the check.

```powershell
$file = 'docs/examples/experiments/research.solution.json'
$map = 'docs/examples/experiments/local.json'
cargo run -p pulse -- verify handoff $database --manifest $file --map $map --id enable-1 --action '{"kind":"set_enabled","enabled":true,"actor":"Researcher"}'
```

Then use the accepted task and attempt IDs with `verify handoff --action`. For the example solution, an action addressed to SYNAPSE has this shape.

```json
{
  "kind": "propose_experiment",
  "task": "task:seed-queue",
  "attempt": "attempt:seed-queue",
  "recipient": {
    "kind": "study",
    "key": "demo/rule-comparison/synapse",
    "revision": "<exact manifest hash shown by solution inspect>"
  },
  "purpose": "Inspect the captured signed SEED residual.",
  "author": "Researcher"
}
```

3. Review the payload, approve the proposal, then deliver locally with the approval ID. The recipient can request verification, defer, or dismiss. A response records a decision in the audit history. Any later verification requires its own explicit action.
4. Withdraw the handoff to revoke recipient access. The local operator can still audit its exact original attempt and recorded response.

Proposal, approval, and delivery recheck the experiment inputs and latest accepted attempt. Approval and delivery also check the recipient endpoint and the policy generation. Turning the policy off and back on invalidates pending approvals from the earlier generation. A delivered result remains historical evidence and can be read at the exact recipient revision while its route remains valid.

Experiments have a direct sender-to-recipient route. The experiment action has no forwarding operation. Reusing an exact command ID returns its recorded outcome, while reusing that ID with a different request fails. An existing finding, recipient, and purpose cannot create another delivery through a different command ID.

The exchange takes place in the local SQLite store. Endpoint checks bind operations to a study and revision under the trusted local operator model. External delivery and account authentication remain outside this workflow.

```powershell
rtk proxy cargo test --offline -p pulse --test verification_experiment_handoff --test verification_handoff --test verification_experiment --test verification_cli -- --test-threads=1
```

In the solution window, choose **More → Checks**, load the verification tasks, enter your operator name, expand **Local handoffs** and load its history. Enable transfers explicitly, enter the purpose, choose another research study and use **Draft experiment handoff** for an accepted attempt. Inspect the rule and exact payload before approving. Delivery is a separate action. Use **Decision trail** then **Open handoff sample** to restore the exact experiment view when its inputs still match. The [window test](../ui/src/solution/exchange/tests.rs) exercises this path at 640 × 560.
