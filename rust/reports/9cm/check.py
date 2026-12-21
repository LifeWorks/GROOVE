"""Verify ordered replacements and both serial exchange directions."""
import csv
from itertools import product
from pathlib import Path

with Path(__file__).with_name("macro_rates.tsv").open() as f:
    rows=list(csv.reader(f,delimiter="\t"))[1:]
orders=("macro","intrinsic-macro","macro-intrinsic")
assert [tuple(r[:4]) for r in rows]==list(product(("pair","symmetric"),("history","release"),("1","2","7","123"),orders))
assert all(r[5:]==["1","1","1"] and len(r[4])==10 and set(r[4])<=set("01") for r in rows)
assert all(a[4]==b[4] for a,b in zip(rows[::3],rows[1::3]))
assert any(a[4]!=b[4] for a,b in zip(rows[::3],rows[2::3]))
print("48 native and 96 cross-language continuations, last rate file determines the active pair rates")
