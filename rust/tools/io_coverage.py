#!/usr/bin/env python3
"""Cross-check evidence and build the remaining work view, without importing ioNERDSS."""
import argparse
from collections import Counter
import csv
from pathlib import Path
import re
import subprocess

RUST = Path(__file__).resolve().parents[1]
MATRIX = RUST / "IONERDSS_FEATURE_MATRIX.tsv"
AUDIT = RUST / "reports/io05/audit"
FROZEN = "397ca98d253da262accdc1a13fbe5cf1e9bd5139"


def rows(path):
    with path.open(encoding="utf8") as source:
        return list(csv.DictReader(source, delimiter="\t"))


def validate(data, git=False):
    if len(data) != 47 or len({r["id"] for r in data}) != len(data):
        raise ValueError("Review any change to the 47 audited contracts explicitly")
    if sum(int(r["weight"]) for r in data) != 173:
        raise ValueError("Frozen weight changed")
    if Counter(r["baseline"] for r in data) != Counter(A=9, B=2, C=1, D=19, E=13, F=1, H=2):
        raise ValueError("Baseline counts changed")
    refs = set()
    for row in data:
        key = row["id"]
        kind = row["classification"]
        state = row["status"]
        if any(not v or "\n" in v for v in row.values()) or None in row:
            raise ValueError(f"{key} incomplete row")
        if row["required"] not in ("yes", "no") or (row["required"] == "no") != (key in {"M09", "M10", "F01"}):
            raise ValueError(f"{key} changed acceptance scope")
        if kind not in set("ABCDEFH") or state not in {"verified", "open", "unverified", "excluded"}:
            raise ValueError(f"{key} unknown classification or state")
        if row["required"] == "yes":
            if state not in {"verified", "open"} or int(row["weight"]) <= 0:
                raise ValueError(f"{key} missing decision")
        if state == "verified":
            if kind not in {"A", "B", "C", "E"} or row["implementation"] == "none":
                raise ValueError(f"{key} cannot be counted as verified")
            if row["baseline"] in {"D", "E"} and row["revision"] == FROZEN:
                raise ValueError(f"{key} needs direct evidence after the audit")
        elif kind in {"A", "B", "C"}:
            raise ValueError(f"{key} accepted without verification")
        if not re.fullmatch("[0-9a-f]{40}", row["revision"]) or not all(
                job.isdecimal() for job in row["pbs"].split()):
            raise ValueError(f"{key} revision or jobs missing")
        for fn in (row["implementation"] + " " + row["evidence"]).split():
            if fn == "none":
                continue
            path = (RUST / fn).resolve().relative_to(RUST.parent)
            refs.add(row["revision"] + ":" + str(path))
    if git:
        reachable = set(subprocess.check_output(["git", "rev-list", "HEAD"], cwd=RUST, text=True).splitlines())
        ordered = sorted(refs)
        result = subprocess.check_output(["git", "cat-file", "--batch-check=%(objecttype)"], cwd=RUST,
                                         text=True, input="\n".join(ordered) + "\n").splitlines()
        missing = [item for item, kind in zip(ordered, result)
                   if item.split(":")[0] not in reachable or kind not in ("blob", "tree")]
        if missing or len(result) != len(ordered):
            raise ValueError(f"Missing pinned evidence {missing}")
        print(f"Checked {len(ordered)} historical paths")
    for name, count in (("modules", 171), ("exports", 16), ("tutorials", 13),
                        ("pages", 17), ("definitions", 1998)):
        if len(rows(AUDIT / (name + ".tsv"))) != count:
            raise ValueError(f"Lost reference inventory {name}")


def remaining(data):
    required = [r for r in data if r["required"] == "yes"]
    pending = [r for r in required if r["status"] != "verified"]
    score = sum(int(r["weight"]) for r in required if r["status"] == "verified")
    total = sum(int(r["weight"]) for r in required)
    out = ["# ioNERDSS work remaining for GROOVE 0.5.0", "",
           "[Audit](IONERDSS_FEATURE_AUDIT.md) · [Matrix](IONERDSS_FEATURE_MATRIX.tsv) · "
           "[Acceptance](IONERDSS_DEFINITION_OF_DONE.md)", "",
           f"Verified {len(required)-len(pending)}/{len(required)} mandatory contracts, "
           f"{score}/{total} weighted points ({score/total:.1%}). "
           f"{len(pending)} mandatory contracts remain, worth {total-score} points.", "",
           "All open rows below block delivery. E requires an exercised external interface. "
           "P0 covers critical paths, P1 covers standard workflows and P2 covers narrower checks. "
           "See the matrix for current findings, source paths and receipts.", ""]
    for priority in ("P0", "P1", "P2"):
        group = [r for r in pending if r["priority"] == priority]
        if group:
            out += [f"## {priority}", "", "| ID | Work | Points | Closure condition |",
                    "|---|---|---:|---|"]
            for r in group:
                out.append(f'| {r["id"]} | {r["workflow"]} | {r["weight"]} | {r["acceptance"]} |')
            out += [""]
    out.extend(["## Separate disclosures", ""])
    for r in data:
        if r["required"] == "no":
            out.append(f'- {r["id"]} ({r["classification"]}) {r["workflow"]}. {r["finding"]}.')
    out += ["", "To refresh this view after updating evidence, run "
            "`python3 -B rust/tools/io_coverage.py --git --write`. "
            "The script checks the register structure and paths. Reviewers still have to "
            "evaluate the actual results.", ""]
    return "\n".join(out), pending


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--git", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--final", action="store_true", help="fail if any required row remains open")
    args = parser.parse_args()
    data = rows(MATRIX)
    validate(data, args.git)
    view, pending = remaining(data)
    path = RUST / "IONERDSS_REMAINING_WORK.md"
    if args.write:
        path.write_text(view, encoding="utf8")
    if path.read_text(encoding="utf8") != view:
        parser.error("remaining work is stale")
    print(view.splitlines()[4])
    if args.final and pending:
        parser.error("unverified " + ", ".join(r["id"] for r in pending))


if __name__ == "__main__":
    main()
