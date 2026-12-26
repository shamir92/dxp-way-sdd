### Stage 5 — implement

The whole feature written to the approved technical design, satisfying the
approved test cases. **This stage's exit condition is "every layer the design
names is built, every drawn screen state exists, the implementer's own tests
pass, a deployable candidate exists" — not "verified."** Verification runs on
a deployed environment, in the next stage.

**One stage, one sweep — every layer the design names.** The approved design
is a single deliverable with several layers, not a sequence of deliveries.
Backend, frontend, workers, jobs, queues, webhook consumers, migrations,
configuration, and the cross-module surfaces (a block on another feature's
page that shows this feature's data) are all built in the same stage, in the
same pass. Implementing the backend and stopping to report is not a partial
delivery — it is this stage, unfinished.

**The design's own tables are the checklist.** Every row of
`technical-design.md` § Architecture names a unit and a change: each is a
build target. Every row of `ui-design.md` § States with a prototype node is a
screen state at a width: each is a build target. A row left unbuilt is listed
under `Not done` in `reports/implementation.md` with the specific reason — a
design gap, a dependency that does not exist, an unbuilt module — never
dropped and never left ambiguous.

**Layers are not gates.** There is no approval between the backend and the
frontend, no "should I continue with the UI?" pause inside Stage 5, and no
second pass for the worker. The only pauses are the halting conditions below.
Do not stop a sweep to ask permission for work the approved design already
contains.

**A layer that cannot be built is a finding, not a hidden deferral.** If the
design names a worker whose trigger does not exist, or a surface whose route
is not in the repository, that is a design gap routed backward and written
down — not "noted for later."

Five deliverables, and they are not interchangeable:

| Deliverable | Source | Gated |
|---|---|---|
| **The whole build** — every layer the design names, every drawn UI state at its width, in one sweep | `technical-design.md` § Architecture and `ui-design.md` § States | yes, before claiming completion |
| **`TC` automations** — contract-level unit, integration, acceptance | the approved test cases, one per `TC-<feature>-###` | yes, by test design approval |
| **Internal unit tests** | the implementer's own judgment — mocks, private helpers, edge cases | no, but **reported** in `reports/implementation.md` |
| **`reports/test-handover.md`** | every approved `TC` this stage could not implement | yes, before claiming completion |
| **Evidence** | the command run and its output; the UI state-coverage table with per-state capture evidence | yes, before claiming completion |

Both unit kinds are implemented by the implementer. The difference is
authorship and gating, not who writes the code: contract-level cases come
from the approved test design, internal ones from the implementer's own
judgment. Internal unit tests are ungated but **not invisible** — the
implementation report states what they cover, so a reviewer can see whether
the implementer wrote any at all.

Rules:

- Write tests before or alongside code; never after, to match what was written
- Do not weaken an approved expectation to make an implementation pass
- Do not silently change an approved requirement — route backward instead
- Follow the repository's existing conventions and architecture
- Every approved `TC` maps to **exactly one** automation, named by its id
- Every flow transition has an automation — the coverage map has no empty row
- Build every layer the design names in the same sweep — never stop after the backend
- Build every drawn UI state at the width its row declares, and compare it against its node
- A layer or state that cannot be built is recorded under `Not done` with its reason; it is not silently dropped

**The `TC` automation must fail before the feature exists.** Automate the
`TC`, run it, watch it fail for the right reason, then implement. If a
`TC` cannot be made to fail, it is not testing the behavior — either the
behavior already existed (re-check the `TC`), or the automation is
vacuous. `git stash` the implementation to prove it if needed.

This is not optional ceremony. An implementer who automates the `TC`s
decides whether the automation is faithful, and an assertion written to
pass will pass. The RED step is the only cheap check that the automation
is connected to the behavior rather than to the implementation.

**Report executed evidence, never conclusions.** The completion claim is
the command and its output, not "tests pass." A stage whose evidence is a
sentence is a stage nobody verified.

**Five artifacts bind this stage, and none of them alone.** Read the
approved **spec**, the **prototype** (`docs/<name>.pen`, or Figma), the
**`ui-design.md`**, the **`technical-design.md`**, and the **test cases**
before writing code. Each is the authority for a different fact kind
(§ *Truth and authority*), so a stage that consults one of them is not
implementing the feature — it is implementing that document's idea of the
feature:

| Artifact | What it is the ONLY authority for | What it cannot tell you |
|---|---|---|
| spec (approved) | behavior, scope, the `DIV-###` ledger | how anything looks |
| prototype (canvas) | **layout composition** — panes, order, emphasis, what sits beside what | whether the behavior is right |
| `ui-design.md` | which states exist, their node ids, which transition lands on which state | layout: it deliberately does not describe the screen |
| `technical-design.md` | contracts, schema, endpoints, layering | what the screen shows |
| test cases | what "satisfied" is checked as | anything none of them covers |

**The prototype is a source you must open, not a file you can recall.** A
text node in `ui-design.md` is a *reference* — the sentence and the node id
it came from. It is not the layout. **Copying the words out of the frames is
not reading the frames**: a screen whose copy matches the canvas and whose
shape does not has still failed this stage. Open the frame, walk its
children, and check the composition and the measurements — pane widths, what
sits beside what, what the phone width drops — before writing markup. An
implementation you can describe from the spec's flow alone is a screen
nobody drew.

**The failure mode this prevents is invisible to your tests.** Copy is easy
to lift; layout is not. A single-column page carrying the canvas's exact
sentences passes every assertion the test cases can make of it, because
they assert behavior — and the difference is only visible to a person
opening both windows. **If a deliverable has a screen, its evidence includes
that screen compared against the frame**, at both widths the spec declares;
"tests pass, tsc clean" is evidence about the code and nothing about the
screen.

#### The UI is built to 100%, not approximated

`ui-design.md` § States is the definition of the UI's scope. **Every row with
a prototype node is a state to build, at the width on its row.** One row is
one screen state; desktop and phone rows of the same state are two builds,
not one responsive guess. A drawn state with no build is the feature
unfinished.

Four failure modes are what "UI slop" means in practice, and each one passes
every test:

| Slop | What it looks like | What it should have been |
|---|---|---|
| Missing chrome | the screen exists but the sub-nav, tabs, counters, helper line, icons or empty state the frame draws are absent | every visible element in the frame exists |
| Invented chrome | a button, banner or control the frame never drew, added because it "makes sense" | the composition the frame draws, with the addition recorded as a deviation |
| Approximated layout | a generic flex-wrap grid where the frame dimensioned the columns, or a card that is close enough in spirit but not in measure | the frame's child order, widths, alignment, spacing, type scale and colour |
| Unreached state | the dialog exists but no trigger opens it, or the state needs seed data so it was never opened at all | the state reachable in the running app and driven to at its width |

The rule: **open the frame and walk its children at build time, then copy the
measurements.** The frame is the only authority for layout composition —
child order, pane widths, alignment, emphasis, type, colour and every visible
element. A row in `ui-design.md` gives you the state's name and node id, not
the screen. "It looks close" is not a finding either: hold the frame and the
built screen side by side at the same width and fix the difference.

**Look at the built screen at every width before claiming the UI is done.**
Run the app, drive to the state, capture it at the declared width, and read
the capture against the frame. Type checking, tests and a successful build
are evidence about the code and none about the screen. This includes states
that need particular data: seed it — do not wave the state off as
unreachable. "I couldn't get to it" means the UI walk is unfinished.

**Record the walk as a state-coverage table in `reports/implementation.md`:**
one row per `ui-design.md` § States row — state id, width, node id, where it
is built, the evidence (frame opened, screen captured and compared), or `not
built` with the specific reason. The UI's exit condition is: no drawn state
row is missing from this table, and none is marked built without evidence. A
state that `ui-design.md` records as `not drawn` has no build target — do not
invent the screen to fill the table.

Implementation strategy is free. Rules, task order, and file decomposition
are the implementer's choice.

**If a unit has no test runner, record it as a finding — not a halt.** A
`TC` that cannot be automated because the unit has no harness is unverified,
not passed. Record it and let it travel with the feature; do not work around
it by leaving the `TC` unautomated, and do not stop the stage on it.

### `reports/test-handover.md` — what this stage could not implement

Every approved `TC` the implementer did not automate is listed here, with
the reason and what would unblock it. This is the bridge to Stage 6: the
external runner reads it to know which cases it must pick up, and a reviewer
reads it to know which approved requirements are currently unverified.

| Column | Records |
|---|---|
| `TC` | the case id |
| Level | `unit` / `integration` / `system` / `acceptance` |
| Category | one of the four values below — **not free text** |
| Why not implemented | one sentence naming the specific missing thing |
| Unblocked by | the harness, environment, or feature that would make it automatable |

**The category is a closed set.** A single undifferentiated reason collapses
three different situations into one word, and a reviewer cannot then tell
legitimate sequencing from an omission the same team could fix today:

| Category | Means | Whose problem |
|---|---|---|
| `missing-module` | the case needs a feature nobody has built yet | legitimate sequencing |
| `missing-harness` | no runner exists for the level — nobody has set it up | **an omission** |
| `missing-environment` | no deployed or seeded environment exists to run it in | infrastructure |
| `not-observable` | the behaviour cannot be observed from outside at all | a design finding — route to `technical-design` |

`missing-module` is the only category that is expected to age out on its own.
The other three name something nobody currently owns, and a handover holding
more than one of them is the signal to close them rather than keep filing.

Rules:

- **A case in this file is unverified, not passed.** The handover is a
  finding with a home, not a way to close a row.
- **`system`-level cases always land here.** This skill does not run
  anything against a running environment; that is Stage 6, external. The
  test design writes them, the implementer cannot execute them, and the
  handover is where they wait.
- **A `missing-harness` row is not the implementer's excuse.** A browser
  suite is a harness the project can build; recording it as `missing-harness`
  makes the omission *visible*, not *acceptable*. See `repo-layout.md`
  § *Declare the harness, or the level cannot be approved*.
- **"Cannot be tested" is a claim that must name the instrument.** A `TC`
  recorded as unverifiable without naming the harness it would need, the
  environment it would need, or the information it cannot observe is a
  finding against the author, not a completed handover row. An absence claim
  is exactly the kind of claim this skill exists to distrust — including when
  the absent thing is the tester's own tooling. Re-check before filing: of
  nine cases once recorded as untestable, several were testable.

The task list that drives this stage is a **briefing, not an artifact** —
see Artifact types.
