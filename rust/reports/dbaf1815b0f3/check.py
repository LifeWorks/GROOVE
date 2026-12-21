"""Recheck serialized results independently of the PBS job directories."""
from pathlib import Path
import csv
import sys

base = Path(__file__).resolve().parent
root = base.parents[2] / "target/pbs"


def read(name, job, original):
    path = base / name
    if "--local" in sys.argv:
        assert path.read_bytes() == (root / f"{job}.bcm11" / original).read_bytes()
    with path.open() as table:
        return list(csv.DictReader(table, delimiter="\t"))


seeds = (1, 17, 123, 832)
cases = {(k+"-"+name, m, str(s)) for k in "AR" for s in seeds
         for name in ("double", "triple", "mirror", "chain", "dense")
         for m in ("model", "988.19", "release")}
key = lambda r: (r["case"], r["model"], r["seed"])
geo = read("geometry.tsv", 316456, "geometry.tsv")
assert len(geo) == len(cases) and set(map(key, geo)) == cases
geometry = {key(r):r for r in geo}
assert sum(int(r["overlap_steps"]) for r in geo) == 36
for name, job, expected in [("before", 316448, 16), ("mixed", 316454, 15)]:
    data = read(name+".tsv", job, "many.tsv")
    assert len(data) == len(cases) and set(map(key, data)) == cases
    assert sum(int(r["steps"]) for r in data) == 4160
    failures = 0
    for row in data:
        g = geometry[key(row)]
        first = min((int(row[c]) for c in ("xyz","count","rng") if int(row[c])), default=0)
        assert row["outcome"] == ("different" if first else "same")
        assert first == int(g["first_overlap" if name == "before" else "first_diff"])
        if first:
            failures += 1
            assert row["model"] == "release"
            if name == "mixed":
                assert float(g["diff_nm"]) < 2 * (1 - 1e-10)
    assert failures == expected
    print(name, len(data)-failures, "of", len(data), "match, free overlaps at all divergences")

rows = read("exchange.tsv", 316453, "late.tsv")
assert len(rows) == 288
assert {(r["model"], int(r["seed"]), int(r["split"]), r["path"]) for r in rows} == {
    (f"fiber-multi-{k}-{name}", seed, cut, path) for k in "AR" for seed in seeds
    for name in ("double", "chain", "dense") for cut in (1, 2, 10)
    for path in ("reload", "cpp", "back", "original")}
for r in rows:
    assert (r["version"], r["end"], r["status"], r["xyz"], r["rng"]) == ("4","20","0","1","1")
    assert int(r["axes"]) == (48 if r["model"].endswith("dense") else 24)
    assert 0 <= int(r["changed"]) <= int(r["axes"]) and 0 <= float(r["max_nm"]) <= 1e-8
print("288 exchanges, raw differences", sum(int(r["changed"]) for r in rows),
      "max nm", max(float(r["max_nm"]) for r in rows))

total = 0
for ranks in (2, 4):
    for rank in range(ranks):
        for side, offset in [("Left", -1), ("Right", 1)]:
            if rank+offset not in range(ranks):
                continue
            filename = f"{ranks}-{rank}-{side}.tsv"
            rows = read("streams/"+filename, 316455, filename)
            assert len(rows) == 41 and rows[-1] == rows[-2]
            prev = 0
            for i, r in enumerate(rows[:-1]):
                assert r["file"] == f"rank{ranks}/wire-{rank}-{side}-{i}.bin"
                assert r["molecules"] == r["sites"] == r["members"] == r["complexes"]
                assert r["resident_molecules"] == r["resident_complexes"] and r["resident_bonds"] == "0"
                n = int(r["molecules"])
                total += n
                assert max(prev,n) <= int(r["resident_molecules"]) <= prev+n
                prev = int(r["resident_molecules"])
assert total == 16752
print("8 streams, 320 sends, 8 repeated sends,",total,"molecule records")

modes = read("modes.tsv", 316457, "results.tsv")
assert len(modes) == 32
assert {(r["promoter"], int(r["seed"]), r["mode"]) for r in modes} == {
    (k, s, m) for k in "AR" for s in seeds for m in ("rayon","mpi","hybrid","halo")}
for k in "AR":
    for s in seeds:
        hashes = {r["sha256"] for r in modes if r["promoter"] == k and int(r["seed"]) == s}
        assert len(hashes) == 1 and len(hashes.pop()) == 64
print("32 cross-mode cases")
if "--local" in sys.argv:
    for job in (316448,316451,316453,316454,316455,316456,316457):
        expected = "exit=1" if job in (316448,316454) else "exit=0"
        assert (root / f"{job}.bcm11/job.log").read_text().splitlines()[-1] == expected
