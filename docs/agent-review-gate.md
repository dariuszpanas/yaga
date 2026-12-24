# Agent review plans and receipts

Use these provider-neutral commands to describe review work for an external adapter and evaluate
its results. YAGA validates policies and receipts; it does not execute the configured agents.
The adapter is responsible for running each lens and authenticating its evidence.

For the experimental fixed Codex request/completion protocol, see the separate
[GitHub review adapter](github-review-adapter.md). That adapter cannot execute configured lens
instructions or bind outcomes to a policy digest. Neither surface is required for ordinary CI checks.

## Named lenses

One pull request can be reviewed by multiple named agents, each with a distinct lens and blocking
policy. The configuration is policy, not credentials:

```toml
[agent-review]
version = 1
required = ["correctness", "security"]
aggregation = "all-required"

[agent-review.agents.correctness]
preset = "codex"
outcome = "review"
publication = "inline"

[agent-review.agents.security]
preset = "codex"
outcome = "review"

[agent-review.agents.documentation]
preset = "docs"
outcome = "advisory"
publication = "comment"
```

Required lenses participate in the aggregate gate; advisory lenses can publish findings without
blocking it. Every lens must have a unique name, a bounded adapter preset
label, and one publication mode: `comment`, `inline`, `reaction`, `review`, or `check`. The mode describes
the intended provider output; it does not grant credentials or bypass provider capabilities.
Credentials, tokens, and provider-specific secrets stay in the trusted workflow environment.

Adapters return only the closed outcomes `passed`, `failed`, or `pending`, keyed by lens name. The
provider-neutral evaluator applies `all-required` or `any-required` to required lenses, preserves
advisory failures and pending work for reporting, and never lets an advisory lens block the gate.
Unknown lens names and outcome values are configuration errors.

Validate the policy before wiring it into a workflow:

```bash
yaga gate agent-review policy check --file .yaga.toml
yaga gate agent-review policy check --file .yaga.toml --format json
```

The JSON check report is a validation summary for wrappers and CI tooling. It contains the schema
version, `passed` status, aggregation mode, lens and required counts, required lens order, and the
matching `plan_digest`; it does not contact a provider or include credentials. Use `policy plan
--format json` when an adapter needs the provider-neutral lens items.

To inspect the exact provider-neutral work the policy describes, render its execution plan:

```bash
yaga gate agent-review policy plan --file .yaga.toml
yaga gate agent-review policy plan --file .yaga.toml --format json
yaga gate agent-review policy template --file .yaga.toml > review-results.json
yaga gate agent-review policy evaluate --file .yaga.toml --results review-results.json
yaga gate agent-review policy evaluate --file .yaga.toml --results review-results.json --format github
```

The plan preserves configuration order, marks every lens as `required` or `advisory`, and carries
the requested publication mode. Its `plan_digest` is a deterministic SHA-256 identity of the
version, aggregation, and ordered lens definitions. It does not contact an agent, resolve a preset,
or read credentials. Adapters can use the JSON document as their input and must copy its digest into
the result receipt while returning one closed outcome for each named lens.
Text plan output prints the same digest on a separate `Plan digest:` line; JSON plan output carries
it as `plan_digest`. Evaluation text, JSON, and GitHub notice output repeat the digest so CI logs
can be correlated with the exact configuration used.

When an adapter needs a result file before all providers have completed, use `policy template` to
create a complete JSON scaffold:

```bash
yaga gate agent-review policy template --file .yaga.toml > review-results.json
```

The scaffold contains the current policy version, matching `plan_digest`, and exactly one explicit
`pending` result for every configured lens in policy order. Replace each pending outcome with the
adapter's `passed`, `failed`, or `pending` result and optionally add a bounded `summary`; do not
remove lenses or edit the digest. The command is read-only and prints only JSON, so it is suitable
for a temporary handoff file or a job artifact. Evaluation still revalidates the file against the
current policy.

## Adapter integration checklist

An adapter can be implemented in any language or workflow system. Keep provider-specific execution
outside YAGA and make the YAGA boundary a small, deterministic handoff:

1. Load the trusted policy and run `policy check` before contacting a provider.
2. Render `policy plan --format json` and retain its `plan_digest` with the adapter run.
3. For each ordered lens, select the adapter named by `preset` and preserve the requested
   `outcome` and `publication` mode.
4. Correlate every provider result to the exact pull request, base SHA, head SHA, lifecycle
   boundary, and adapter request before accepting it. An uncorrelated result is `pending` or an
   operational failure, never an implicit pass.
5. Start from `policy template` or construct the same complete receipt: one result per lens, in
   any order, with the exact plan digest. Use `passed` for a completed clean lens, `failed` for a
   completed finding, and `pending` when the provider has not completed.
6. Run `policy evaluate --format github` in the publishing step. Exit `0` means the configured
   aggregation passed: every required lens for `all-required`, or at least one for `any-required`.
   Exit `1` means the aggregate failed or remains pending, and `2` means the policy, receipt,
   provider handoff, or invocation could not be validated safely.

The adapter may publish comments, inline findings, reactions, reviews, or checks while it runs,
but those provider artifacts are not the receipt itself. Keep the receipt summary short and
bounded; store detailed provider output in the provider's own bounded artifact or review surface.
Never put credentials, access tokens, or unbounded provider responses in the policy, plan, receipt,
GitHub outputs, or error text. If a lens fails before a provider result can be correlated, retain
the explicit `pending` result and report the operational cause separately rather than fabricating a
`failed` review outcome.

Treat the plan and receipt as one versioned handoff. A trusted adapter should generate the plan from
the policy, pass each ordered lens to its selected provider, preserve the lens name and requested
publication mode in its own provider work, and write one result for every plan item. If the policy
file, lens order, aggregation, preset label, outcome role, or publication mode changes,
the digest changes and the adapter must generate a new receipt before evaluation.
The result contract is deliberately small:

```json
{
  "version": 1,
  "plan_digest": "02ea06065a23a1b2baa7177f150f9f96548d3a1ee4e736437ebf037934fb5249",
  "results": [
    {"lens": "correctness", "outcome": "passed", "summary": "No findings."},
    {"lens": "security", "outcome": "passed", "summary": "No security findings."},
    {"lens": "documentation", "outcome": "failed", "summary": "The setup example is stale."}
  ]
}
```

`policy evaluate` rejects malformed, duplicate, unknown, incomplete, oversized, or plan-mismatched
results. An adapter must explicitly return `pending` when a lens has not completed; omission is an
invalid handoff rather than an implicit pending state. Evaluation applies the configured
aggregation and returns exit `0` only when all blocking policy requirements pass.
Operational and configuration failures honor the selected output format too: JSON emits the
versioned `error` document on standard error, while GitHub output emits one escaped error command.
Advisory failures remain visible without changing that exit state. Use `--format github` when the
adapter runs in a GitHub Actions step: it emits escaped error annotations for blocking failures and
pending lenses, warning annotations for advisory findings, and one bounded notice summary. The
format never prints the full untrusted result summary and keeps the same exit codes as text and
JSON.
An explicitly returned result without a summary is reported as `provider returned no summary`.

## End-to-end adapter example

The repository contains a synthetic, provider-neutral example in
[`examples/agent-review-policy.toml`](https://github.com/dariuszpanas/yaga/blob/main/examples/agent-review-policy.toml)
and its matching result receipt in
[`examples/agent-review-results.json`](https://github.com/dariuszpanas/yaga/blob/main/examples/agent-review-results.json).
Run the complete local flow from the repository root:

```bash
yaga gate agent-review policy check --file examples/agent-review-policy.toml
yaga gate agent-review policy plan \
  --file examples/agent-review-policy.toml \
  --format json
yaga gate agent-review policy evaluate \
  --file examples/agent-review-policy.toml \
  --results examples/agent-review-results.json
```

The example exits `0`: both blocking lenses passed even though the advisory documentation lens
failed. A real adapter replaces the example result file after it runs its configured lenses. It
should translate provider-specific comments, inline findings, reactions, native reviews, or check
runs into exactly one result per configured lens, preserving a short human-readable summary.
YAGA does not execute the configured preset and does not grant provider credentials;
the trusted integration owns that work and must correlate its evidence to the current pull request,
commit, lifecycle boundary, and request before writing the receipt.

Use a blocking failure to exercise CI behavior:

```json
{"version":1,"plan_digest":"02ea06065a23a1b2baa7177f150f9f96548d3a1ee4e736437ebf037934fb5249","results":[
  {"lens":"correctness","outcome":"failed","summary":"A regression is present."},
  {"lens":"security","outcome":"passed"},
  {"lens":"documentation","outcome":"passed"}
]}
```

In that case `policy evaluate` exits `1` and prints the blocking lens. Exit `2` is reserved for
malformed policy/results or an operational error, so adapters can distinguish a review finding
from a broken handoff. The result document is a bounded local interchange format, not an
authorization token or security authority by itself.

The validator requires schema version `1`, at least one required lens, unique lower-case lens names,
known outcomes (`review` or `advisory`), publication modes, and a bounded
preset label. The label is intentionally not a YAGA provider registry: an external adapter decides
which service, model, or human workflow it represents. The validator does not contact an agent or
read credentials. Run the installed `policy check`, `plan`, `template`, and `evaluate` commands in
that adapter's trusted workflow. The `check: gate` mode of the unified GitHub Action does not
accept configured policies (use `check: pr-review` for live pull-request review checks against an
`[agent-review]` policy). PR-controlled policy or receipt content must
never be used as security authority.

## Pull-request review state

To evaluate a pull request's review state directly against an `[agent-review]` policy without a
custom receipt generator, use `yaga pull-request review check` with either an offline snapshot
JSON file (`--file`) or a live GitHub pull request (`--pr`) fetched via the installed authenticated
`gh` CLI:

```bash
yaga pull-request review check --policy .yaga/agent-review-policy.toml --file pr-review-snapshot.json
yaga pull-request review check --policy .yaga/agent-review-policy.toml --pr https://github.com/OWNER/REPO/pull/123
yaga pull-request review check --policy .yaga/agent-review-policy.toml --pr 123 --repo OWNER/REPO --wait-seconds 300 --format json
yaga pull-request review check --policy .yaga/agent-review-policy.toml --triage-policy .yaga/triage-policy.toml --pr 123 --repo OWNER/REPO --submit-review both
```

When `required` only names built-in presets (`codex`, `copilot`, or `claude`), the
`[agent-review.agents]` table can be omitted entirely. Each configured lens resolves its review bot
identity from built-in presets (`codex` defaults to `chatgpt-codex-connector[bot]` with user ID
`199175422` and app ID `1144995`; `copilot` defaults to `copilot-pull-request-reviewer[bot]` with
user ID `175728472` and accepts GitHub's `Copilot` comment/reviewer login alias;
`claude` defaults to `claude[bot]`) or explicit lens keys (`bot-login`, `bot-user-id`,
`bot-app-id`, `pass-reactions`, `pending-reactions`, `check-runs`, `delay-seconds`, `wait-seconds`).
Lenses with `check-runs` also inspect head-commit check runs
(`repos/OWNER/REPO/commits/HEAD_SHA/check-runs`) and require every configured check-run to complete
with `success`, while `delay-seconds` (`0..300`) waits before fetching live `--pr` state.
`wait-seconds` (`0..600`, or `--wait-seconds 0..600` on `--pr`) polls live PR state every 15
seconds while an agent review is actively running on `head_sha` (after a 30-second startup grace
window), failing fast if no review is running so disabled automatic reviews do not hang until
timeout. Optional `--submit-review approve|request-changes|both` (default `none`, live `--pr` only
on an open non-draft PR) posts an idempotent commit-bound `APPROVE` or `REQUEST_CHANGES` review on
`head_sha` from a trusted default-branch `pull_request_target` / `workflow_run` publisher workflow (never checking
out PR code or cache) with `pull-requests: write` and the repository Actions setting
`can_approve_pull_request_reviews` ("Allow GitHub Actions to create and approve pull requests")
enabled. Positive publication requires an explicit trusted `--triage-policy`; external authors
need a configured maintainer's current-head approval with explicit boundary acknowledgment even
when automated review passes. See
[Pull-request trust triage](pull-request-triage.md) for migration, operating bounds, and merge
enforcement. Reviews, check runs, and summary
comments bound to an older commit SHA, or reactions predating the current head commit timestamp,
report `pending` (stale) and exit `1` so stale approvals never pass a new head commit.

The exact Codex `codex-review-receipt:v1` security receipt reporting that no security issues
were found is informational. It does not approve a review on its own, clear findings, or
override a running review, and it does not cause an otherwise completed clean review to fail.
Recognition requires the canonical Codex user/app identities, unchanged creation/update
timestamps, a unique current-head reviewed-commit marker, and the complete recognized receipt
structure. Edited or incomplete metadata fails closed. Findings, unknown receipt formats,
additional content, and quoted or malformed receipts receive no clean-security exception.
Comments mixing a security receipt with a review-state marker are rejected before commit
filtering, so an old receipt cannot conceal newer negative or pending review state.
Offline snapshot provenance remains the caller's responsibility. Live `--pr` collection leaves
`head_committed_at` unset rather than deriving freshness from forgeable Git commit timestamps, so
live checks always require head-bound review, summary, or check-run evidence to pass instead of
unbound PR-body reactions or unbound clean comments. Unbound bot issue comments created and last
updated at or before the latest stale older-commit review, summary, or commit-bound comment boundary
are ignored as stale even when `head_committed_at` is unset. Unedited Codex transient error comments beginning with
`Codex Review: Something went wrong.` (or `Agent Review: Something went wrong.`, without finding,
security-receipt, clean, or review-state markers) report inactive `pending` (`was unable to review`)
rather than failing permanently and clear once a strictly newer head-bound review, summary, or
check-run completes cleanly. Live `--pr` collection keeps the
30-second timeout, 64 KiB stderr bound, and 99-record per-page closed snapshot cap while allocating
tiered `gh` stdout limits: 512 KiB for single-object metadata, reactions, and writes; 8 MiB for
reviews, issue comments, and commit check-run pages; and 32 MiB for inline review-comment pages
whose GitHub REST payloads repeat up to 256 KiB `diff_hunk` strings that are discarded immediately
during normalization.

## Evidence responsibility

An external adapter must correlate results to the exact pull request, base and head commits,
named lens, adapter preset, lifecycle boundary, and request. The local receipt evaluator validates
policy identity and aggregates outcomes; it does not independently authenticate provider evidence.
PR-controlled policy or receipt content must never be treated as security authority.
