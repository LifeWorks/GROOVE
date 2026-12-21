"""Locate free-pair overlaps independently of the printed XYZ precision."""
import csv
import math
import sys
from pathlib import Path


def overlap(path, fiber, population):
    section = path.read_text().split("#All Molecules and coordinates")[1].split("#All Complexes")[0]
    lines = section.splitlines()[2:]
    points = []
    for i, line in enumerate(lines):
        fields = line.split()
        if len(fields) != 6 or fields[1:4] != ["0"] * 3 or fields[5] != "0":
            continue
        if float(fields[0]) != 0.0001:
            continue
        kind = int(lines[i-1].split()[3])
        assert int(fields[4]) == int(kind == fiber)
        coords = list(map(float, lines[i+1].split()))
        assert len(coords) == 3 and all(map(math.isfinite, coords))
        if kind == fiber:
            assert coords[1:] == [0., 0.]
        points.append((kind, coords, lines[i+2].split()[0] == "1"))
    assert len(points) == population, path
    return min((math.dist(x, y) for k, x, free in points if free and k == 0
                for j, y, other in points if other and j == 1), default=math.inf)


root = Path(sys.argv[1])
sizes = dict(double=4, triple=3, mirror=3, chain=4, dense=8)
with (root / "many.tsv").open() as file:
    data = list(csv.DictReader(file, delimiter="\t"))
assert len(data) == 120
assert {(r["case"], r["model"], int(r["seed"])) for r in data} == {
    (f"{a}-{case}", m, s) for a in "AR" for case in sizes
    for m in ("model", "988.19", "release") for s in (1, 17, 123, 832)}
print("case", "model", "seed", "first_diff", "first_overlap", "min_nm", "overlap_steps", "diff_nm", sep="\t")
for row in data:
    name, model, seed = (row[k] for k in ("case", "model", "seed"))
    fiber, shape = name.split("-")
    base = root / f"{name}-{model}-{seed}" / "RESTARTS"
    distances = [overlap(base / f"restart{step}.dat", int(fiber == "R"), sizes[shape])
                 for step in range(1, int(row["steps"])+1)]
    bad = [i for i, d in enumerate(distances, 1) if d < 2*(1.-1e-10)]
    assert int(row["steps"]) == (64 if model == "release" else 20)
    diff = min((int(row[k]) for k in ("xyz", "count", "rng") if row[k] != "0"), default=0)
    assert row["outcome"] == ("different" if diff else "same")
    at_diff = distances[diff-1] if diff else "-"
    if diff:
        assert diff in bad, (name, model, seed, diff, at_diff)
    print(name, model, seed, diff, bad[0] if bad else 0, min(distances), len(bad), at_diff, sep="\t")
