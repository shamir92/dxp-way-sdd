---
name: dxp-technical-design
description: Use when approved requirements and any UI design need a technical design and architecture decision.
---

# DXP technical-design

Run `dxp-spec validate <feature> --stage technical-design` before entering this stage. A BLOCK means stop and route to the earliest offending artifact.

Read `.dxp/tooling/references/workflow.md` for the shared approval and dependency contract and `.dxp/tooling/references/technical-design.md` for this stage only. Read the corresponding template from `.dxp/tooling/` when authoring an artifact. The legacy stage reference remains authoritative for domain questions; the vNext gate adds mechanical prerequisites.

A human approves the artifact and its exact input revisions. Stop at the approval request; never start the next stage in the same turn.
