"""Audit archived rows for the point partner grids. No solver is run."""
import csv
from collections import Counter
from itertools import product
from pathlib import Path

base = Path(__file__).resolve().parent
if not __debug__:
    raise SystemExit("enable assertions")


def read(name):
    with (base / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


receipts = read("receipts")
queue = read("queue")
assert len(queue) == len(receipts) == 8
assert all(r["state"] == "F" and r["job"] == q["job"] and r["test"] == q["test"]
           for r, q in zip(receipts, queue))
keys = set(product(("change", "remove"), ("add", "rate"), ("E", "free", "F", "G"),
                   ("1", "17", "123", "832")))
print("grid\trows\tfrom_cpp\tto_cpp\tafter_E\tfree\tafter_F\tafter_G\tunchanged\tv47")
for index, (grid, shape) in enumerate(product(("narrow", "wide", "slow"), ("box", "sphere")), 2):
    name = grid + "_" + shape
    rows = read(name)
    checks = Counter()
    traces = {}
    seen = set()
    for r in rows:
        action, order, mode, seed = key = tuple(r[k] for k in ("action", "order", "mode", "seed"))
        assert key not in seen and r["shape"] == shape
        seen.add(key)
        path = r["trace"]
        assert traces.setdefault((mode, seed), path) == path
        assert len(path) == 8 and path[0] == "E"
        p = path.find("X")
        cause = "-" if p == -1 else path[p-1]
        if p >= 0:
            assert path[p:] == "X"*(len(path)-p)
            assert cause == ("." if mode == "free" else mode)
        assert len(r["sha256"]) == 64
        assert r["layout_at_5"] == ("47" if action == "remove" and "X" in path[:3] else "38")
        checks[cause] += 1
        checks["47"] += int(r["layout_at_5"] == "47")
        original = grid != "narrow"
        returned = original and not (grid == "slow" and shape == "sphere" and action == "remove" and cause in "FG")
        assert r["source_exit"] == ("0" if original else "1")
        assert int(r["from_cpp"]) == int(original)
        assert (int(r["return_exit"]) == 0) == returned
        assert all(r[k] == ("1" if returned else "-") for k in ("counts", "observables", "xyz", "rng"))
        checks["from"] += int(original)
        checks["back"] += int(returned)
    assert seen == keys
    assert checks["back"] == (0 if grid == "narrow" else 54 if name == "slow_sphere" else 64)
    assert int(receipts[index]["exit"]) == int(checks["back"] != len(keys))
    print(name, len(seen), *(checks[k] for k in ("from", "back", "E", ".", "F", "G", "-", "47")), sep="\t")
