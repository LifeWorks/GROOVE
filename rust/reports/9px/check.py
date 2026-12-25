"""Infer the cumulative directional totals from the three species counts."""
import csv
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXPECTED = set(product(("syn", "alt"), ("distinct", "shared", "silent"),
                       ("123", "17", "832"), ("1.005", "1.5")))


def table(name):
    with (HERE / (name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in ("first", "label", "seed", "gap"))


def step(first, label, row, old, opened, closed):
    u, p, q = (int(row[k]) for k in "UPQ")
    assert [0, 0, 1] == sorted([u, p, q])
    assert (q if first == "syn" else p) == 0
    if old != u:
        if u:
            closed += 1
        else:
            opened += 1
    a, b = (opened, closed) if first == "syn" else (closed, opened)
    if label == "shared":
        a += b
    if label != "distinct":
        b = 0
    assert [int(row[k]) for k in ("opened", "closed", "pip2P", "otherP")] == [opened, closed, a, b]
    return u, opened, closed


def check(rate):
    runs = table(rate)
    frames = table(rate+"_steps")
    assert len(runs) == len(EXPECTED) and set(map(key, runs)) == EXPECTED
    rows = {(key(r), int(r["step"])): r for r in frames}
    assert len(rows) == len(frames) == 10*len(runs)
    totals = [0]*4
    seen = {}
    for r in runs:
        first, label, seed, gap = key(r)
        assert r["edit"] == rate and r["native"] == r["serial"] == "4"
        assert all(r[k] == "44" for k in "parent middle active cut final".split())
        assert all(r[k] == "ok" for k in "incoming return1 return4 incoming2".split())
        state = (1, 0, 0)
        changes = []
        for t in range(1, 11):
            row = rows[key(r), t]
            assert row["edit"] == rate
            old = state[0]
            state = step(first, label, row, *state)
            if state[0] != old:
                changes.append(t)
        u, opened, closed = state
        assert closed == int(r["closed"])
        assert changes[0] == 1
        assert seen.setdefault((seed, gap), changes) == changes
        for i, n in enumerate((opened, closed, opened > 1, u)):
            totals[i] += n
    print(rate, len(runs), len(rows), *totals, 4*len(runs), 4*len(runs), 2*len(runs), 2*len(runs), sep="\t")
    return [{k: v for k, v in row.items() if k != "edit"} for row in runs+frames]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print(*"edit starts frames opened closed reopened final_U native serial imports returns".split(), sep="\t")
    slow = check("slow")
    assert check("stop") == slow
