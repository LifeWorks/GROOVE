"""Compare rank layouts, reactivated tails and the independent cycle recount."""
import csv
from itertools import product
from pathlib import Path
from runpy import run_path

BASE = Path(__file__).resolve().parent
PLAN = run_path(str(BASE.parent/"9pg/check.py"))
PARTS, EQUAL, FIELDS = (PLAN[x] for x in ("PARTS", "EQUAL", "FIELDS"))
STEP = run_path(str(BASE.parent/"9px/check.py"))["step"]
CASES = list(product(("syn", "alt"), ("distinct", "shared", "silent"), ("1.005", "9")))


def table(name):
    with (BASE/(name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return row["first"], row["label"], row["gap"]


def check(mode):
    segments = table(mode)
    events = table(mode+"_events")
    placement = table(mode+"_placements")
    assert list(map(key, placement)) == CASES
    for r in placement:
        assert abs(float(r["actual"])-float(r["gap"])) <= 0.001
    expected = [(*case, part) for case, part in product(CASES, PARTS)]
    assert [(*key(r), r["part"]) for r in segments] == expected
    assert all(r["rate"] == mode and r["version"] == "44" for r in segments+events)
    assert [(*key(r), r["part"], int(r["step"])) for r in events] == [
        (*k, t) for k in expected for t in range(PARTS[k[3]][2], PARTS[k[3]][3]+1)]
    frames = {(*key(r), r["part"], int(r["step"])): r for r in events}
    checked = {}
    states = {}
    for row, k in zip(segments, expected):
        first, label, gap, part = k
        case = first, label, gap
        _, _, start, end, _ = PARTS[part]
        assert (row["grid"], int(row["threads"]), int(row["start"]), int(row["end"]), row["edits"]) == PARTS[part]
        assert row["associations"] == row["releases"] == row["max_bonds"] == "0"
        hashes = tuple(row[c] for c in FIELDS)
        assert all(len(h) == 64 or h == "-" for h in hashes)
        assert "-" not in (hashes[0], hashes[2], hashes[4])
        checked[k] = hashes
        if part in EQUAL:
            assert hashes == checked[case+(EQUAL[part],)]
        prior = states[case+("full", 4)] if part == "tail" else (1, 0, 0)
        for t in range(start, end+1):
            frame = frames[k+(t,)]
            state = STEP(first, label, frame, *prior)
            assert state[1] == int(t > 0)
            assert state[2] == int(gap == "1.005" and part in ("full", "advanced", "tail") and t >= 2)
            if part == "tail":
                assert state == states[case+("full", t)]
            states[k+(t,)] = prior = state
    results = [states[case+("full", 10)] for case in CASES]
    print(mode, len(CASES), len(segments), len(events), len(CASES)*len(EQUAL),
          sum(r[1] for r in results), sum(r[2] for r in results),
          sum(int(r["migrated"]) for r in segments), sep="\t")
    return checked


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print(*"edit starts segments frames equal_paths opened closed migrations".split(), sep="\t")
    stop, slow = check("stop"), check("slow")
    for k, hashes in stop.items():
        if k[-1] not in ("held", "held_many"):
            assert hashes == slow[k]
