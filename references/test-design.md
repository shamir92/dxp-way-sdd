### Stage 4 — test design

Written to `docs/specs/<feature>/test-cases.md`. Begins only after the
technical design is approved. Consumes the spec's `AC` and the design
documents' flow and contracts; **never reads the implementation.**

The ordering enforces that: implementation has not started, so there is no
code to read. That is stronger than a rule the author could break — the
`Sources read:` line makes it auditable when the ordering is violated.

Test design is done by an **agent, approved by a human**. That works only
under one rule:

> The test-design agent may read the spec and the design. It may not read
> the implementation, the diff, the plan, or the implementing agent's
> report.

Reading the code corrupts the test: you get assertions describing what was
built rather than what was required, and the suite goes green on wrong
behavior. If test design cannot be done without reading code, that is a
**`implement → design` fallback** — the design is under-specified.

**Three coverage axes, all mandatory.**

| Axis | Unit | Source | Rule |
|---|---|---|---|
| Requirements | `AC-###` | spec | every `AC` has at least one `TC` |
| **Transitions** | one row of the flow table | design | **every transition has at least one `TC`** |
| **Levels** | `unit` / `integration` / `system` / `acceptance` | design | **every level the feature can be observed at has at least one `TC`** |

Transition coverage is a **hard gate, not a metric.** A transition is a
trigger plus an effect — exactly what a `TC` asserts — so an untested
transition is an unverified behavior, however many `AC`s are green.

An edge with no `TC` is a gap. A `TC` that traverses no edge is invented
behavior, unless it is a pure validation or authorization case with no
state change.

Why this axis matters more than `AC` coverage: `AC`s are written by the
spec author, so a branch the spec author forgot is invisible to the `AC`
axis and covered-looking. The flow table is written in design, where the
branch had to be drawn to exist at all. **The flow table is the
completeness check on the acceptance criteria.**

Consequence to accept: some transitions cannot be tested in isolation —
`provider confirms → confirmed` needs the provider. Those become
integration `TC`s with a controlled dependency. If the unit has no harness
for them, the case is **unverified, not skipped**: it is recorded in the
coverage map and handed over in `reports/test-handover.md`.

### Test levels

Every `TC` declares the level it is verified at. The level is a property of
the case, not a separate document — a feature does not get "a unit test
file" and "an acceptance test file", it gets cases that each name their
level.

| Level | Observes | Derivable from | Executed by |
|---|---|---|---|
| `acceptance` | the `AC`'s stated outcome | spec | the automation, or external tooling |
| `system` | the feature end to end, against a running environment | flow transitions, contracts | **external tooling only** — Stage 6 |
| `integration` | the unit against a real or controlled dependency | design's failure-injection points | the automation, if a harness exists |
| `unit` | one component's contract | design's component contracts | the automation |

**Unit cases split in two, and the split is what preserves independence.**

| | Authored by | Gated | Reads the implementation |
|---|---|---|---|
| **unit (contract-level)** | test design | yes | no — derived from the design's component contracts |
| **unit (internal)** | implementer | no, but **reported** | yes — mocks, private helpers, edge cases |

A contract-level unit `TC` asserts what the design already names: given a
fixture, `UserRepo.GetByEmail` returns the user for a known email. That
needs no code reading, so it stays inside the test designer's read
restriction. A unit test asserting *how* the component does it — call
counts, mock expectations, private helpers — cannot be derived from a
design, and belongs to the implementer, ungated.

The gate on contract-level unit cases exists so that unit coverage is
**auditable**. The freedom on internal unit tests exists so the implementer
is not gated on its own implementation strategy. Both are implemented by
the same agent; the difference is who authored the case and whether a human
approved it.

**A level with no `TC` is a gap, and it is recorded — not skipped.** If a
feature can be observed at a level and no case covers it, that is a row in
the coverage map saying so. If a case exists but the unit has no harness to
execute it, the case is **unverified**, and it is handed over in
`reports/test-handover.md` — see Stage 5.

Each test case records:

| Field | Purpose |
|---|---|
| `TC-<feature>-###` | stable, globally unique id — referenced by implementation and QA |
| `AC` ref | which acceptance criterion it verifies |
| Transition ref | which flow row it exercises — `from → on → to` |
| **Level** | `unit` / `integration` / `system` / `acceptance` — where it is observed |
| **Harness** | the runner that executes it, or `none` — a `none` is a handover, not a pass |
| Scenario | one behavior, named plainly |
| Preconditions | state before the test |
| Input | exact values |
| Steps | what is done |
| Expected result | the assertion |
| Expected HTTP status | if there is an API surface |
| Expected database state | if state changes |
| Expected side effects | credit applied, event emitted, nothing otherwise |

Required scenario categories — every feature covers all that apply:

1. Happy path
2. Negative (invalid input, wrong auth, missing permission)
3. Boundary (zero, max, off-by-one, empty)
4. Validation (rejected vs. accepted, and what the error says)
5. Business rules (each `AC` has at least one)
6. Authorization (a user cannot act on another user's resource)
7. Concurrency (two identical requests, one wins)
8. Integration failure (dependency down, timeout, malformed response)
9. Retry and recovery (safe to repeat, keyed by what)
10. Regression risk (what could this break that tests don't cover)

**Test cases may not be edited to make an implementation pass.** A failing
`TC` means the implementation is wrong, or the `TC` is wrong — and if the
`TC` is wrong, the correction is re-approved by a human like any other.

**Ambiguity is reported, not resolved.** A test designer that cannot
determine expected behavior from the spec and design records an open
question. It does not invent a plausible answer.

### Test case identity

`TC` ids are **globally unique**, not per file: `TC-<feature>-001`, e.g.
`TC-payment-004`. Per-file ids collide the moment a second file exists, and
retrofitting a prefix across hundreds of cases is a migration nobody does.

Also fixed at authoring time:

- **Status is per `TC`.** The file-level `Status:` describes the set; an
  individual case carries its own, so one disputed case does not block
  forty approved ones.
- **Every automation is named after its `TC`** — `TestTC_payment_004`, or a
  `// TC-payment-004` comment where a name would be unwieldy. This is what
  lets a script answer "is this case automated?" without reading prose.

### Execution is a separate skill

This skill defines **what must exist and who approves it**. It does not run
anything.

Running the cases, collecting evidence, seeding fixtures, and reporting
pass/fail belong to a separate test-runner skill. The contract between them:

- The runner **reads** the approved test-case file
- The runner **writes a separate evidence report** — results are never
  written back into the approved test-case file, because editing a
  approved artifact silently invalidates its approval — the body hash no
  longer matches the revision named in its status line
- The runner reports per-`TC` results keyed by the ids above

Keeping them apart means a broken runner cannot invalidate an approved
spec, and a rejected `TC` cannot block a test run.

### Test case status

Test cases use the same four values as every gated artifact. What is
specific to this stage is where each failure state routes:

| Status | Routes to |
|---|---|
| `rejected` — the cases are wrong (invented scenarios, expectations that don't follow from spec or design) | `test design → design`, or `→ spec` if the trace itself is bad |
| `disagree` — the cases are right, the behavior is disputed | **`spec`** — and this invalidates the spec approval |

`rejected` blames the test author. `disagree` blames the requirement.
They need different people, different files, and different follow-up.

Implementation begins only when all four status values above resolve to
`approved`.
