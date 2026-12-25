"""Tie the P0–P11 controls to the receipts of a completed common revision."""
import argparse
import csv
import json
from collections import defaultdict
from io import StringIO
from pathlib import Path

RUST = Path(__file__).resolve().parents[1]


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def index(path):
    rows = read(path)
    result = {r["test"]: r for r in rows}
    if not rows or len(result) != len(rows):
        raise ValueError(f"missing or duplicate tests in {path}")
    return result


def review_for(stage, mode, launches, receipts):
    """The operator's label joins two ledgers. STAGE and MODE select the work."""
    matches = []
    for label, launch in launches.items():
        args = dict(x.split("=", 1) for x in launch["variables"].split(",") if x)
        if args.get("STAGE") == stage and args.get("MODE") == mode:
            matches.append((label, args))
    if len(matches) != 1:
        raise ValueError(f"expected one {stage} {mode} review, found {len(matches)}")
    label, args = matches[0]
    launch, receipt = launches[label], receipts.get(label)
    if not (receipt and receipt["state"] == "F" and receipt["job"] == launch["job"]
            and receipt["queue"] == launch["queue"] and args.get("REVISION")):
        raise ValueError(f"wrong review receipt for {mode}")
    return receipt, args["REVISION"]


def result_tables(queue, decisions, comparisons, inventory, expected):
    """Account for expected rows separately from files actually returned."""
    results = defaultdict(list)
    missing = defaultdict(list)
    seen = set()
    actual = {(r["job"], r["test"], r["file"]) for r in inventory}
    if len(actual) != len(inventory):
        raise ValueError("duplicate raw table")
    for r in comparisons:
        test, name = r["test"], r["file"]
        key = r["job"], test, name
        if queue[test]["job"] != r["job"]:
            raise ValueError(f"comparison job changed for {test}")
        if key in seen:
            raise ValueError("duplicate comparison table")
        seen.add(key)
        if r["observed"] == "-":
            changes = decisions[test]["changes"].split(",")
            if (r["match"] != "0" or r["expected"] == "-" or key in actual
                    or "inventory" not in changes or name not in changes):
                raise ValueError(f"unconfirmed missing table for {test}")
            missing[test].append(name)
        else:
            if key not in actual:
                raise ValueError(f"comparison has no raw table for {test}")
            actual.remove(key)
            results[test].append(name)
    if len(seen) != expected or actual:
        raise ValueError("incomplete table inventory")
    return results, missing


def render(stage):
    spec = json.loads((stage / "config.json").read_text())
    solver = spec["revision"]
    queue, receipts, decisions = [index(stage / f"{key}.tsv")
                                  for key in ("queue", "receipts", "decisions")]
    if queue.keys() != receipts.keys() or queue.keys() != decisions.keys() or len(queue) != spec["jobs"]:
        raise ValueError("incomplete common revision")
    results, missing = result_tables(queue, decisions, read(stage / "comparison.tsv"),
                                     read(stage / "tables.tsv"), spec["tables"])
    for test, job in queue.items():
        r, d = receipts[test], decisions[test]
        args = dict(x.split("=", 1) for x in job["variables"].split(",") if x)
        if not (job["job"] == d["job"] == r["job"] and r["state"] == "F"
                and r["queue"] == job["queue"] and d["scheduler"] == r["exit"]
                and int(d["tables"]) == len(results[test]) and args.get("REVISION", solver) == solver):
            raise ValueError(f"inconsistent receipt or table count for {test}")
    review_queue = index(stage / "reviews/queue.tsv")
    reviews = index(stage / "reviews/receipts.tsv")
    out = StringIO()
    writer = csv.writer(out, delimiter="\t", lineterminator="\n")
    writer.writerow("priority scope test job queue solver revision expected exit tests changes tables".split())
    order = []
    policy = stage / "additional_priorities.tsv"
    extras = read(policy) if policy.is_file() else []
    # Retain the historical selectors. Only the two archive checks have
    # different names in the post-maintenance common revision format.
    for line in (RUST / "tools/priorities.txt").read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        priority, scope, _, cases, *_ = line.split("|")
        order.append(priority)
        selected = cases.split()
        selected += [r["test"] for r in extras if r["priority"] == priority]
        if len(set(selected)) != len(selected):
            raise ValueError(f"duplicate entries for {priority}")
        for test in selected:
            if test in ("capture", "verify"):
                part = {"capture": "complete", "verify": "replay"}[test]
                receipt, revision = review_for(stage.name, part, review_queue, reviews)
                expected = "1" if any(r["changes"] != "-" for r in decisions.values()) else "0"
                changes = "-" if expected == receipt["exit"] else "review"
                writer.writerow([priority, scope, "reviews/"+part, receipt["job"], receipt["queue"],
                                 solver, revision, expected, receipt["exit"], "-",
                                 changes, "comparison.tsv"])
            else:
                d, launch = decisions[test], queue[test]
                args = dict(x.split("=", 1) for x in launch["variables"].split(",") if x)
                files = results[test] + [f"missing({name})" for name in missing[test]]
                writer.writerow([priority, scope, test, launch["job"], launch["queue"], solver,
                                 args.get("DRIVER", solver), d["expected"], d["scheduler"],
                                 d["tests"], d["changes"], ",".join(files) or "-"])
    if order != [f"P{i}" for i in range(12)]:
        raise ValueError("the priority list must cover all twelve stages in order")
    if any(r["priority"] not in order for r in extras):
        raise ValueError("unknown additional priority")
    return out.getvalue()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("round")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    path = RUST / "reports" / args.round
    rendered = render(path)
    if args.check:
        if (path / "priorities.tsv").read_text() != rendered:
            raise SystemExit("stale P0–P11 evidence")
        print(f"{args.round} verified P0–P11 and {len(rendered.splitlines())-1} assignments")
    else:
        print(rendered, end="")
