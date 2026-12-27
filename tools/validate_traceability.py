#!/usr/bin/env python3
"""Audit approved catalog identity, implementation paths and named regressions."""
import argparse
import collections
import csv
import hashlib
import json
from pathlib import Path
import re

CATALOG = "e5990427c23299572831a11c168d998e35603af5adb9f14d6b6c2494f2775f92"
VERIFIED = "Implemented and verified"
EVIDENCED = {VERIFIED, "Partially implemented", "Implemented but unverified"}
ALLOWED = EVIDENCED | {"Not implemented", "In progress", "Blocked", "Deferred with justification"}


def audit(rows, log):
    if [r["ID"] for r in rows] != [f"SIM-{n:04d}" for n in range(1, 201)]:
        raise ValueError("Expected the 200 ordered canonical IDs")
    fields = ("ID", "canonical_simulation", "required_behavior", "canonical_distant_approximation")
    canonical = [[row[k] for k in fields] for row in rows]
    payload = json.dumps(canonical, ensure_ascii=False, separators=(",", ":")).encode()
    if hashlib.sha256(payload).hexdigest() != CATALOG:
        raise ValueError("Canonical catalog changed")
    passed = collections.defaultdict(set)
    if log is not None:
        for name in re.findall(r"^test ([\w:]+) \.\.\. ok$", log, re.MULTILINE):
            passed[name.split("::")[-1]].add(name)
    evidence = {}
    for row in rows:
        key, status = row["ID"], row["status"]
        if status not in ALLOWED:
            raise ValueError(f"{key} unknown status")
        required = ["dependencies", "outstanding_limitations"]
        if status in EVIDENCED:
            required += ["implementation_location", "simulation_lod_support", "persistence_support",
                         "public_api", "automated_tests", "verification_evidence"]
        for field in required:
            if not row[field].strip():
                raise ValueError(f"{key} missing {field}")
        for path in re.findall(r"(?:src|native|include)/[\w./-]+\.(?:rs|cpp|h)\b",
                               row["implementation_location"]):
            if not Path(path).is_file():
                raise ValueError(f"{key} missing {path}")
        if status == VERIFIED and log is not None:
            evidence[key] = []
            for test in row["automated_tests"].split(";"):
                matches = passed[test.strip()]
                if len(matches) != 1:
                    raise ValueError(f"{key} missing or ambiguous passing test {test.strip()}")
                evidence[key].append(next(iter(matches)))
    return {
        "approved_modules": len(rows),
        "canonical_fields_sha256": CATALOG,
        "status_counts": dict(sorted(collections.Counter(r["status"] for r in rows).items())),
        "passing_tests_by_verified_row": evidence,
        "scope": ("Ledger and named Rust regressions only" if log is not None
                  else "Ledger only. No run evidence supplied."),
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, default=Path("reports/traceability.json"))
    parser.add_argument("--rust-log", type=Path)
    args = parser.parse_args()
    with Path("docs/requirements-traceability.csv").open(newline="") as f:
        report = audit(list(csv.DictReader(f)), args.rust_log.read_text() if args.rust_log else None)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(report, indent=2) + "\n")
    print("Approved 200-module traceability audit passed", args.out)
