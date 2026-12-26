### Stage 3 — technical-design

Written against the *approved* UI document, then approved on its own.

**The flow table is stated in exactly one document** — here when the
feature has no UI surface (an API-only change, a worker job), the UI doc
when it has a screen. Never both: a duplicated flow table is two truths
waiting to disagree.

**Technical document — RFC-shaped.** For each `REQ`, how it will be satisfied.
These sections carry the weight, because they are what lets a reviewer
disagree before code exists (`design-technical-template.md` also carries Context, Acceptance
mapping and Testability alongside them):

| Section | Without it |
|---|---|
| **Architecture** | nobody can tell where this sits in the system, or what it now couples to |
| **Migrations** — actual SQL | the schema change is discovered during implementation, and reversibility never examined |
| **Endpoints** — list, lifecycle, contract, failures, auth | the request path is invented while coding; auth and validation land in the wrong layer |
| **Options considered** — mandatory | a reviewer can only accept or reject, never say "webhooks would be simpler" |
| **Acceptance mapping** — a required heading: `AC` → element → transition | the test designer cannot tell which behavior each test case is asserting |
| **Impact** | rollout order gets discovered during implementation |
| **Trade-offs accepted** | the design was not examined, only chosen |
| **Open questions** | the document pretends to be finished when it isn't |

Three of those are prose-free and must be concrete:

**Architecture.** Where this sits: which units are touched, which components
inside them, and what new coupling it creates. Where units are independent
with duplicated code by design — a common choice for `backend/`, `frontend/`,
and `worker/` — a shared-contract change must name **every copy**. A drawing or a short component list, not a paragraph of
prose.

**Migrations — the SQL, not a description.** Both directions, written out:
the `up` that changes the schema and the `down` that reverses it. A design
that says "add a column to `external_site_accounts`" has not been designed;
one that shows the `ALTER TABLE` and its `DROP COLUMN` has. Two things this
forces into the open:

- Irreversibility — a `down` that loses data must say so
- Where the SQL lands — here, `golang-migrate` pairs under
  `internal/migrations/`; the worker embeds SQL via `go:embed`, so a schema
  change there means a rebuild **and** a redeploy, not a config change

**Endpoints — full information at design time.** All five, per endpoint:
the list, the request/response contract, the ordered lifecycle with reject
points, every failure code and when it fires, and which `REQ` grants access.
Anything less is discovered during implementation, which is where auth and
validation land in the wrong layer.

```
POST /api/v1/wallet/topup
  auth → validate → usecase → repository → provider → response
  401 at auth · 400 at validate · 409 at usecase (duplicate key)
  no transaction held across the provider call
```

The lifecycle is where layering mistakes become visible — validation in the
handler instead of the usecase, a DB transaction open across an HTTP call,
auth checked after the write. Those are reviewable in six lines and
invisible in a paragraph.

**Options considered is mandatory and is the subject of the approval
discussion.** The approver is agreeing to a choice between alternatives, not
rubber-stamping the first idea. If only one approach seems viable, write the
one you would have picked if nothing else worked and say why it fails —
"there was only one option" is almost always a design that has not been
examined, and it is precisely the claim a reviewer should challenge.

RFC shape applies to **the writing, not the process**: present options,
state open questions, get approval once. An approval that invites a second
round of redesign is not an approval.

Design may add detail. It may not change behavior, drop an `AC`, or
introduce a dependency no spec constraint requires.

**The technical document is not a plan.** No task breakdown, no ordering, no
estimates — that is `writing-plans`, and a design that sequences work
becomes a second plan saying "do this in this order."

The two documents must agree. A flow transition with no technical handling,
or a component with no transition that reaches it, is an unresolved
conflict — fix it inside design, don't carry it forward.

Testability inputs — not test cases — belong in this stage:

- Each `AC` mapped to the transition or contract that satisfies it
- Idempotency keys, concurrency points, and failure-injection points named
- What is observable from outside: status codes, database rows, side effects
