---
name: dxp-ui-design
description: Use after human spec approval and designer canvas handoff when a feature has a UI surface.
---

# DXP ui-design

Run `dxp-spec validate <feature> --stage ui-design` before entering this stage. A BLOCK means stop and route to the earliest offending artifact. Confirm the separate human-to-designer handoff; open the real canvas by MCP, never invent screens.

Read `.dxp/tooling/references/workflow.md` for the shared approval and dependency contract and `.dxp/tooling/references/ui-design.md` for this stage only. Read the corresponding template from `.dxp/tooling/` when authoring an artifact. The legacy stage reference remains authoritative for domain questions; the vNext gate adds mechanical prerequisites.

A human approves the artifact and its exact input revisions. Stop at the approval request; never start the next stage in the same turn.
