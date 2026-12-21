"""Compare both competing groups across each stage of the correction."""
import csv
from itertools import product
from pathlib import Path

grid = list(product(("1","17","123","832"), ("held","cycle"), ("1.05","1.5","2.0")))
for file, exact in (("before", 11), ("retry", 19), ("competition", 23)):
    with Path(__file__).with_name(file+".tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert [(r["seed"],r["case"],r["distance"]) for r in rows] == grid
    assert sum(r["result"] == "same" for r in rows) == exact
    assert all(r["native"] == "1" for r in rows)
for r in rows:
    assert r["count"] == r["rng"] == "-"
    assert all(float(r[k]) <= 1.000001e-6 for k in ("fresh_delta","import_delta","return_delta"))
    if r["result"] == "rounding":
        assert (r["case"],r["seed"],r["distance"],r["xyz"]) == ("cycle","123","2.0","3")
        assert r["from_cpp"] == r["to_cpp"] == "0"
    else:
        assert r["xyz"] == "-" and r["from_cpp"] == r["to_cpp"] == "1"
        assert r["fresh_delta"] == r["import_delta"] == r["return_delta"] == "0"
print("24 native splits, 48 exchanges within 1e-6 nm, bonds on both sides in",
      sum(int(r["inside"]) > 0 and int(r["outside"]) > 0 for r in rows), "cases")
