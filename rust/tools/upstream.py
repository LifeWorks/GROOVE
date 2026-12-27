"""Inspect the NERDSS delta locally. This command never fetches or edits Git refs."""
import argparse
import csv
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

if __package__:
    from .issue_resolution import records as issue_records, verify_registered_evidence
else:
    from issue_resolution import records as issue_records, verify_registered_evidence

RUST = Path(__file__).resolve().parents[1]
ROOT = RUST.parent
BASE = "8159fc90acb159941f596a2b47c04492925f24e6"
REF13 = "bf0eccd433ae5d41d0487558a9dba50c69e00946"
REF14 = "64827a11f86a2fa13a4e40499dbbb7d33f4d6f41"
REPORT = RUST / "reports/9acl"
COLUMNS = ["sha", "change", "integration", "parents", "series"]


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def commit(ref):
    return git("rev-parse", "--verify", "--end-of-options", ref+"^{commit}")


def inventory(old, new, series):
    """Assign each commit to the first integration that introduced it.

    A side branch can itself contain merged PRs. Follow that branch's
    first parents before attributing its new ancestry to the outer PR.
    Each revision has one row, even if several branches include it.
    """
    old, new = commit(old), commit(new)
    if git("merge-base", old, new) != old:
        raise SystemExit("Branches diverged. Review the merge base before choosing a new range.")
    changes = old + ".." + new
    parents = {}
    for line in git("rev-list", "--parents", "--topo-order", "--reverse", changes).splitlines():
        sha, *prev = line.split()
        parents[sha] = prev
    prs = {}
    for line in git("log", "--merges", "--format=%H %s", changes).splitlines():
        match = re.match(r"([a-f0-9]{40}) Merge pull request #(\d+)\b", line)
        if match:
            prs[match[1]] = "PR" + match[2]
    assigned = {}

    def visit(tip, enclosing=None):
        chain = []
        while tip in parents and tip not in assigned:
            chain.append(tip)
            tip = parents[tip][0]
        for sha in reversed(chain):
            if sha in assigned:
                continue
            key = prs.get(sha) or enclosing or sha[:12]
            assigned[sha] = key
            for side in parents[sha][1:]:
                visit(side, key)

    visit(new)
    assert assigned.keys() == parents.keys()
    mainline = set(git("rev-list", "--first-parent", changes).splitlines())
    for sha, prev in parents.items():
        yield [sha, assigned[sha], "yes" if sha in mainline else "no", str(len(prev)), series]


def frozen():
    yield from inventory(BASE, REF13, "1.3")
    yield from inventory(REF13, REF14, "1.4")


def records(path):
    with path.open(encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def verify(live_git=False):
    history = records(REPORT / "commits.tsv")
    assert len(history) == len({r["sha"] for r in history}) == 415
    assert Counter(r["series"] for r in history) == {"1.3": 294, "1.4": 121}
    if live_git:
        archived = {r["sha"]: list(r.values()) for r in history}
        assert archived == {r[0]: r for r in frozen()}, "pinned history differs"
    changes = {r["change"] for r in history}
    assert len({k for k in changes if k.startswith("PR")}) == 75
    for r in history:
        assert re.fullmatch("[a-f0-9]{40}", r["sha"])
        assert r["integration"] in ("yes", "no")
        assert int(r["parents"]) >= 1
    tracked = records(RUST / "UPSTREAM_TRACKING.tsv")
    assert len(tracked) == len({r["feature"] for r in tracked})
    ledger = issue_records(RUST / "ISSUE_RESOLUTION_AUDIT.tsv")
    checked_closures = 0
    coverage = set()
    for row in tracked:
        name = row["feature"]
        assert all(v and "\n" not in v for v in row.values()), name
        keys = set(row["upstream_changes"].split())
        assert keys <= changes, (name, keys - changes)
        coverage.update(keys)
        assert row["status"] in ("pending", "verified", "existing", "reference", "deferred", "reserved"), name
        for field in ("rust_paths", "evidence"):
            for path in row[field].split():
                if path != "-":
                    assert (RUST / path).is_file(), (name, path)
        if row["status"] == "verified":
            assert row["issue"] != "-" and row["evidence"] != "-"
            assert re.fullmatch("[a-f0-9]{40}", row["rust_revision"]), name
            assert all(i.isdecimal() for i in row["pbs"].split()), name
            # Verification precedes the GitHub comment and closure. Once recorded,
            # keep the original commit, paths and receipts tied to that review.
            review = ledger.get(int(row["issue"]))
            if review and review["resolution_stage"] == "closed":
                verify_registered_evidence(review, row)
                checked_closures += 1
        if row["status"] == "existing":
            assert row["evidence"] != "-" and row["rust_paths"] != "-", name
        if live_git:
            for path in row["upstream_paths"].split():
                if path != "-":
                    assert git("cat-file", "-t", REF14+":"+path) in ("tree", "blob")
    assert changes == coverage, sorted(changes - coverage)
    print(f"{len(history)} commits, {len(changes)} integrations including 75 PRs, {len(tracked)} review groups")
    print(", ".join(f"{k} {v}" for k, v in sorted(Counter(r["status"] for r in tracked).items())))
    print(f"{checked_closures} published closures matched their original evidence")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    options = parser.add_mutually_exclusive_group(required=True)
    options.add_argument("--check", action="store_true", help="validate the committed register offline")
    options.add_argument("--check-git", action="store_true", help="also verify against the pinned NERDSS Git objects")
    options.add_argument("--frozen", action="store_true", help="print the original 1.3 and 1.4 inventory")
    options.add_argument("--range", nargs=2, metavar=("OLD", "NEW"), help="print only newly reachable commits")
    args = parser.parse_args()
    if args.check or args.check_git:
        verify(args.check_git)
    else:
        writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
        writer.writerow(COLUMNS)
        writer.writerows(frozen() if args.frozen else inventory(*args.range, "incoming"))
