# DXP Way SDD vNext (foundation)

DXP Way retains its human-governed spec → UI (when required) → technical design → test design → implement → independent verification method. The vNext CLI and entrypoints are additive; existing projects can still use the original skill and advisory verifier. No automatic approval, merge or release.

## Installation

Clone the repository (or update your existing copy):

```sh
git clone https://github.com/shamir92/dxp-way-sdd.git .agents/skills/spec-driven-development
cargo install --path .agents/skills/spec-driven-development --locked
dxp-spec init
dxp-spec view
```

The installer creates docs/specs and docs/changes, copies embedded templates and stage references into .dxp/tooling, and installs stage skills under .agents/skills. Run from the project root. Existing files are not overwritten; upgrade by reviewing and replacing the installed version deliberately. Restart the coding assistant if needed for skill discovery. Rust CLI distributed as a native binary; Python is only needed for the legacy verifier and the black-box test harness.

| Skill | Purpose |
|---|---|
| dxp-explore | Questions, scope and decomposing independently testable capabilities; no code |
| dxp-spec | Business behavior and observable acceptance criteria |
| dxp-ui-design | Human designer handoff and actual MCP canvas |
| dxp-technical-design | Options, architecture and technical contract |
| dxp-test-design | Independent cases from approved inputs only |
| dxp-implement | Build and test against already-approved cases |
| dxp-verify | Independent runner evidence for a specific candidate |

Each stage loads its own reference and a shared contract, not the entire legacy skill. If an exception occurs, load the detailed governance reference on demand. Markdown remains the source of truth.

## CLI

```sh
dxp-spec list
dxp-spec status billing
dxp-spec status --json
dxp-spec view                      # select a feature interactively in a terminal
dxp-spec validate billing --stage implement
dxp-spec fingerprint docs/specs/billing/spec.md
```

The dashboard reports each feature, initiative, dependencies, next gate, blockers, body approval state and verification state. JSON output is suitable for automation; a verification state is never implied by a checkbox or implementation report.

The validator is stage-aware. A draft is fine at the spec stage. Later stages require preceding artifacts, valid human-recorded status and body hashes, declared targets, and UI surfaces for client features. Missing, rejected, disputed, stale or malformed predecessors block. A draft has no authority to implement. The legacy verifier remains a parallel conformance check for budgets, categories and traceability; the vNext validator is not a replacement for human semantic review.

### Approval and dependencies

Use the existing Status line format. New artifacts also record full SHA-256 inputs in the body **before human approval**, using the output of dxp-spec fingerprint. For example:

```text
Status: draft
Inputs: spec.md@<64 hex characters>, technical-design.md@<64 hex characters>
```

For a backend-only feature, technical-design.md declares spec.md; test-cases.md declares spec.md and technical-design.md. For a UI feature, include ui-design.md as a preceding input for technical design/tests. Each artifact names every preceding artifact and declared dependency spec. If an input changes, affected approvals must be reviewed; the validator never changes a Status line or auto-approves. Existing legacy records without Inputs require explicit migration and reapproval before vNext implementation.

A content hash detects changed material, not a real human's identity. Run the validator in protected CI, tie review to the candidate commit, and configure CODEOWNERS/required review so a coding agent cannot grant approval by rewriting markdown. The CLI does not provision GitHub branch protection or authenticate the reviewer.

## Multiple specs and initiatives

One current folder per capability, e.g. docs/specs/billing. Optional feature.json stores coordination metadata, not a second spec:

```json
{"initiative":"subscriptions","depends_on":["pricing"]}
```

For a dependent spec, add the current approved pricing/spec.md fingerprint as Inputs: pricing/spec.md@<full hash>. Include that input in later artifacts too. Missing dependencies, stale dependency revisions and cycles block only the affected workstream. Once the prerequisite spec is approved, independent work can proceed in parallel. A shared change uses one branch/PR and initiative ID; Git holds the proposed delta and the approved capability histories. Use separate branches for concurrent changes that touch the same capability; normal Git conflict resolution and human reapproval remain required. A semantic ADDED/MODIFIED/REMOVED delta-merger is not implemented in this version.

## Independent verification

The external runner supplies exact case IDs from approved test-cases.md headings, the full candidate Git commit, the canonical test-case digest and run reference. The result format is deliberately small:

```json
{
  "feature": "billing",
  "revision": "<40-character commit hash>",
  "test_cases_sha256": "<64-character dxp-spec fingerprint>",
  "run_url": "https://test-management.example/runs/123",
  "results": [
    {"id": "TC-billing-001", "status": "passed"},
    {"id": "TC-billing-002", "status": "passed"}
  ]
}
```

A trusted independent TestPlanIt/CI adapter exports this format; do not read results from agent-authored claims. Sync approved cases with TestPlanIt when the human approves; preserve their exact steps and expected results, and map the returned results by TC ID only. TestPlanIt credentials, deployment, API-specific binding, protected runner policies and real role isolation are project/operator responsibilities, not simulated by this CLI.

```sh
dxp-spec verify billing --revision "$(git rev-parse HEAD)" --results results/billing.json
dxp-spec view --revision "$(git rev-parse HEAD)" --results-dir results/
# Or invoke a trusted runner directly, with no shell expansion by the CLI:
dxp-spec verify billing --revision "$(git rev-parse HEAD)" --runner python3 independent_runner.py
```

The explicit runner command runs with the project as its working directory and receives DXP_FEATURE, DXP_REVISION, DXP_CASES_SHA256 and a fresh DXP_RESULT_PATH. Nonzero exit or absence of valid output blocks. A separate CI/container is required to constrain the runner and enforce verifier independence. The command rejects missing, unexpected, duplicate, skipped, failed, stale or mismatched results; all approved cases must pass. This first version intentionally has no waiver flag: an authorized waiver mechanism must be designed and reviewed before adding any bypass.

To snapshot an initiative after verification, provide one result file per member:

```sh
dxp-spec archive subscriptions --revision "$(git rev-parse HEAD)" --results-dir results/
```

Archive preflights every member, then creates a new docs/changes/archive/<initiative>/ directory containing read-only-by-convention copies of artifacts and a manifest with candidate revision, artifact file digests and external run references. It does not alter living specs, overwrite an existing archive or merge a branch. Choose a fresh initiative ID for the next change. The archive operation is not a deployment or release approval.

## Scope and follow-up

This foundation adds modular entrypoints, local CLI/dashboard, explicit dependencies, revision-aware gates, runner result checks and non-destructive archive. It does not claim to be a finished production harness. Next: protected approval integration and a genuine external TestPlanIt runner; validate coverage maps and transition completeness mechanically; add selective finer-grained input mapping, conflict-aware semantic delta merging, explicit approved risk profiles and waiver policies; exercise the skills under agent pressure scenarios. Keep the original trivial-change and spike rules; do not create a new auto-bypass in the CLI.

## Verify the framework

```sh
cargo build --locked
cargo test --locked
python3 -m unittest discover -s tests -v
./target/debug/dxp-spec --help
```
