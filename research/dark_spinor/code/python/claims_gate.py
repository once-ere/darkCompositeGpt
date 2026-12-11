#!/usr/bin/env python3
# Verify that the manuscript blocks agree with the companion claim ledger.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/claims_gate.py --tex SL2/sl2_calculation_replay.tex --ledger SL2/sl2_calculation_replay_claims.csv
"""Pre-build gate for a Markdown body embedded in a LaTeX file.

Every non-heading Markdown block must carry a hidden CLAIMS annotation whose
ID has a row in the companion CSV. The CSV records the complete block text,
its allowed status, any program-check IDs in that block, and the evidence or
assumption basis. This makes omissions visible to the build instead of relying
on a hand-maintained summary alone.
"""

from __future__ import annotations

import argparse
import csv
import re
import sys
from pathlib import Path


ALLOWED_STATUSES = {"computed", "cited", "assumed"}
CHECK_ID = re.compile(r"\b(?:DS-[BGF]\d{2}[a-z]?|L-[DFS]\d{2})\b")
ANNOTATION = re.compile(r"^<!--\s*CLAIMS:\s*([A-Z0-9,; -]+)\s*-->\s*\n(.*)$", re.S)


def fail(message: str) -> int:
    print(f"CLAIMS GATE FAIL: {message}", file=sys.stderr)
    return 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tex", required=True, type=Path, help="LaTeX file to build")
    parser.add_argument("--ledger", required=True, type=Path, help="CSV claim ledger")
    args = parser.parse_args()

    tex = args.tex.read_text(encoding="utf-8")
    # Only the Markdown content inside the TeX environment participates in
    # the claim ledger.
    opening = "\\begin{markdown}\n"
    closing = "\n\\end{markdown}"
    if opening not in tex or closing not in tex:
        return fail("the TeX file must contain one Markdown environment")
    body = tex.split(opening, 1)[1].split(closing, 1)[0]

    try:
        with args.ledger.open(newline="", encoding="utf-8") as handle:
            rows = list(csv.DictReader(handle))
    except OSError as exc:
        return fail(f"cannot read claim ledger: {exc}")
    required = {"id", "status", "claim_text", "check_ids", "evidence"}
    if not rows or not required.issubset(rows[0]):
        return fail(f"ledger must contain columns: {', '.join(sorted(required))}")

    # Index by claim identifier and reject invalid statuses, duplicates,
    # missing evidence, or malformed computation identifiers.
    by_id: dict[str, dict[str, str]] = {}
    for row in rows:
        claim_id = row["id"].strip()
        if not claim_id or claim_id in by_id:
            return fail(f"blank or duplicate ledger ID: {claim_id!r}")
        if row["status"].strip() not in ALLOWED_STATUSES:
            return fail(f"{claim_id} has disallowed status {row['status']!r}")
        if not row["claim_text"].strip() or not row["evidence"].strip():
            return fail(f"{claim_id} needs claim text and evidence")
        checks = {item.strip() for item in row["check_ids"].split(";") if item.strip()}
        if row["status"].strip() == "computed" and not checks:
            return fail(f"computed entry {claim_id} needs at least one check ID")
        if any(not CHECK_ID.fullmatch(check) for check in checks):
            return fail(f"{claim_id} contains a malformed check ID")
        by_id[claim_id] = row

    # Split at blank lines and compare each annotated block with its
    # declared ledger text, folding only whitespace.
    blocks = [block.strip() for block in re.split(r"\n\s*\n", body.strip()) if block.strip()]
    annotated_count = 0
    for number, block in enumerate(blocks, start=1):
        if block.startswith("#"):
            continue
        match = ANNOTATION.match(block)
        if not match:
            return fail(f"Markdown content block {number} has no CLAIMS annotation")
        ids = [item.strip() for item in re.split(r"[,;]", match.group(1)) if item.strip()]
        if not ids:
            return fail(f"Markdown content block {number} has an empty CLAIMS annotation")
        content = match.group(2).strip()
        cited_checks = set(CHECK_ID.findall(content))
        listed_checks: set[str] = set()
        for claim_id in ids:
            if claim_id not in by_id:
                return fail(f"block {number} cites ledger ID {claim_id} with no entry")
            row = by_id[claim_id]
            row_checks = {item.strip() for item in row["check_ids"].split(";") if item.strip()}
            listed_checks.update(row_checks)
            normalized_claim = re.sub(r"\s+", " ", row["claim_text"]).strip()
            normalized_content = re.sub(r"\s+", " ", content).strip()
            if normalized_claim != normalized_content:
                return fail(f"ledger text for {claim_id} does not match its annotated block")
        if not cited_checks.issubset(listed_checks):
            missing = ", ".join(sorted(cited_checks - listed_checks))
            return fail(f"block {number} references check IDs absent from its ledger rows: {missing}")
        annotated_count += 1

    print(f"CLAIMS GATE PASS: {annotated_count} Markdown claim blocks; {len(by_id)} ledger entries.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
