"""Verify both compartment layouts, distances and release policies."""
import csv
from itertools import product
from pathlib import Path

with Path(__file__).with_name("exterior.tsv").open() as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
assert len(rows) == 16
assert {(r["case"],int(r["both"]),int(r["x"])) for r in rows} == set(
    product(("held","cycle"),(0,1),(440,420,405,402)))
for r in rows:
    assert r["result"]=="same" and r["xyz"]==r["count"]==r["rng"]=="-"
    assert r["native"]==r["from_cpp"]==r["to_cpp"]=="1"
print("16 trajectories, 16 splits, 32 serial exchanges")
