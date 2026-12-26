---
name: dxp-spec
description: Use when drafting or revising a feature specification and seeking business-owner approval.
---

# DXP spec

Run `dxp-spec validate <feature> --stage spec` before entering this stage. A BLOCK means stop and route to the earliest offending artifact. Create the feature folder if it does not yet exist; do not mark an artifact approved yourself.

Read `.dxp/tooling/references/workflow.md` for the shared approval and dependency contract and `.dxp/tooling/references/spec.md` for this stage only. Read the corresponding template from `.dxp/tooling/` when authoring an artifact. The legacy stage reference remains authoritative for domain questions; the vNext gate adds mechanical prerequisites.

A human approves the artifact and its exact input revisions. Stop at the approval request; never start the next stage in the same turn.
