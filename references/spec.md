### Stage 1 — spec

The requirement. Produced by a human decision, written to
`docs/specs/<feature>/spec.md` from `spec-template.md`.

**Before writing the spec, state your assumptions.** List every guess you
are about to make and stop for correction:

```
ASSUMPTIONS I'M MAKING:
1. Auth is session cookies, not JWT
2. One wallet per user, not per organization
3. Balances are integer credits, never floats
→ Correct me now or I'll proceed with these.
```

An unexamined assumption is the most expensive kind of misunderstanding,
because it survives review: the spec is approved, the code is built, and
the wrong premise was never a sentence anyone could object to.

Required sections:

- **Status** — approval block (see below)
- **Summary** — what this file currently says, in a few sentences
- **Targets** — one or more `<name>/<unit>` paths
- **Requirements** — `REQ-###`, one behavior each
- **Acceptance** — `AC-###.#`, given/when/then, observable
- **Surfaces** — every width the feature must work at, `desktop` and `mobile` both required unless a decision says otherwise
- **Flow** — state/transition table including every fallback branch
- **Constraints** — what must be true, in business language
- **History** — date, what changed, who approved (see Artifact storage)

**Every feature with a screen states both widths.** A width is not a state and
gets no flow row — nothing about the behaviour changes, only the arrangement —
but an unstated width is an unstated requirement, and the one it costs is
mobile. The rule is *parity of action*: a capability hidden behind a viewport
breakpoint is a capability the person holding a phone does not have. A width the
feature genuinely does not need is a recorded decision with a reason, not a
silence; a feature with no UI says *"no UI surface"* rather than dropping the
section.

**Not in the spec: test cases.** Test design is a separate stage performed
by someone who did not write the spec. Putting expected outcomes in the
spec collapses expectation and implementation into one author — the exact
failure this skill exists to prevent.

**Not in the spec: endpoints, fields, or mechanisms.** The spec states
what must be true — *"a user must never be charged twice"*. Design states
what is observable and how it's enforced — `409` on a repeated
`idempotency_key`, a unique index. Three questions, three artifacts, one
owner each:

| Question | Owner | Artifact |
|---|---|---|
| What must be true? | PM | spec → `Constraints` |
| What is observable? | engineering | design → endpoints, contracts |
| How do we verify it? | test designer | test cases |

A PM naming a status code is approving a contract they cannot evaluate,
and design then inherits a decision it never made. This is why test design
runs after design: the observable surface exists there, so the spec does
not need to guess at it.

#### After the spec is approved — pause, do not proceed

**An approved spec does not advance into `ui-design` in the same turn, or
on its own.** The spec is the input to design work the agent does not do:
the product designer reads this spec and draws the screens in pen.dev,
under their own session. UI design begins when that work comes back through
MCP and shows up on the canvas — not when the spec's status line says
`approved`.

So the end of Stage 1 is a question, not a transition:

```
Spec approved · docs/specs/<feature>/spec.md · <REQ/AC count>
Next stage is UI design, and it starts from screens drawn in pen.dev —
not from this document. Do you want to continue to ui-design now,
or take the spec to pen.dev first and come back?
```

- **Continue means "begin by opening the prototype"**, not "write
  `ui-design.md` from the spec." If the designer has not drawn the screens
  yet, there is nothing to extract, and every row of the states table would
  be a guess — see Stage 2, *go to the design tool, don't recall it*.
- **Stop means stop.** No `ui-design.md` skeleton, no frame inventory
  guessed from the spec's flow table, no list of screens you expect the
  designer to produce. That document is extracted from what exists on the
  canvas, and a skeleton written before the canvas has screens is
  invention.
- **Ask once, at the approval.** Not every turn after it.

This is the same rule as "the approval request ends your turn" applied one
step further: the human who approves the spec is the one who decides when
the designer's work becomes the next input.

#### Stage 2's handoff — receive the design, don't redraw it

The designer's output arrives as `.pen` frames reachable through MCP. The
UI stage's job is to **receive that state and record it**, not to produce a
design of its own: read the frames the designer made, resolve the node ids,
write the extraction. See Stage 2.
