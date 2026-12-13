# Repository layout

Flat root, one product per repository. The shape below is a convention,
not a constraint the skill enforces — but the skill resolves every path
from a spec's `Targets:` field, so a spec naming a path that does not
exist is a defect.

```
docs/
  specs/
    <feature>/
      spec.md
      ui-design.md
      technical-design.md
      test-cases.md
      tech-debt.md
      reports/
        implementation.md
        test-handover.md
        verification.md
      design-evidence/
<name>/                 ← the product, e.g. lp/
  PROJECT.md            units, stack, ownership
  backend/              Go + Gin
  frontend/             Next.js (App Router)
  worker/               auxiliary unit
```

Legacy flat artifacts (`docs/specs/2026-11-01-<feature>.md`) stay valid
where they exist; migrate a feature into its folder the next time it is
edited, not as a batch.

## Units

`backend/` is required. Clients (`frontend/`) and auxiliary units
(`worker/`, `scheduler/`) are declared in `PROJECT.md`, not inferred from
folder names. A client is optional; a mobile client, when one exists, is
declared the same way.

**Units are independent.** No shared code between `backend/`, `frontend/`, and
`worker/` unless the spec says otherwise. Where that is a standing rule it
has a cost that must be paid deliberately: shared
logic is duplicated by design, so any contract change lands in every unit
that has a copy. A spec touching a duplicated contract must name every
unit it changes.

**Auxiliary units are first-class.** `worker/` is not a subdirectory of
`backend/` — it is its own module with its own build, its own config, and
its own tests. Treating it as an afterthought is how it ends up untested.

## Stack defaults

| Layer | Default | Override |
|-------|---------|----------|
| Backend | Go + Gin | state the alternative and why in the spec |
| Frontend | Next.js, App Router | prefer App Router unless the spec gives a reason not to |
| Database | PostgreSQL | state the alternative and why |

Additional technology (queue, cache, object storage, search) is chosen
per feature and **must be named in the spec's Constraints section**
with the constraint that requires it. A new dependency introduced during
implementation without a spec entry is a design change — route backward.

## When this layout stops fitting

A second backend means `<name>/` gains a sibling unit, which the flat root
already supports. A second product means a sibling of `<name>/` at the
root — also supported. What the flat root does not support is **shared
code across products**; if that need appears, that is the moment to
introduce a shared module — as an explicit migration with its own spec,
not as a quiet reorganization during unrelated work.

## PROJECT.md

Minimum viable content:

```markdown
# <name>

## Units
| Path | Kind | Stack | Owner |
|------|------|-------|-------|
| backend | api | Go 1.26 + Gin | <owner> |
| frontend | client | Next.js 16 App Router | <owner> |
| worker | auxiliary | Go 1.26 | <owner> |

## Shared contracts
Anything duplicated across units, and where each copy lives.

## Commands
Build, test, run for each unit. Name the aggregate test command first:

| Task | Command |
|------|---------|
| All tests | `make test-all` |
| backend tests | `make test` |
| worker tests | `make test-worker` |
| Start the product | `make dev` |
| Stop the product | `make stop` |

## Test suites excluded from the aggregate
Each exclusion names its command and why it is excluded. An exclusion
recorded here is a decision; an exclusion nobody wrote down is an omission.

| Suite | Command | Needs | Excluded because |
|-------|---------|-------|------------------|
| browser | `make test-e2e` | api + frontend running, `OMNI_SMTP_HOST=` | needs live services |

## Harnesses
Which levels each unit can observe, declared before test design, not
discovered after it. A level with no harness cannot be approved as covered.

| Unit | unit | integration | system | browser |
|------|------|-------------|--------|---------|
| backend | `go test` | `go test ./internal/it` | planTestIt | — |
| frontend | `vitest` | — | planTestIt | `playwright` |
```

## One command that runs every unit's tests — required at init

A repository must have **one command that runs every unit's tests** before
its first commit. This is not a convenience; it is the only thing that stops
a unit from being silently untested.

The failure mode is concrete and common. Units are independent modules, so
`go test ./...` run from one of them can never reach another. A `test-all`
that wraps only the backend reports success while the worker's entire suite
never runs — and nothing in the output says so. The target is wrong, the
build is green, and the gap is invisible until someone changes the worker.

Rules for that command:

- **Every declared unit is reachable from it.** A unit it cannot reach is a
  finding at init, not an assumption.
- **It fails if any unit fails.** No `|| true`, no continue-on-error, no
  "best effort". A target that swallows a failure is worse than no target.
- **A unit with no tests answers `no test files`.** Silence is not an
  answer; it is indistinguishable from a unit that was skipped.
- **Its description names what it actually runs.** A target called
  `test-all` that skips a unit is a lie the next reader believes.

CI should call that same aggregate command. If CI runs something narrower —
a build only, a single unit — record it in `tech-debt.md` with the trigger
that makes it urgent, because an automation nothing runs is unverified.

At init the aggregate command is the deliverable, not the individual
targets. Per-unit targets are how the aggregate is built, not how it is
verified.

## Two suites, two commands — an exclusion is recorded, never silent

A test that runs in a second and a test that needs the API, the client, and a
browser both belong to the product, and they cannot share one target: putting
the browser suite in `test-all` makes the fast loop slow and flaky, and
leaving it out makes it invisible. Both outcomes are wrong in different ways,
so the skill picks neither and requires the choice be written down.

- **`test-all` runs what needs nothing running.** Every unit reachable,
  fails if any unit fails — unchanged by this rule.
- **A suite that needs live services gets its own target**, and is named in
  `PROJECT.md` under *Test suites excluded from the aggregate*, with its
  command and the reason. `PROJECT.md` is where the exclusion is legitimate;
  anywhere else it is an omission.
- **An excluded suite is not an unreported one.** A failure there is still a
  failure, and a stage cannot claim verification from `test-all` alone while
  a UI exists — see *Harnesses*.

## A run target with no stop target is half a command

`make dev` must exist before the first commit, and `make stop` must exist with
it. The failure is not hypothetical: a stale server still holding its port
makes the next build die with `address already in use`, and every test run
against it reports on the *old* code. Four false verification results in one
session came from exactly that.

- **Kill by port, not by name.** A process tree started by `make`/`go run`
  survives `pkill <binary>` and keeps the port; the name is not the handle.
- **Take the parent with it.** A queued `make run` waiting on a readiness loop
  grabs the freed port otherwise.
- **`make help` is the default target.** The root file is an index of every
  per-unit command, not a second build system.
- **A restart target is two commands, not one new one** — `restart-x` is
  `stop-x` then `x`, and if it does anything else, it is hiding a stop that
  does not work.

## Declare the harness, or the level cannot be approved

A `system` level is defined precisely because some behaviour is only
observable in a browser. Declaring the level and then handing delivery to
tooling nobody required to exist is how a feature passes every gate while
nothing in the process can observe a rendered page — the observed case was an
API with no CORS support, 77 green tests, and a frontend that could not call
it at all.

- **`PROJECT.md` declares which levels each unit can observe**, in the
  *Harnesses* table, before `test-cases.md` is written. This is a fact about
  the repository, so it belongs here rather than discovered mid-authoring.
- **A client-bearing project declares a browser harness.** If the project has
  a unit that renders, the table names the harness that drives it. Absent
  harness at test-design time is debt with a named owner and a trigger —
  not a gap discovered when the product fails to work.
- **Which harness is the project's choice.** This skill does not know
  Playwright from Cypress and should not. It asks that the existence of *some*
  harness be a gate rather than an assumption.
