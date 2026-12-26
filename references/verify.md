### Stage 6 — verification (external)

**This skill does not run verification.** Apart from the implementer's own
unit tests, execution is done by separate tooling against a running
environment, and the results live there.

This skill's obligations end at handing over an approved, addressable set of
cases:

1. Every `TC` is linked to the `AC` it verifies — the coverage map is that
   link, and an `AC` with no `TC` is a gap
2. Every `TC` carries its `TC-<feature>-###` id and its level
3. The approved cases are **pushed to planTestIt as part of this stage**,
   not as a follow-up someone remembers later
4. `reports/test-handover.md` lists every approved `TC` the implement stage
   could not automate, with the reason and what would unblock it — the
   external runner works from this file for the cases it must pick up

What comes back from the tool is evidence, not a gate this skill enforces:

| Returned | Recorded |
|---|---|
| per-`TC` results for a revision | planTestIt |
| the run reference | linked from the feature, so "it passed" points at something openable |
| cases with no automation | a finding — an approved case that nothing executes is unverified, however green the board looks |

**A `TC` result keyed to nothing is not a result.** If a case cannot be
traced from the spec's `AC` to a `TC` id to a run in planTestIt, the chain is
broken at whichever link is missing — and a missing link is a finding, not a
pass.

The mechanics — what runs the cases, which environment, how a revision is
pinned — belong to the tooling and to whoever operates it. Do not build that
here, and do not describe it as done.
