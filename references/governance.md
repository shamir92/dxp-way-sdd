## Artifact storage

**One current set of artifacts per feature.** Not one file per change — that
makes approval churn, and not one file per version — that multiplies the
documents. A feature owns a folder.

In a repository:

```
docs/specs/repayment/
├── spec.md
├── ui-design.md
├── technical-design.md
├── test-cases.md
├── tech-debt.md
├── reports/
│   ├── implementation.md
│   ├── test-handover.md
│   └── verification.md
├── design-evidence/
└── plan.md            ← optional, ungated, regenerable
```

In Outline: a collection per product area, a parent document per feature,
and the artifacts as child documents — same structure, same names.

| Artifact | Records |
|---|---|
| **spec.md** | product intent, behavior, requirements, acceptance criteria, flow, business constraints, divergences |
| **ui-design.md** | approved screen states, layout, interactions, references to the design tool |
| **technical-design.md** | architecture, contracts, schema, migrations, approach, trade-offs |
| **test-cases.md** | how each approved acceptance criterion and flow will be verified |
| **tech-debt.md** | what was knowingly deferred, why, and what would bring it back |
| **reports/implementation.md** | what changed in every layer, deviations from the design, the UI state-coverage table with per-state capture evidence, commands run, and what the internal unit tests cover |
| **reports/test-handover.md** | every approved `TC` the implement stage could not automate, why, and what would unblock it — the external runner's worklist |
| **reports/verification.md** | the link to the planTestIt run and who verified it — results stay in the tool |
| **design-evidence/** | captures and other evidence for a design with no reliable version history |

### The artifact list is closed

**That table is the whole list. There is no seventh artifact type, and no
per-feature document invented to hold something that would not fit.**

Writing a new kind of file is the cheapest-looking way to avoid a decision that
belongs in one of the six:

| What you are tempted to write | Where it actually goes |
|---|---|
| `STUDY-*.md`, `research/`, `notes.md` — evidence gathered to decide something | `technical-design.md`, in **Options considered** and **Context**, or `spec.md` if it changes behavior. A finding that supports nothing is not an artifact |
| `DISCUSSION-*.md`, `DECISIONS.md`, `answers.md` — reasoning toward a choice | `technical-design.md` **Options considered** and **Trade-offs accepted**. If the question is behavioral, it is a spec **open question** |
| `IMPACT-*.md`, `CONSEQUENCES.md` — what a choice costs | `technical-design.md` **Impact** and **Trade-offs accepted** |
| `DRAFT-*.md`, `requirements-v2.md`, `spec-additions.md` — proposed requirements | **the spec it belongs to**, edited in place. A draft of requirements *is* a spec revision — that is what the `draft` status means. There is no such thing as a requirement that lives outside a spec |
| `PLAN-*.md` beyond the one `plan.md` | `plan.md`. It is not per-topic |
| `SUMMARY.md`, `OVERVIEW.md`, `INDEX.md` | the artifact's own **Summary** section, or `reports/implementation.md` |

Two tests catch most of this before the file is written:

1. **Which of the six does this update?** If the answer is "none, it's new", stop —
   the content belongs inside one of them, and creating a sibling makes a second
   place for that fact to drift out of date.
2. **Would I edit this file if the spec changed?** If yes, it is a copy of the spec
   and will disagree with it. Fold it in.

The failure this prevents is specific and expensive: a feature ends up with a dozen
prose files whose claims were true on the day they were written, none of them gated,
none of them updated, and no reader able to tell which is current. The gated
artifacts stay trustworthy precisely because they are the *only* place a fact can
live.

**Requirements are the sharpest case.** A pending requirement set — one that is
written but not yet approved — still lives in its spec, under a heading that says it
is pending and why. Moving it to a `DRAFT-` file does not make it safer; it makes it
invisible to every later reader of the spec.

### Summary and History — in every artifact

Every artifact — `spec.md`, `ui-design.md`, `technical-design.md`,
`test-cases.md`, `tech-debt.md`, and the files under `reports/` — opens with
a `## Summary` and closes with a `## History`.

Reports are not gated, but they are still artifacts: a reader opening
`reports/implementation.md` alone should see what the feature did and when,
without going to look for the spec. The `Status:` line is what reports do
not carry — not the Summary and History.

- **Summary** — what this file currently says, in a few sentences. It is the
  first thing a reader sees, and it is updated whenever the file changes.
- **History** — this file's own change log, newest first:
  `| Date | What changed | Approved by |`. Each artifact keeps its own log:
  it records what changed **here**, not what changed elsewhere in the
  feature. A spec change appears in the spec's history, not in the
  `ui-design.md` history.
- **The History section is excluded from the approval hash.** It is a log,
  not content; updating it must not invalidate an approval. The hash covers
  the body minus the status line and minus `## History`.

**Debt is per feature, in the feature folder.** It does not live inside the
spec, because the spec is revision-validated: paying off debt would otherwise
force re-approval of requirements that did not change. Each entry records the
debt, why it was accepted, and the trigger that makes it urgent — a deferred
item with no trigger is a forgotten one.

Debt is not the same as a divergence. **Debt is deferred work**; a `DIV-###`
in the spec is a decided disagreement between two artifacts. Different
lifecycles, so different homes — both feature-scoped.

**The plan is a working aid, not an artifact.** No `Status:` block, no gate,
regenerable at will (`writing-plans` owns its format). A plan that
contradicts the design is wrong by definition; a plan that cannot be written
without deciding something the design does not cover is a design gap.

**The design documents are gated, the prototype is not.** Pencil and Figma
files live outside the repository and cannot be hashed against an approval,
so the prototype is **referenced by ID** and `ui-design.md` is the artifact
that carries approval. `design-evidence/` exists for exactly this reason:
when the design tool has no reliable version history, a committed capture is
the durable evidence.

**Legacy layout.** Flat, date-prefixed artifacts (`docs/specs/2026-11-01-<feature>.md`)
stay valid where they exist. Migrate a feature to its folder the next time
it is edited; do not migrate them in a batch as an unrelated change.

## Truth and authority

There is no single authoritative document. Authority is **per fact**, and
which artifact wins depends on what kind of fact is in dispute — never on
which file was edited last.

| Fact kind | Authority | Cannot be overridden by |
|---|---|---|
| business intent, behavior, scope | **spec** (approved) | a prototype frame |
| layout composition — what appears, in what order, at what emphasis | **prototype** (designer) | spec prose |
| technical shape — contracts, schema, layering | **technical design doc** | prototype |
| what exists today | **code** | any document |
| how a disagreement was settled | **the spec's `DIV-###` ledger** | nothing implicit |

Rules:

- **Disagreement is not automatically a fallback.** Find which fact kind is
  in dispute, then ask who owns that kind. A stale frame is the designer's
  fact; a missing requirement is the PM's. Routing everything to the spec
  asks a PM to re-approve a document to fix something that was never
  business-owned.
- **A ruling is recorded before work continues** — `DIV-###` in the spec,
  marked inline in the design doc. A divergence with no row is invisible
  and gets rediscovered as a bug.
- **A ruling that changes behavior** still invalidates spec approval. A
  ruling that records **layout authority** — a frame stale against a later
  decision, a width whose arrangement follows the other — is approved with the
  divergence and does not reopen the spec. Note that **a missing width is not a
  layout ruling**: the spec states both widths, so a screen with only a desktop
  frame is `not drawn` for mobile and routes back to the design, not to a
  `DIV` that declares it derived.
- **Neither artifact is rewritten to match the other when it cannot be.**
  The prototype does not persist mutation on existing frames; the spec is
  sha-locked. The ruling is the durable artifact, and refreshing the
  prototype is a separate feature with its own `DIV-###` closure.
- The design doc **references** `DIV-###`; it never restates the ruling.
  One ruling, one place, or the two copies drift.

## The artifact is the durable record

The spec, the design documents, and `tech-debt.md` are the project's
**portable** record — they live in version control and travel between
machines and sessions. Local memory does not: it is per-machine, it drifts,
and it is never authority.

- **Anything durable goes into the artifact.** A decision, a divergence, a
  deferred item, an open question — if the next session needs it, it belongs
  in `spec.md` (`DIV-###`, open questions), `tech-debt.md`, or the design
  docs. Not in memory.
- **Memory is a local cache, never a source.** A fact that exists only in
  memory is not part of the project's record; it will be lost on another
  machine. Treat it as a hint to verify, not as truth.
- **Keep the spec current by editing it in place and re-approving.** The
  edited revision becomes `draft`; the previous approval is history. A stale
  spec on a fresh laptop is worse than a long one.

The cost: a spec that carries every decision is longer and needs re-approval
more often. That is the price of portability, and it is the right one.

## Updating an existing feature

**A feature's spec describes its latest approved behavior.** For an evolution
of the same feature, update its current spec — do not create a new numbered
spec.

That is the whole rule, and it follows from the storage model: one artifact
set per feature, edited as the feature evolves.

```markdown
docs/specs/repayment/spec.md     ← updated in place, approved again
```

The edited revision becomes `draft` and needs re-approval; the previously
approved revision is the baseline, preserved as history. See Approval.

### When the old and new behavior coexist

Adding a refund path to repayment is an evolution: edit the spec.

Running **API v1 for existing customers and v2 for new ones** is not. Both
behaviors must be true at once, so they are two features:

```
docs/specs/repayment-v1/spec.md
docs/specs/repayment-v2/spec.md
```

The test: *can the old and the new be true at the same time?* No → edit the
current spec. Yes → two features, each with its own artifact set.

**Naming.** A feature folder is named after the feature. A `Version:` line
appears in the spec only when versions coexist, because its presence means
"one of several live versions" — which a folder name cannot express
unambiguously. Never mix a bare name with versioned siblings: `repayment/`
next to `repayment-v2/` reads as v1 to nobody.

**Retiring a version.** When a version is superseded and no longer live,
delete its folder. Version control preserves it; the repository should show
what is current. Keeping superseded folders "for reference" means months
later nobody knows which one is authoritative, and both get edited
imperfectly.

## Trivial changes — the lightweight path

Not every change needs the full pipeline. A **trivial change** changes no
behavior, no layout, and no contract — wording, copy, comments, formatting.
For these, skip `ui-design`, `technical-design`, and `test-cases`:

- Implement directly.
- Write the minimal docs: update the spec only if the wording is a
  requirement; otherwise no artifact content changes.
- Record the change in the `## History` section of **every** artifact, even
  the ones the change did not touch.

The test is the same one that decides spec-vs-feature: *does this change
what the system does, what it looks like, or what it promises?* If yes, it
is not trivial — run the pipeline. If no, it is a wording change, and the
history is the only record it needs.

## Approval

Work advances through gates **in order**. Each gate opens only when the
previous artifact is `approved`:

```
spec → ui-design → technical-design → test-cases → implement → verify → deploy
```

Do not start a stage until its required input is approved.

A gate is approved only by a **human**, recorded in the artifact itself:

```markdown
Status: approved · <name> · 2026-11-02T14:03Z · sha256:ab12cd34
```

### The revision identifier

An approval covers **the specific revision the reviewer read**, so the
status line names that revision: a timestamp plus a content hash.

- The timestamp comes from the store — Outline's `updatedAt`, or the commit
  time in a repository
- The hash is `sha256` of the **body with the status line and the `## History`
  section stripped**. It cannot include the line that contains it, or writing
  the hash would change the hash; and the history is a log, not content, so
  updating it must not invalidate an approval
- Verification is mechanical: recompute, compare. A mismatch means `draft`,
  whatever the line claims

Why both: the timestamp detects *that* the artifact changed after approval,
the hash detects *whether the content* differs. Timestamp alone cannot tell
a formatting edit from a requirement edit; hash alone cannot tell when.

### Four status values

| Status | Meaning | Effect |
|---|---|---|
| `draft` | work in progress, not yet approved | the next stage may not begin |
| `approved` | a human approved this exact revision | proceed |
| `rejected` | the artifact is wrong — invented content, contradictions, outside its stage's remit | its author reworks it |
| `disagree` | the artifact is right, but the decision behind it is contested | escalate; nothing proceeds until ruled on |

`rejected` blames the author; resolve it with the author. `disagree` blames
the decision; resolve it with the owner of the decision. A spec author can
fix a rejection but cannot resolve a disagreement about their own
requirement — that goes above them.

Only `approved` advances the workflow. The other three all halt.

### Editing an approved artifact

**The edited revision becomes `draft`. The previous approval is not
withdrawn — it is history.**

A rejection does not erase the last approved baseline. Keep that baseline
available while the proposed change is corrected: in a repository it is the
commit the approval named; in Outline it is the last approved revision. This
matters at release time — you need something approved to fall back to while
the next revision is still being argued about.

Do not treat the old approval as approval of the edited content. The
baseline is where you were; the draft is where you are going.

### Sequential design approvals

`ui-design.md` is approved before `technical-design.md` is written. The
technical design is authored against approved UI decisions, so it cannot
guess at layout it has not seen approved.

- **The UI document is the earlier gate.** If the technical design finds the
  UI wrong, work returns to `ui-design.md` — the earliest artifact that needs
  correcting, not the nearest.
- **Withdrawal is scoped to the file.** Editing `technical-design.md` does
  not touch the UI approval. Editing `ui-design.md` invalidates the technical
  approval only where a transition the technical doc cites changed.

**The approval request ends your turn.** Write the artifact, summarize it,
list the open questions, ask the human to approve — then stop. Do not start
the next stage, do not draft the next document, do not write code in the same
turn, even if the work feels trivial. Starting early converts a gate into a
formality, and the human reviews work that is already committed.

**One gate has a second stop: `spec → ui-design`.** Approving the spec ends
the turn, and the next turn asks before it starts — the spec becomes screens
in pen.dev, under the designer, before this skill has a UI stage to run. See
Stage 1, *After the spec is approved*. The gap is not optional and not
shortcut by drafting `ui-design.md` from the spec.

## Boundaries

Standing permission, checked at every stage:

**Always**
- Record durable decisions in the artifact, not in local memory
- Run the repository's **aggregate** test command before reporting work
  complete — every unit, not only the one you touched. A unit the aggregate
  cannot reach is untested, however green the output looks. A suite excluded
  from it is run too, from its own target, before claiming verification
- Run `sdd-verify.py` before claiming a stage is complete, and report its
  findings. It is not advisory because they are unimportant; it is advisory
  until the existing findings are cleared, on the date named in
  `README.md` § *Verification timeline*. An unreported finding is the failure
  the check exists to prevent
- Follow the target unit's existing conventions before introducing new ones
- Keep every approved artifact in version control
- Point at the `REQ`/`AC` a change serves

**Ask first**
- Changing an approved requirement, acceptance criterion, or flow edge
- Database schema or migration changes
- Adding a dependency or a new technology
- Changing CI, deployment config, or build tooling
- Touching a shared contract duplicated across units

**Never**
- Commit secrets, tokens, or credentials
- Weaken or delete a failing test to make work pass
- Declare completion without executed evidence
- Invent a requirement to fill a gap in the spec
- Edit `vendor/`, generated code, or another unit's files

These apply even when the spec is silent. A spec that would require
breaking a Never is a spec that needs the human, not a clever reading.

## Requirements that arrive vague

Translate them into measurable conditions before specifying, and have the
human confirm the translation.

```
REQUEST: "make the payment flow reliable"

REFRAMED:
- 100 sequential confirmations produce exactly 100 credits, no duplicates
- provider timeout leaves the intent recoverable, never silently failed
- two concurrent confirmations of one reference credit once
→ Are these the right targets?
```

Without this, "reliable" is unimplementable and unverifiable — and the
implementer decides what it means.


## Backward edges

When a later stage finds an earlier artifact wrong, work returns to the
**earliest artifact that needs correcting** — not to the one nearest the
discovery, and not to all of them.

| What is wrong | Return to |
|---|---|
| a behavior or requirement is wrong or missing | **spec** |
| behavior is right, but the screen or interaction is wrong | **ui-design** (if the intended behavior itself changed, the spec first) |
| behavior is right, but the technical approach is incomplete or wrong | **technical-design** |
| requirements and designs are correct, but verification is incomplete or a `TC` is wrong | **test-cases**, or implementation, as appropriate |

Routing to the earliest cause is what stops a fix from landing in the wrong
place. A wrong business rule patched in the technical design leaves the spec
asserting the wrong thing forever — the next reader trusts it.

### After an artifact changes

**Review every downstream artifact that depends on the changed content, and
keep every approval that is still valid.**

| Situation | Effect |
|---|---|
| downstream content and its references remain valid | **keep the approval** — do not churn a gate that did not change |
| downstream cites something that changed (a transition id, an `AC`, a contract) | that approval reverts |
| downstream is silently now inconsistent | re-review; the inconsistency is a finding |

Blaming every downstream artifact for every upstream edit is how approvals
become rubber stamps: a reviewer asked to re-approve unchanged text approves
without reading. Reverting only what actually depends on the change keeps
each gate meaningful.

**Do not deploy a candidate whose required downstream approvals are stale or
missing.** The revision verified must be the revision shipped.

### What the prototype cannot settle

When the ui-design stage reads Pencil or Figma and finds a screen or transition
the spec never describes, ask which fact kind is in dispute: a behavior the
spec omitted is the spec's gap (return to **spec**, re-approve); a layout
choice the spec never claimed is the designer's and needs no spec change.
The ruling goes in `DIV-###` and is marked inline in the design document.
Neither artifact is silently updated to match the other — see Truth and
authority.

## Fallback is system behavior, not workflow

Two different things share the word. Keep them apart:

- **Action fallback** — the system's behavior when the happy path fails:
  `QRIS expires → payment.failed, wallet not credited`. This is a
  **requirement**, it lives in the spec's flow table, and it needs an
  `AC`. Every failure branch in the flow is an action fallback.
- **Process fallback** — a stage sending work backward. That is the
  table above, and it never appears in a spec.

A spec containing process fallback is confused. A flow table without
fallback branches is incomplete — if the happy path has three ways to
fail, the table has four rows.

## Halting

Stop and ask the human when:

- An input artifact is not `approved`, or its body hash does not match the
  revision named in its status line
- **A spec was just approved and the human has not said whether to continue
  into UI design** — and, if they have not drawn the screens yet, until they
  do
- The UI stage is asked to begin but the canvas has no screens for this spec
- The UI design and technical design disagree about a transition
- Test cases were written after reading the implementation
- A `TC` expectation cannot be derived from the spec and design alone
- A flow transition has no `TC` — transition coverage is incomplete
- Two `AC` contradict each other
- A requirement cannot be satisfied without inventing business behavior
- The flow table has a transition whose `to` has no defined state
- The requested work does not map to any approved `REQ`
- A top-level prototype frame fits no inventory class
- Two frames claim the same route and neither is marked current
- A divergence was found and no `DIV-###` row exists
- A ruling changes behavior and no spec re-approval followed
- An agent is about to modify an existing prototype frame
- An agent is about to propose a missing screen on its own initiative, when
  the designer has not asked for one
- The request bundles several independently testable capabilities and no
  capability map has been approved
- A `TC` can only be observed in production — that is not a verifiable case
- A `TC` cannot be linked to an `AC`, or has no `TC-<feature>-###` id
- A `TC` declares no level, or a level the feature can be observed at has no
  `TC` and no coverage-map row saying so
- An approved `TC` has no automation and is absent from
  `reports/test-handover.md` — an unverified case with no home
- The approved cases were not pushed to planTestIt

Never resolve any of these by choosing a plausible answer. Guessing at a
requirement is the failure mode this skill exists to prevent.

## Rationalizations

| Thought | Reality |
|---|---|
| "The spec is obvious, I'll write it after" | Then it is a description of the code, not a requirement |
| "This change is too small for a spec" | Small means a short spec — one row. It does not mean no record |
| "I'll add the AC I need while implementing" | That is inventing a requirement. Route to design |
| "Tests pass, so the spec is satisfied" | Tests prove the test author's understanding, not the requirement's |
| "The design differs slightly from the spec, it's better" | Approval covers the spec. A better idea is a spec change |
| "I'll fix the spec directly from implement, it's faster" | It skips design and leaves the design stale |
| "The edge case is unlikely, I'll skip it" | Unlikely edges are the ones QA finds in production |
| "I'll draft the design while they read the spec" | The gate is the approval, not the artifact. End the turn |
| "The spec is approved, so UI design is next — I'll start" | Approved means the *input* is ready, not the screens. The designer draws in pen.dev first; ask, then stop |
| "I'll write the states table from the spec's flow and fill in node ids later" | Then it is a design of your own, and the designer's canvas is a third truth. `ui-design.md` records what resolves on the canvas |
| "The designer hasn't drawn it yet, so I'll design the screen" | Only when asked. A missing screen is a finding routed to spec, unless the designer requests the proposal |
| "It's one big feature, splitting is overhead" | A ten-line capability map is cheaper than a monolithic contract every task must reason over |
| "Engineering approved, the designer will catch up" | Both documents block the next stage. One approval is no approval |
| "I'll read the code first, then write the tests" | Then they describe what was built, not what was required. That is how a suite goes green on wrong behavior |
| "The test is wrong, I'll just fix the expected value" | A failing `TC` is a finding. Changing it needs approval, or you have deleted the requirement |
| "I implemented the TC, it passes" | Passing proves nothing. Show the automation fails for the right reason before the feature exists — or record why it cannot |
| "The frontend has no test runner, I'll note it and move on" | An unautomated approved `TC` is an unverified requirement. Record it as a finding; it is unverified, not passed |
| "I read the frames' text, so I built what was drawn" | The text is the caption; the layout is the drawing. A one-column page with the canvas's exact sentences has failed the screen, and no test can see it |
| "`ui-design.md` lists the states and their node ids, that is enough to build from" | It is a thin extraction on purpose — it points at the screen and deliberately does not describe it. Open the canvas, walk the frame's children, measure the panes |
| "The tests pass and `tsc` is clean, the screen is done" | That is evidence about the code. A screen's evidence is the screen compared against the frame, at both declared widths |
| "I implemented the spec's flow, the frame is just how it's arranged" | Arrangement is the designer's fact, not a matter of taste — `layout composition` is owned by the prototype in the authority table |
| "Backend's done, I'll do the frontend next sweep" | The design is one deliverable; the stage ends when every layer it names exists, not when the first one compiles |
| "The worker/queue is a later pass" | If the design names it, it is a build target in this sweep. Unbuilt means recorded under `Not done` with the reason |
| "The frame has a lot of chrome, the essentials are there" | The chrome is the drawing. A sub-nav, counter or helper line the canvas drew and the build omits is a missing screen element, not a simplification |
| "I built the states, the phone is the same page at 390" | Desktop and phone are separate rows and separate frames; `both` is only true when both were compared. A responsive guess is not a build of the drawn phone state |
| "I can't reach that state without seed data, so it's unverifiable" | Seed it. A drawn state the implementer never opened is unfinished UI work, not a handover row |
| "The existing page already does roughly this, I'll extend it" | Then you have inherited whatever the old page got wrong. Check the frame against the page you are about to extend, not against the one you remember |
| "Unit tests are the implementer's business, so nobody needs to see them" | Ungated is not invisible. The implementation report states what they cover, or a reviewer cannot tell zero from thorough |
| "The case has no harness, I'll drop it" | Dropping it deletes the requirement. It goes in `reports/test-handover.md` as unverified, with what would unblock it |
| "I'll write the unit test after reading the code" | Then it is white-box and belongs to the implementer. A contract-level `TC` is derived from the design, not the implementation |
| "Every level needs a case, so I'll add a system test" | Write it, but it cannot be executed here. `system` cases always land in the handover — Stage 6 runs them |

## Reference

- `README.md` — orientation: what each stage, artifact, and reference file is for, and which one to open
- `spec-template.md` — the artifact
- `design-ui-template.md` — UI document: frame inventory, states, transitions
- `design-technical-template.md` — technical RFC: architecture, SQL, endpoints
- `test-cases-template.md` — test design output
- `agents.md` — per-role read restrictions and halt conditions
- `repo-layout.md` — directory conventions and stack defaults
