"""Distinguish exact, printed-precision, and physical wall differences."""
import csv
from pathlib import Path
from itertools import product
from collections import Counter

with Path(__file__).with_name("crossing.tsv").open() as f:
    rows=list(csv.DictReader(f,delimiter="\t"))
assert len(rows)==24
assert {(r["case"],r["direction"],int(r["gap"])) for r in rows}==set(
    product(("held","cycle"),("enter","exit"),range(1,7)))
assert Counter(r["result"] for r in rows)=={"same":16,"rounding":5,"wall-87":3}
for r in rows:
    assert r["count"]==r["rng"]=="-" and r["native"]=="1"
    assert r["cpp_cross"]==r["rs_cross"] and r["cpp_bond"]==r["rs_bond"]
    if r["cpp_bond"]!="-":
        assert 0<int(r["cpp_cross"])<int(r["cpp_bond"])
    if r["result"]=="wall-87":
        assert r["case"]=="held" and r["direction"]=="exit" and int(r["gap"])<=3
        a,b=float(r["cpp_radius"]),float(r["rs_radius"])
        assert a<400<b and abs(a+b-800)<2e-6
        assert (r["from_cpp"]=="0")==(r["xyz"]=="3")
    else:
        assert float(r["max_delta"])<=1.000001e-6 and r["from_cpp"]=="1"
        assert (r["to_cpp"]=="1")== (r["result"]=="same")
assert sum(r["rs_cross"]!="-" for r in rows)==22
assert sum(r["rs_bond"]!="-" for r in rows)==14
print("24 native splits, 22 crossings, 14 subsequent bonds, 23 imports, 3 wall differences")
