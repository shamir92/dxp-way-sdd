---
name: dxp-test-design
description: Use before implementation to independently design test cases from approved spec and design artifacts.
---

# DXP test-design

Run `dxp-spec validate <feature> --stage test-design` before entering this stage. A BLOCK means stop and route to the earliest offending artifact. Read only approved specification and designs; do not read code, diffs, plans or implementation reports. Use a fresh restricted workspace.

Read `.dxp/tooling/references/workflow.md` for the shared approval and dependency contract and `.dxp/tooling/references/test-design.md` for this stage only. Read the corresponding template from `.dxp/tooling/` when authoring an artifact. The legacy stage reference remains authoritative for domain questions; the vNext gate adds mechanical prerequisites.

A human approves the artifact and its exact input revisions. Stop at the approval request; never start the next stage in the same turn.
