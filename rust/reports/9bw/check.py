"""Check population growth and both orders of the rate change and addition."""
import csv
from itertools import product
from pathlib import Path

with Path(__file__).with_name("dynamic_add.tsv").open() as f:
    rows=list(csv.DictReader(f,delimiter="\t"))
expected=list(product(("parent","bound_parent"),("1","2","7","123"),("rate-first","add-first")))
assert [(r["case"],r["seed"],r["order"]) for r in rows] == expected
for r in rows:
    assert int(r["children"]) == (10 if r["case"] == "parent" else 9)
    for key in ("native","in_counts","in_xyz","in_rng","out_counts","out_xyz","out_rng"):
        assert r[key]=="1"
print("16 native splits and 32 exchanges with ongoing births")
