"""Reconstruct conversions from occupancies before looking at labels or archived tallies."""
from collections import Counter
import csv
from itertools import product
from math import isfinite
from pathlib import Path
import re

BASE = Path(__file__).resolve().parent
EXPECTED = set(product(("syn", "alt"), ("distinct", "shared", "silent"),
                       ("via", "shortcut"), ("first", "last"), ("123", "17", "832")))
KEY = "first label branch order seed".split()


def table(stem):
    with (BASE/(stem+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in KEY)


def state_counts(frames, first, label, branch):
    mid, end = ("P", "Q") if first == "syn" else ("Q", "P")
    old = "U"
    edges = Counter()
    reached = 0
    for t, frame in enumerate(frames, 1):
        values = [int(frame[k]) for k in "UPQ"]
        assert sorted(values) == [0, 0, 1] and int(frame["step"]) == t
        state = "UPQ"[values.index(1)]
        if state != old:
            assert (old, state) in (("U", mid), (mid, end), ("U", end))
            edges[old, state] += 1
            if state == end:
                reached = t
            old = state
        assert t != 1 or state == (end if branch == "shortcut" else mid)
        direct = edges["U", end]
        syn = edges["U", "P"]*(mid == "P")+edges["Q", "P"]
        alt = edges["U", "Q"]*(mid == "Q")+edges["P", "Q"]
        assert [int(frame[k]) for k in ("direct", "syn", "alt")] == [direct, syn, alt]
        expected = {"distinct": [syn, alt, direct], "silent": [syn, 0, 0],
                    "shared": [sum(edges.values()), 0, 0]}[label]
        assert [int(frame[k]) for k in ("pip2P", "otherP", "shortcut")] == expected
    return reached


def verify():
    print("edit\tseed\tstarts\tframes\tdirect\ttwo_step\tpending\tlifted\tnative\tserial\tincoming\treturns")
    orig = {}
    for edit in ("stop", "slow"):
        runs = table(edit)
        assert len(runs) == len(EXPECTED) and set(map(key, runs)) == EXPECTED
        histories = {k: [] for k in EXPECTED}
        for step in table(edit+"_steps"):
            assert step["edit"] == edit
            histories[key(step)].append(step)
        tallies = {s: Counter() for s in ("123", "17", "832")}
        for row in runs:
            first, label, branch, order, seed = k = key(row)
            assert row["edit"] == edit
            assert all(row[f] == "44" for f in ("parent", "middle", "active", "cut", "final"))
            assert row["native"] == row["serial"] == "4"
            assert all(row[f] == "ok" for f in ("incoming", "incoming2", "return1", "return4"))
            assert all(re.fullmatch("[0-9a-f]{64}", row[f]) for f in
                       ("counts", "observables", "xyz", "last", "rng", "centers"))
            assert float(row["lift"]) >= float(row["adjustment"]) >= 0
            assert isfinite(float(row["actual"])) and float(row["actual"]) > 0
            same = {f: v for f, v in row.items() if f != "edit"}
            assert orig.setdefault(k, same) == same
            assert len(histories[k]) == 10
            reached = state_counts(histories[k], first, label, branch)
            assert int(row["done"]) == int(reached != 0)
            t = tallies[seed]
            t["direct" if reached == 1 else "two_step" if reached else "pending"] += 1
            t["lifted"] += float(row["lift"]) > 0
            for f in ("native", "serial"):
                t[f] += int(row[f])
        for s, t in tallies.items():
            n = t["direct"]+t["two_step"]+t["pending"]
            print(edit, s, n, 10*n, *(t[f] for f in ("direct", "two_step", "pending", "lifted",
                                                     "native", "serial")), 2*n, 2*n, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    verify()
