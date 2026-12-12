#!/usr/bin/env python3
"""Verify spec-driven-development artifacts in a repository.

Checks, in order of confidence:
  1. status vocabulary      — only draft/approved/rejected/disagree
  2. approval hash          — recompute and compare (advisory: see --strict)
  3. case traceability      — every TC id has an automation reference or a handover row
  4. stage presence         — every gated artifact a feature needs exists
  5. handover categories    — a closed enum, not free text
  6. size budgets           — an artifact past its budget cannot be read closely

Usage:
    sdd-verify.py [specs-dir] [--strict] [--quiet]

Advisory until the timeline date in README.md § Verification timeline, then
blocking. Pass --strict to treat findings as blocking now (what CI calls).
A --deadline <YYYY-MM-DD> flips to blocking automatically on or after that date.

Exit codes:
    0  no findings, or findings while advisory (the verdict is printed)
    2  findings while blocking — before the timeline date only with --strict

The exit code is the gate. Advisory findings exit 0 so `make` and CI run the
check instead of stopping at it; `--strict` is what CI calls once the date in
README.md has passed.
"""

import datetime
import hashlib
import os
import re
import subprocess
import sys
from pathlib import Path

VALID_STATUS = {"draft", "approved", "rejected", "disagree"}
GATED = ("spec.md", "technical-design.md", "test-cases.md")
CODE_GLOBS = ("*.go", "*.ts", "*.tsx", "*.js", "*.jsx", "*.rs", "*.py", "*.java")

# README.md § Verification timeline. Keep the two in step.
GATE_DEADLINE = datetime.date(2027, 1, 31)

# README.md § Size budgets, in bytes. History does not count (it gates nothing).
SIZE_BUDGETS = {
    "spec.md": 20 * 1024,
    "ui-design.md": 15 * 1024,
    "technical-design.md": 15 * 1024,
    "test-cases.md": 30 * 1024,
}

HANDOVER_CATEGORIES = {
    "missing-module",
    "missing-harness",
    "missing-environment",
    "not-observable",
}

TC_ID = re.compile(r"TC-[a-z0-9]+(?:-[a-z0-9]+)*-\d{3}")
STATUS_LINE = re.compile(r"^Status:\s*(.+)$", re.M)
CLAIMED_HASH = re.compile(r"sha256:([0-9a-f]+)")
HISTORY_HEADING = re.compile(r"^#{1,6}\s+History\s*$", re.M)


def strip_for_hash(text):
    """Body with the status line and the History section removed."""
    body = STATUS_LINE.sub("", text, count=1)
    body = re.split(r"^#{1,6}\s+History\s*$", body, flags=re.M)[0]
    return body


def body_without_history(text):
    """Body minus everything from the History heading on, for size budgets."""
    return re.split(r"^#{1,6}\s+History\s*$", text, flags=re.M)[0]


def deferred_note(text):
    """A deferral of *this module* recorded on the record.

    Two shapes exist and both are legitimate: a `deferred` word in the status
    line, and a prose note directly under it ("Deferred 2026-11-27 by the
    owner"). Reading only the status line would fail the second and tempt
    someone to rewrite an approval just to satisfy a checker.

    The word alone is not enough -- a spec saying "campaigns are deferred to
    tech-debt.md" is deferring a feature, not itself. So the note has to sit
    in the status block and be about the module: owner, park, or deferral as
    the file's own state.
    """
    if re.search(r"^Status:.*\bdeferred\b", text, re.M | re.I):
        return True
    block = text.split("\n## ", 1)[0]
    for line in block.splitlines():
        if not re.search(r"\bdeferred\b|\bparked\b", line, re.I):
            continue
        if re.search(r"by the owner|owner\b.*\bdeferred|deferred .*owner|parked", line, re.I):
            return True
    return False


def handover_categories(text):
    """Category cells from the TC table, located by header, not by position.

    A handover predating the Category column has nothing to check; returning
    nothing for it is correct, not a pass. Positional indexing would read the
    prose column instead and report a table header as a bad category.
    """
    rows = []
    category_col = None
    for line in text.splitlines():
        if not line.startswith("|"):
            category_col = None
            continue
        cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
        if category_col is None:
            lowered = [c.lower() for c in cells]
            if "category" in lowered:
                category_col = lowered.index("category")
            continue
        if not cells or not TC_ID.search(cells[0]):
            continue
        rows.append(cells[category_col] if category_col < len(cells) else "")
    return rows


def hash_matches(claimed, text):
    body = strip_for_hash(text)
    for candidate in (body, body.strip(), body.strip() + "\n"):
        digest = hashlib.sha256(candidate.encode("utf-8")).hexdigest()
        if digest.startswith(claimed) or claimed.startswith(digest):
            return True
    return False


def read(path):
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return ""


def collect_code_refs(root):
    """TC ids referenced anywhere in source files."""
    refs = set()
    for glob in CODE_GLOBS:
        for path in root.rglob(glob):
            parts = set(path.parts)
            if parts & {"node_modules", "vendor", "dist", "build", ".git", "target"}:
                continue
            refs.update(TC_ID.findall(read(path)))
    return refs


def main(argv):
    args = [a for a in argv[1:] if not a.startswith("-")]
    strict = "--strict" in argv
    quiet = "--quiet" in argv
    specs = Path(args[0]) if args else Path.cwd() / "docs" / "specs"
    root = specs.parent.parent

    deadline_arg = None
    if "--deadline" in argv:
        idx = argv.index("--deadline")
        if idx + 1 < len(argv):
            try:
                deadline_arg = datetime.date.fromisoformat(argv[idx + 1])
            except ValueError:
                print(f"--deadline needs YYYY-MM-DD, got {argv[idx + 1]}", file=sys.stderr)
                return 1
    deadline = deadline_arg or GATE_DEADLINE
    derived_strict = datetime.date.today() >= deadline
    blocking = strict or derived_strict

    if not specs.is_dir():
        print(
            f"no artifact folder at {specs}\n"
            f"pass the path: sdd-verify.py <repo>/docs/specs",
            file=sys.stderr,
        )
        return 1

    findings = []
    notes = []
    code_refs = collect_code_refs(root)

    for feature in sorted(p for p in specs.iterdir() if p.is_dir()):
        name = feature.name
        present = {p.name for p in feature.glob("*.md")}

        # 1 + 2: status vocabulary and approval hash
        for md in sorted(feature.rglob("*.md")):
            text = read(md)
            match = STATUS_LINE.search(text)
            if not match:
                continue
            line = match.group(1).strip()
            word = re.split(r"[\s·—]", line, maxsplit=1)[0].lower()
            rel = md.relative_to(specs.parent.parent)

            if word not in VALID_STATUS:
                findings.append(f"{rel}: status '{word}' is not one of {sorted(VALID_STATUS)}")
                continue

            claimed = CLAIMED_HASH.search(line)
            if word == "approved" and not claimed:
                findings.append(f"{rel}: approved with no sha256 revision")
            elif claimed:
                if not hash_matches(claimed.group(1), text):
                    findings.append(
                        f"{rel}: approval hash does not match the body "
                        f"(claimed {claimed.group(1)[:16]})"
                    )

        # 4: stage presence (a feature that has a spec should declare its gates)
        if "spec.md" in present:
            for gated in GATED:
                if gated not in present and gated != "ui-design.md":
                    notes.append(f"{name}: no {gated}")

        # 6: size budget (History excluded — it gates nothing)
        for base, budget in SIZE_BUDGETS.items():
            candidate = feature / base
            if not candidate.is_file():
                continue
            size = len(body_without_history(read(candidate)).encode("utf-8"))
            if size > budget:
                findings.append(
                    f"{name}/{base}: {size // 1024}KB body over the {budget // 1024}KB "
                    f"budget — move reference material to reference/ (see README size budgets)"
                )

        # 7: a spec with a screen states its widths
        spec_file = feature / "spec.md"
        if spec_file.is_file():
            text = read(spec_file)
            has_surfaces = re.search(r"^#{1,6}\s+Surfaces\s*$", text, re.M)
            targets = re.search(r"^Targets:\s*(.+)$", text, re.M)
            if not has_surfaces:
                # A feature with a UI artifact, or a client unit among its
                # targets, is expected to state its widths. A backend-only
                # feature is not, and saying so is also a Surfaces statement.
                # A deferred module has not begun its pipeline, so its widths
                # are genuinely undecided -- checked when it is picked up.
                client = targets and re.search(r"frontend|client|web|app", targets.group(1), re.I)
                deferred = deferred_note(text)
                if (client or (feature / "ui-design.md").is_file()) and not deferred:
                    findings.append(
                        f"{name}/spec.md: no ## Surfaces section — every width the "
                        f"feature must run at is a requirement (desktop and mobile)"
                    )
                elif deferred:
                    notes.append(
                        f"{name}: widths not yet stated — spec is deferred, check "
                        f"## Surfaces when the module is picked up"
                    )

        # 5: handover categories are a closed enum.
        # Before check 3: that one continues early, and a malformed handover
        # must still be caught in a feature with no test-cases.md.
        handover = feature / "reports" / "test-handover.md"
        if handover.is_file():
            for category in handover_categories(read(handover)):
                if category not in HANDOVER_CATEGORIES:
                    shown = category or "(empty)"
                    findings.append(
                        f"{name}/reports/test-handover.md: category '{shown}' is not one "
                        f"of {sorted(HANDOVER_CATEGORIES)}"
                    )

        # 3: case traceability
        cases_file = feature / "test-cases.md"
        if not cases_file.is_file():
            continue
        ids = set(TC_ID.findall(read(cases_file)))
        if not ids:
            continue
        handed = set(TC_ID.findall(read(handover))) if handover.is_file() else set()
        orphan = ids - code_refs - handed
        if orphan:
            findings.append(
                f"{name}: {len(orphan)}/{len(ids)} approved cases have no automation "
                f"and no handover row (e.g. {sorted(orphan)[0]})"
            )

    for note in notes:
        print(f"note: {note}")
    if not quiet:
        for finding in findings:
            print(f"finding: {finding}")
        if not findings:
            print(f"ok: {specs} — no findings")
        elif not blocking:
            days = (deadline - datetime.date.today()).days
            print(
                f"advisory: {len(findings)} finding(s); this gate blocks from "
                f"{deadline.isoformat()} ({days} day(s))"
            )

    if findings:
        return 2 if blocking else 0
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
