"""Check every archived trace, including three successive rate edits."""
import csv
from itertools import product
from pathlib import Path
import re
import sys

here = Path(__file__).parent
sys.path.insert(0, str(here.parent.parent / "pbs"))
from domain_returns import cases, layouts, modes, seeds


def rows(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def same(row, parent):
    first = int(row["first"])-int(parent["first"])
    assert parent["trace"][first:first+len(row["trace"])] == row["trace"]
    if row["first"] == parent["first"] and row["last"] == parent["last"]:
        assert all(row[k] == parent[k] for k in fields)


if not __debug__:
    raise SystemExit("enable assertions")
assert [(r["job"], r["test"], r["state"], r["exit"]) for r in rows("receipts")] == [
    ("335415", "box", "F", "0"), ("335416", "sphere", "F", "0")]
events = "bonds breaks E F changed coupled returned immediate reverted".split()
digests = "frames_sha256 counts_sha256 observations_sha256 changes_sha256".split()
fields = ["trace", *events, *digests]
writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
writer.writerow(["shape", "mode", "segments", "shards", "controls", *events])
reference = {}
for shape in ("box", "sphere"):
    records = rows(shape)
    keys = list(product(cases.values(), seeds, layouts))
    assert len(records) == len(keys) == 396
    saved = {}
    for row, ((mode, order), seed, layout) in zip(records, keys):
        label, _, n, threads, source, first, last, _, edits = layout
        assert tuple(row[k] for k in "shape mode order seed case ranks first last".split()) == (
            shape, mode, order, str(seed), label, str(n), str(first), str(last))
        assert int(row["shards"]) == n*max(1, last-first)
        assert all(re.fullmatch("[0-9a-f]{64}", row[k]) for k in digests)
        trace = row["trace"]
        assert len(trace) == last-first+1 and set(trace) <= set("PEF.")
        if source != "-":
            origin = saved[mode, order, seed, source]
            assert trace[0] == origin["trace"][first-int(origin["first"])]
        else:
            assert trace[0] == ("P" if order == "RECF" else ".")
        assert all(c not in "EF" or d not in "EF" for c, d in zip(trace, trace[1:]))
        counts = [sum(c in "EF" for c in trace[1:]), sum(c in "EF" for c in trace[:-1]),
                  trace[1:].count("E"), trace[1:].count("F")]
        for test in [lambda x, y: x != "P" and y == "P", lambda x, y: x in "EF" and y == "P",
                     lambda x, y: x == "P" and y != "P", lambda x, y: x == "P" and y in "EF"]:
            counts.append(sum(test(c, d) for c, d in zip(trace, trace[1:])))
        assert [int(row[k]) for k in events[:-1]] == counts
        parent = {"multi": "one", "hybrid": "one", "paused": "held", "forced": "direct", "last": "reset"}
        if label in parent:
            same(row, saved[mode, order, seed, parent[label]])
        if mode == "unlabeled":
            same(row, saved["labeled", order, seed, label])
        key = mode, order, seed, label
        assert reference.setdefault(key, row["trace"]) == row["trace"]
        saved[key] = row
    for mode in modes:
        block = [row for row in records if row["mode"] == mode]
        controls = [r for r in block if r["case"] == "one"]
        totals = [sum(int(r[k]) for r in controls) for k in events]
        assert min(totals[2:5]) > 0 and 0 < totals[7] <= totals[6]
        assert bool(totals[5]) == (mode == "coupled")
        writer.writerow([shape, mode, len(block), sum(int(r["shards"]) for r in block), len(controls), *totals])
