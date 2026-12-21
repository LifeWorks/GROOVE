"""Verify bulk point additions and exchange from both orders."""
import csv
from itertools import product
from pathlib import Path

with Path(__file__).with_name("point_add.tsv").open() as f:
    rows=list(csv.DictReader(f,delimiter="\t"))
assert len(rows)==16
cases={(r["case"],r["seed"],r["order"]):r for r in rows}
assert set(cases)==set(product(("history","release"),("1","2","7","123"),("rate-first","add-first")))
for (case,seed,order),r in cases.items():
    assert 1<=int(r["bonds"])<=12 and cases[case,seed,"rate-first"]["bonds"]==r["bonds"]
    assert all(r[k]=="1" for k in ("native","in_counts","in_xyz","in_rng","out_counts","out_xyz","out_rng"))
print("16 native resumes and 32 serial suffix comparisons with new bonds")
