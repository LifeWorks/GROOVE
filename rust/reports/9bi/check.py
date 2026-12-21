"""Verify the sampled mixed 1D/3D controls, including per-case coverage."""
import csv
from itertools import permutations
from pathlib import Path

base = Path(__file__).resolve().parent
seeds = (1,17,123,832)
with (base/"competition.tsv").open() as f:
    cases = list(csv.DictReader(f, delimiter="\t"))
assert len(cases) == 72 and sum(int(r["steps"]) for r in cases) == 2496
assert {(r["case"], r["model"], int(r["seed"])) for r in cases} == {
    ("".join(p), m, s) for p in permutations("ARB") for m in ("model","988.19","release") for s in seeds}
assert sum(r["peak"] == "3" for r in cases) == 10
for r in cases:
    assert r["outcome"] == "same" and r["xyz"] == r["count"] == r["rng"] == "0"
with (base/"exchange.tsv").open() as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
assert len(rows) == 112
assert {(int(r["seed"]), int(r["split"]), r["path"]) for r in rows} == {
    (s,t,p) for s in seeds for t in (1,3,8,15,16,18,32) for p in ("reload","cpp","back","original")}
for r in rows:
    assert r["model"] == "fiber-competition" and r["version"] == "4" and r["end"] == "64"
    assert r["status"] == "0" and r["xyz"] == r["rng"] == "1" and r["axes"] == "18"
    assert 0 <= float(r["max_nm"]) <= 1e-8
print(len(cases), "trajectories,", len(rows), "exchanges, changed components",
      sum(int(r["changed"]) for r in rows), "max nm",max(float(r["max_nm"]) for r in rows))
