### Stage 2 — ui-design

The first of two design documents, and the earlier gate. It is approved
before the technical design is written; the technical design is authored
against an *approved* UI document, then approved on its own.

**Thin extraction, not a redraw.** The screen is the source of truth for
layout, and UI changes are made in pen.dev. `ui-design.md` extracts only what
the record needs — states, transitions, and the node ids that resolve — and
points at the screen. It does not describe what the screen looks like; the
prototype is the description.

| Order | Document | Owner | Template |
|---|---|---|---|
| 1 | `docs/specs/<feature>/ui-design.md` | product designer | `design-ui-template.md` |
| 2 | `docs/specs/<feature>/technical-design.md` | engineering | `design-technical-template.md` |

Sequencing is not ceremony. The technical design is written against UI
decisions, and if both are authored at once, one of them guesses about the
other. Approving UI first makes the dependency real instead of something a
reviewer has to notice.

`<feature>-design.md` is the legacy single-file form. It stays valid where
it already exists; split it into the two documents next time it is edited.

**The flow table is stated in exactly one document** — the UI doc when the
feature has a screen, the technical doc when it has none. Not both: a
duplicated flow table is two truths waiting to disagree.

**Cross-document citation is the coupling.** The technical doc cites
transition ids (`t3`) in its acceptance mapping but never defines them. If
the UI doc later changes a transition it cites, the technical approval
reverts — its references are stale. A change to an uncited transition
leaves it standing.

**UI document — go to the design tool, don't recall it.** The prototype lives
outside this repository. The agent must **open it through MCP** (Pencil
`.pen`, or Figma) and work against what is actually there — never against
a description of it.

**And it works against what the designer drew there, not a design of its
own.** This stage runs *after* the designer has taken the approved spec to
pen.dev and produced the screens; the agent's input is that canvas. A stage
that finds the canvas unchanged since the spec was approved is not in the UI
stage yet — it is waiting, and it asks rather than proceeding.

Two modes, and they are not interchangeable:

| Mode | When | Permission |
|---|---|---|
| **Verify** | the designer's screens exist on the canvas | read-only |
| **Design** | no prototype exists for a required state — the designer asked for a proposal | **write, as a draft** |

**Verify** is the normal path and means resolve every reference and prove it
exists:

- Open the file, list the top-level frames, confirm each referenced node id
  resolves to the frame you claim
- Screenshot each state; read its text content to confirm the branch it
  renders
- Walk the transitions and confirm each `to` has a real screen
- Record the evidence: node id + what you saw, per row

A row whose node id does not resolve, or whose screenshot shows a different
state than claimed, is a finding — not a formatting problem.

**Design** means the state is missing and you propose it — but:

- **Only when asked.** A missing state is a finding and a `ui-design → spec`
  route by default; proposing it is something the designer requests, not
  something the agent does on its way to a complete `ui-design.md`. The
  designer owns the canvas, so they decide whether the gap closes here or in
  their own pen.dev session.
- **Never modify an existing prototype.** Pencil and Figma are shared,
  multiplayer documents; overwriting a designer's work is destructive and
  unversioned. Add new frames; do not edit theirs.
- **Mark it a draft** — the product designer approves it like any other
  artifact, or discards it.
- **One state at a time.** A missing `payment.failed` screen is a state to
  propose, not a licence to redraw the flow.

Rules that hold in both modes:

- Every screen is referenced by `pencil:<path>#<frame>` or
  `figma:<fileKey>/<nodeId>`, and the reference must resolve
- Every transition between screens — trigger, effect
- Every failure branch the prototype renders

**The states table carries the pinpoint.** Each row records the node id that
resolved and what was observed there, so a reviewer can open that exact
frame and check the claim. `yYkYd`, not "the QRIS screen". A row with no
resolvable node id is unverified.

A transition the prototype shows but the spec never mentions is a
**divergence**, not permission to implement it. It becomes a `DIV-###`
ruling — behavior is the spec's fact, so this one routes to
`ui-design → spec` and withdraws approval. See Truth and authority.

A screen the transition table needs but no prototype shows is a
**`ui-design → spec` fallback** too — the requirement is real, the design
isn't finished. Do not implement a state nobody drew and nobody specified.
Propose the screen, or route back.

**"I verified the design" is not evidence.** The design doc carries, per
row, the node id that resolved and what was observed there. A verification
claim with no resolvable reference is an unverified claim.
