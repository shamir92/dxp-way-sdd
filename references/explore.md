### Stage 0 — scope check

Most requests describe one capability. If this one does, skip this stage
and go straight to spec. It exists for the exception.

**Decompose first** when a single request bundles several independently
testable capabilities:

- It names distinct capabilities with their own consumers or data
  (identity, billing, notifications, reporting)
- Acceptance criteria cluster into groups that could ship and be
  verified separately
- One capability could be cut or replaced without rewriting the others

When that is true, write a **capability map** in chat and get it approved
before writing any spec:

| Module id | Responsibility | Depends on |
|---|---|---|
| identity | Accounts, sessions, SSO | — |
| billing | Plans, invoices, payments | identity |

Rules:

- **Stable ids**, kebab-case, chosen once. Specs and tasks select work by
  id instead of guessing which spec is active.
- **No dependency cycles.** If two modules each need the other, they are
  one module.
- **Interfaces live at the boundary** — the contract belongs in the
  provider module's spec, not duplicated in both.

Then run spec → design → implement **per module, in dependency order**.
A map that is wrong is expensive; reviewing ten lines is not.

Decomposition is not a planning detail. Planning slices *within* a spec;
by then the oversized artifact already exists and every downstream task
must reason over the whole contract.
