---
name: dxp-implement
description: Use only when the feature has approved specification, applicable UI, technical design and test cases.
---

# DXP implement

Run `dxp-spec validate <feature> --stage implement` before entering this stage. A BLOCK means stop and route to the earliest offending artifact. Automate approved cases and demonstrate the intended failure before implementing. Never rewrite approved expected outcomes to pass.

Read `.dxp/tooling/references/workflow.md` for the shared approval and dependency contract and `.dxp/tooling/references/implement.md` for this stage only. Read the corresponding template from `.dxp/tooling/` when authoring an artifact. The legacy stage reference remains authoritative for domain questions; the vNext gate adds mechanical prerequisites.

A human approves the artifact and its exact input revisions. Stop at the approval request; never start the next stage in the same turn.
