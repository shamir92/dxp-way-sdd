---
name: dxp-verify
description: Use when independently verifying a candidate revision against approved cases and recording evidence.
---

# DXP verify

Run `dxp-spec validate <feature> --stage verify` before entering this stage. A BLOCK means stop and route to the earliest offending artifact. Use a separate verifier. Run externally against the exact candidate and validate the resulting case-ID JSON using `dxp-spec verify`; a handover or comment is not a pass.

Read `.dxp/tooling/references/workflow.md` for the shared approval and dependency contract and `.dxp/tooling/references/verify.md` for this stage only. Read the corresponding template from `.dxp/tooling/` when authoring an artifact. The legacy stage reference remains authoritative for domain questions; the vNext gate adds mechanical prerequisites.

A human approves the artifact and its exact input revisions. Stop at the approval request; never start the next stage in the same turn.
