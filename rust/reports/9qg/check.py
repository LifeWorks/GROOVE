"""Compare rank layouts, reactivated tails and the independent detour recount."""
import csv
from itertools import product
from pathlib import Path
from runpy import run_path

BASE = Path(__file__).resolve().parent
PLAN = run_path(str(BASE.parent/"9pg/check.py"))
PARTS, EQUAL, FIELDS = (PLAN[x] for x in ("PARTS", "EQUAL", "FIELDS"))
CHECK = run_path(str(BASE.parent/"9qf/check.py"))["state_counts"]
CASES = list(product(("syn", "alt"), ("distinct", "shared", "silent"), ("via-first", "via-last", "shortcut-first", "shortcut-last")))


def table(name):
    with (BASE/(name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return row["first"], row["label"], row["case"]


def check(mode):
    segments = table(mode)
    events = table(mode+"_events")
    placement = table(mode+"_placements")
    assert list(map(key, placement)) == CASES
    for r in placement:
        target = 1.005 if r["case"].startswith("via-") else 1.0
        assert abs(float(r["actual"])-target) <= 0.001
    expected = [(*case, part) for case, part in product(CASES, PARTS)]
    assert [(*key(r), r["part"]) for r in segments] == expected
    assert all(r["rate"] == mode and r["version"] == "44" for r in segments+events)
    assert [(*key(r), r["part"], int(r["step"])) for r in events] == [
        (*k, t) for k in expected for t in range(PARTS[k[3]][2], PARTS[k[3]][3]+1)]
    frames = {(*key(r), r["part"], int(r["step"])): r for r in events}
    checked = {}
    states = {}
    for row, k in zip(segments, expected):
        first, label, name, part = k
        case = first, label, name
        _, _, start, end, _ = PARTS[part]
        assert (row["grid"], int(row["threads"]), int(row["start"]), int(row["end"]), row["edits"]) == PARTS[part]
        assert row["associations"] == row["releases"] == row["max_bonds"] == "0"
        hashes = tuple(row[c] for c in FIELDS)
        assert all(len(h) == 64 or h == "-" for h in hashes)
        assert "-" not in (hashes[0], hashes[2], hashes[4])
        checked[k] = hashes
        if part in EQUAL:
            assert hashes == checked[case+(EQUAL[part],)]
        history = [frames[k+(t,)] for t in range(start, end+1)]
        if start == 0:
            initial = history.pop(0)
            assert initial["U"] == "1"
            assert all(initial[c] == "0" for c in "P Q done direct syn alt pip2P otherP shortcut".split())
        if part == "tail":
            history = states[case+("full",)][:4]+history
        branch = name.split("-")[0]
        reached = CHECK(history, first, label, branch)
        assert all(f["done"] == f["Q" if first == "syn" else "P"] for f in history)
        cleaned = [{c: v for c, v in f.items() if c != "part"} for f in history]
        states[k] = cleaned
        if part in EQUAL or part == "tail":
            assert cleaned == states[case+(EQUAL.get(part, "full"),)]
        if part in ("full", "advanced", "tail"):
            assert reached == (1 if branch == "shortcut" else 2)
        elif branch == "via":
            assert reached == 0
    results = [states[case+("full",)][-1] for case in CASES]
    print(mode, len(CASES), len(segments), len(events), len(CASES)*len(EQUAL),
          sum(int(r["direct"]) for r in results), sum(int(r["done"])-int(r["direct"]) for r in results),
          sum(int(r["migrated"]) for r in segments), sep="\t")
    return checked


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print(*"edit starts segments frames equal_paths direct detour migrations".split(), sep="\t")
    stop, slow = check("stop"), check("slow")
    for k, hashes in stop.items():
        if k[-1] not in ("held", "held_many"):
            assert hashes == slow[k]
