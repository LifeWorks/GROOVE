"""Compare the two product totals and every restart leg."""
import csv
from itertools import product
from pathlib import Path

with Path(__file__).with_name("point_observables.tsv").open() as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
keys = list(product(("single", "shared", "distinct"), ("1","17","123","832"), ("0","1e7")))
assert [(r["labels"], r["seed"], r["off"]) for r in rows] == keys
assert all(list(r.values())[4:] == ["1"] * 7 for r in rows)
totals = dict(zip(keys, (int(r["occupied"]) for r in rows)))
for _, seed, off in keys[:8]:
    assert totals["shared",seed,off] == totals["distinct",seed,off] >= totals["single",seed,off]
assert totals["shared","17","1e7"] == 3 > totals["single","17","1e7"] == 2
print("24 observable series, 24 native and 48 cross-language continuations")
