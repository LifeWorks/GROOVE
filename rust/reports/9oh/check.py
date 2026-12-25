"""Reconstruct original/new resident partners using individual rank rows."""
import csv
from itertools import product
from math import dist
from pathlib import Path

root = Path(__file__).resolve().parent


def table(file):
    with (root/file).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


batches = table("batches.tsv")
poses = table("positions.tsv")
assert len(batches) == 72 and len(poses) == 96
parts = "base before added one four held hybrid reset loose split direct advanced".split()
fields = "domains changes counts histogram observables cif transitions transfers".split()
print("first\tseed\tframes\tcompared\tCT\tDJ\tcross\treleased\ttransfers")
for seed, first in product(("1", "7", "123"), ("residents", "passage")):
    def selected(r):
        return r["seed"] == seed and r["first"] == first

    rows = {r["part"]: r for r in batches if selected(r)}
    assert list(rows) == parts
    for a, b in (("one", "four"), ("held", "hybrid"), ("loose", "split"), ("direct", "advanced")):
        assert all(rows[a][k] == rows[b][k] for k in fields)
    for k, r in rows.items():
        assert int(r["CT"]) == int(r["DJ"]) == (1 <= int(r["end"]) <= 3)
        assert int(r["associations"]) == 2*(k in ("one", "four"))
        assert int(r["releases"]) == 2*(k in ("loose", "split"))
        assert int(r["moves"]) == (int(rows["direct"]["moves"]) if k in ("direct", "advanced") else 0)
    jt = 6 if first == "residents" else 8
    positions = {(r["part"], int(r["step"]), int(r["id"])): r for r in poses if selected(r)}
    assert len(positions) == 16
    cross = 0
    for i, j in ((2, jt+1), (4, jt)):
        x, y = (positions["four", 0, index] for index in (i, j))
        cross += x["rank"] != y["rank"]
        assert 1.007 <= dist([float(x[k]) for k in "xyz"], [float(y[k]) for k in "xyz"]) <= 1.009
        for t in (0, 1):
            for source, target in ((i, j), (j, i)):
                rank = positions["four", t, source]
                control = positions["one", t, source]
                assert all(rank[k] == control[k] for k in ("kind", "x", "y", "z", "complex", "sites"))
                link = rank["sites"].split("|")[0].split(",")[-2:]
                assert link == ([str(target), "0"] if t else ["-", "-"])
                if t:
                    assert rank["rank"] == positions["four", 1, target]["rank"]
                    assert int(rank["complex"]) == i
    assert int(rows["four"]["cross"]) == cross
    frames = sum(int(r["end"])-int(r["start"])+1 for r in rows.values())
    print(first, seed, frames, 4*len(fields), rows["four"]["CT"], rows["four"]["DJ"],
          cross, rows["split"]["releases"], rows["advanced"]["moves"], sep="\t")
