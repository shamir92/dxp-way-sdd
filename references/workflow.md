# DXP modular workflow: shared contract

- Capability folders under docs/specs contain the same six governed artifact/report types as legacy DXP. Editing a behavior changes the current draft on a branch; only reviewed revisions become the baseline.
- A feature progresses through spec, optional UI design, technical design, tests, implementation, independent verification. A later error routes to its earliest cause. Preserve approvals that are still valid; never silently change an approved decision.
- Human approval names the reviewer, UTC date, and body SHA-256; the body excludes the Status line and History. Use the fingerprint command to compute the body digest; never approve on behalf of a reviewer. A digest proves content integrity, not identity: protected Git review and trusted CI are required.
- Each downstream artifact carries an Inputs line naming all required preceding artifact digests. Dependency specs appear as feature/spec.md@digest as well. A changed input blocks dependent stages until reviewed. Independent features proceed separately.
- If a screen is required, spec approval alone does not authorize UI creation; stop for designer canvas handoff. No UI is required for backend-only features.
- Test designers see only approved spec and designs. Implementers may build and test but cannot independently verify themselves. External runner evidence needs exact candidate revision, case artifact digest, result per approved case ID, and a run reference.
- Do not claim release readiness from planning approval, implementation reports or case IDs found in source. Do not treat skipped tests or handover rows as passed.
- For detailed exceptional and backward routing rules read governance.md when the rule is in dispute.
