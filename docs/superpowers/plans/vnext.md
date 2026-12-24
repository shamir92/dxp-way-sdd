# DXP Way vNext Implementation Plan

Goal: deliver an additive CLI and focused stage skills atop the existing method; preserve the legacy single skill and verifier.

- [x] Stage-aware validation: inspect feature artifacts, reject missing/draft/stale approval at stage boundaries, distinguish backend-only UI skip, check approval dependency digests and declared feature dependencies; test missing, stale, cycles and unrelated features.
- [x] CLI: init without overwriting, list/status/view (terminal dashboard and JSON), fingerprint, validate; test from a temporary project.
- [x] Independent verification evidence: consume a runner's per-case results, candidate revision and approved case digest; reject extras, duplicate, missing, skipped and failed mandatory results. Document trusted CI and TestPlanIt adapter boundary.
- [x] Modular skills: stage-specific entrypoints, contextual reference sections from original policy and initialization; verify installed paths and legacy compatibility.
- [x] Change grouping: expose initiative and dependency fields in dashboard; snapshot approved change on archive only after evidence and explicit candidate revision, preserve living artifacts. Full delta merge and protected review service integration require separate integration testing.
- [ ] Run full unittest suite and CLI smoke, review diff, commit branch and open PR when authenticated.

Rust port: retain the same command and evidence contract as the tested Python prototype, embed stage references, use cargo build/test and rerun the existing black-box tests against the native binary. Keep the legacy sdd-verify.py available.
