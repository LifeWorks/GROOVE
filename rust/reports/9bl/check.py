"""Check every setting in the independent multisite comparison."""
import csv
from itertools import product
from pathlib import Path

with Path(__file__).with_name("site.tsv").open() as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
grid = set(product(("order","forward","random","guard","guard-random"),
                   ("1","17","123","832"), ("1","8")))
assert len(rows) == len(grid) == 40
assert {(r["model"],r["seed"],r["copies"]) for r in rows} == grid
for r in rows:
    assert r["result"] == "same" and r["xyz"] == r["rng"] == r["count"] == "-"
    assert r["native"] == r["from_cpp"] == r["to_cpp"] == "1"
print("40 fresh trajectories, 40 native splits, 80 serial exchanges")
