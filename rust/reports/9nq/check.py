"""Reconcile all frames with each condition and its continuation outcomes."""
import csv
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent
conditions = ("slow", "medium", "fast")
keys = tuple(product(("P", "UP", "PU"), ("123", "17", "832"),
                     ("up", "east", "west", "north", "south", "far")))


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in ("order", "seed", "target"))


def validate(folder, name):
    rows = read(folder/(name+".tsv"))
    events = read(folder/(name+"_events.tsv"))
    assert tuple(map(key, rows)) == keys
    assert len(events) == 540
    for i, r in enumerate(rows):
        assert min(float(r[k]) for k in ("head", "side")) >= 1.001
        assert float(r["pi"]) >= 1 and float(r["tilt"]) == 0
        assert r["native"] == r["serial"] == "ok" and r["valid"] == "10"
        bound, previous = 0, 0
        for t, e in enumerate(events[10*i:10*i+10], 1):
            assert key(e) == key(r) and int(e["step"]) == t
            u, p, a, b, ua, pb, n = (int(e[k]) for k in "U P heldU heldP attachU attachP converted".split())
            assert u+p+a+b == 1 and a == ua == 0 and b == pb and p+b == n >= previous
            assert min(u, p, b) >= 0 and (not b or t > 1)
            bound += b
            previous = n
        assert bound == int(r["bound"])
        if name != "slow":
            assert r["incoming"] == r["return2"] == "ok"
            assert r["stock_counts"] == r["stock_obs"] == r["stock_xyz"] == "1"
            assert r["stock_rng"] == "10" and float(r["stock_tilt"]) == 0
    for order in ("P", "UP", "PU"):
        assert any(int(r["bound"]) for r in rows if r["order"] == order)
    return rows


def emit(folder, baseline=None):
    print("speed starts frames bound_starts bound_frames copies labels xyz rng tilted accepted incoming return2 changed".replace(" ", "\t"))
    for name in conditions:
        rows = validate(folder, name)
        changed = 0
        if baseline:
            previous = validate(baseline, name)
            assert (folder/(name+"_events.tsv")).read_bytes() == (baseline/(name+"_events.tsv")).read_bytes()
            for old, new in zip(previous, rows):
                for k in old:
                    if old[k] != new[k]:
                        assert name == "slow" and k == "incoming" and old[k] == "exit-1"
                        assert new[k] in ("ok", "copy_numbers_time.dat")
                        changed += 1
            assert changed == (20 if name == "slow" else 0)
        print(name, len(rows), 10*len(rows), sum(int(r["bound"]) > 0 for r in rows),
              *(sum(int(r[k]) for r in rows) for k in ("bound", "stock_counts", "stock_obs", "stock_xyz", "stock_rng")),
              sum(float(r["stock_tilt"]) > 0 for r in rows),
              sum(not r["incoming"].startswith("exit-") for r in rows),
              *(sum(r[k] == "ok" for r in rows) for k in ("incoming", "return2")), changed, sep="\t")


if __name__ == "__main__":
    emit(root)
